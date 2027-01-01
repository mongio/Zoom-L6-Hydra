//! The scene table: per scene and pad, file name, level, mode, fades and EFX
//! send, in `A:\SOUND_PAD\SCENEPAD.TXT`, the format of the L6max Extended with
//! three scenes. Kept in memory; read when the card arrives, written when it
//! changes and nothing records.
//!
//! No slicing or indexing that could panic: the payload carries no messages.

use super::pads::{CHANGE_FADE, CHANGE_RESTART, MAX_FADE_MS, PADS, SCENES, apply_level, keep_settings, save_stock_settings, wait_assignments};
use super::files::{self, ANYWHERE, COMMON};
use super::{card, efx, lfo, now, orbite, recording, state};
use crate::rust::prelude::*;
use core::sync::atomic::Ordering::*;

/// Longest stored file name, in UTF-16 units.
pub const NAME: usize = 64;
pub const KEEP: u8 = 0xff;
pub const KEEP16: u16 = 0xffff;
pub const MODE_PAUSE: u8 = 3;

/// What the pad does about its file. Zero, as the memory starts: nothing.
pub const LEAVE: u8 = 0;
pub const NONE: u8 = 1;
pub const FILE: u8 = 2;

const HEADER: &[u8] = b"# L6 Extended - pad per scena. A1..C4 = scena A-C, pad 1-4: cartella/file (COMUNE, PAD1-PAD4). '-' = non cambiare, vuoto = senza campione. L = livello 0-59, M = modo 0 one-shot 1 loop 2 hold 3 pausa, I/O = fade in/out 0-5000 ms, E = mandata EFX 0-100 %. A U=1 = scena A con i pad uno alla volta. T/S = TIMELAG e SCIA, V = quali sono al posto di Room e Spring, M = scelta con SEL; F = filtro dei canali 1-6, 64 aperto, +128 acceso, W = risonanza, corsa, mixer su MIDI OUT; X Y Z 1-6 = i giri di ORBITE, + 100; L = i sei LFO, B = battuta in ms; N = adesso\r\n";

pub const fn utf16<const N: usize>(text: &[u8]) -> [u16; N] {
    let mut out = [0u16; N];
    let mut i = 0;
    while i < text.len() {
        out[i] = text[i] as u16;
        i += 1;
    }
    out
}
static FILE_PATH: [u16; 27] = utf16(b"A:\\SOUND_PAD\\SCENEPAD.TXT");

#[derive(Clone, Copy)]
pub struct Slot {
    pub name: [u16; NAME + 1],
    pub kind: u8,
    /// files::COMMON, 0-3 for PAD1-PAD4, or ANYWHERE.
    pub folder: u8,
    pub level: u8,
    pub mode: u8,
    pub fade_in: u16,
    pub fade_out: u16,
    pub send: u8,
}

impl Slot {
    pub const EMPTY: Self = Self {
        name: [0; NAME + 1],
        kind: LEAVE,
        folder: ANYWHERE,
        level: KEEP,
        mode: KEEP,
        fade_in: KEEP16,
        fade_out: KEEP16,
        send: KEEP,
    };

    /// False when the name does not fit.
    pub fn set_name(&mut self, name: impl Iterator<Item = u16>) -> bool {
        let mut to = self.name.iter_mut();
        for c in name.take_while(|c| *c != 0) {
            match to.next() {
                Some(cell) if to.len() > 0 => *cell = c,
                _ => return false,
            }
        }
        for cell in to {
            *cell = 0;
        }
        true
    }

    pub fn letters(&self) -> impl Iterator<Item = u16> + Clone + '_ {
        self.name.iter().copied().take_while(|c| *c != 0)
    }
}

const FILE_ROOM: usize = 6144;

pub struct Table {
    slots: [[Slot; PADS]; SCENES],
    pub alone: [u8; SCENES],
    /// Which effects were ours when the table was last written.
    now_ours: u32,
    settling: u32,
    /// Read or filled at least once.
    known: bool,
    changed: bool,
    text: [u8; FILE_ROOM],
}

/// The task's alone.
pub fn table() -> Option<&'static mut Table> {
    state().map(|st| unsafe { &mut *st.table.get() })
}

impl Table {
    fn clear(&mut self) {
        for slot in self.slots.iter_mut().flatten() {
            *slot = Slot::EMPTY;
        }
        self.alone = [KEEP; SCENES];
        self.known = true;
    }

    pub fn slot(&mut self, scene: usize, pad: usize) -> Option<&mut Slot> {
        if !self.known {
            self.clear();
        }
        self.slots.get_mut(scene)?.get_mut(pad)
    }

    pub fn touch(&mut self) {
        self.changed = true;
    }
}

// ---------------------------------------------------------------- text

struct Writer<'a>(core::slice::IterMut<'a, u8>);

impl Writer<'_> {
    fn put(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if let Some(to) = self.0.next() {
                *to = b;
            }
        }
    }

    fn letter(&mut self, c: u16) {
        let c = u32::from(c);
        if c < 0x80 {
            self.put(&[c as u8]);
        } else if c < 0x800 {
            self.put(&[0xc0 | (c >> 6) as u8, 0x80 | (c & 0x3f) as u8]);
        } else {
            self.put(&[0xe0 | (c >> 12) as u8, 0x80 | (c >> 6 & 0x3f) as u8, 0x80 | (c & 0x3f) as u8]);
        }
    }

    fn number(&mut self, value: u32, digits: u32, keep: bool) {
        let mut place = 10u32.pow(digits.saturating_sub(1));
        while place > 0 {
            self.put(&[if keep { b'-' } else { b'0' + (value / place % 10) as u8 }]);
            place /= 10;
        }
    }
}

/// UTF-8 to UTF-16 (BMP), stopping at anything malformed.
struct Letters<'a>(core::slice::Iter<'a, u8>);

impl Iterator for Letters<'_> {
    type Item = u16;
    fn next(&mut self) -> Option<u16> {
        let first = u32::from(*self.0.next()?);
        let mut more = || self.0.next().map(|b| u32::from(*b) & 0x3f);
        let c = if first < 0x80 {
            first
        } else if first & 0xe0 == 0xc0 {
            (first & 0x1f) << 6 | more()?
        } else if first & 0xf0 == 0xe0 {
            (first & 0x0f) << 12 | more()? << 6 | more()?
        } else {
            return None;
        };
        Some(c as u16)
    }
}

fn trim(mut s: &[u8]) -> &[u8] {
    while let [b' ' | b'\r' | b'\t', rest @ ..] = s {
        s = rest;
    }
    while let [rest @ .., b' ' | b'\r' | b'\t'] = s {
        s = rest;
    }
    s
}

/// The number after `key=` in a line, if it is at most `max`.
fn field(mut text: &[u8], key: u8, max: u32) -> Option<u32> {
    while let [first, rest @ ..] = text {
        if let (true, [b'=', digits @ ..]) = (*first == key, rest) {
            let mut value = None;
            for b in digits.iter().take_while(|b| b.is_ascii_digit()).take(5) {
                value = Some(value.unwrap_or(0) * 10 + u32::from(b - b'0'));
            }
            return value.filter(|v| *v <= max);
        }
        text = rest;
    }
    None
}

/// "COMUNE/NAME.WAV" or "PAD2/NAME.WAV": the folder and the name.
fn split_folder(value: &[u8]) -> (u8, &[u8]) {
    let Some(at) = value.iter().position(|b| matches!(b, b'/' | b'\\')) else { return (ANYWHERE, value) };
    let (parent, name) = (value.get(..at).unwrap_or(&[]), value.get(at + 1..).unwrap_or(&[]));
    let folder = match parent {
        [_, _, _, n @ b'1'..=b'4'] => n - b'1',
        _ if parent.eq_ignore_ascii_case(b"COMUNE") => COMMON,
        _ => ANYWHERE,
    };
    (folder, name)
}

/// The numbers of a line, a comma between them; None where there is none.
fn numbers(text: &[u8]) -> impl Iterator<Item = Option<u32>> + '_ {
    text.split(|b| *b == b',').map(|digits| {
        let mut value = None;
        for b in trim(digits).iter().take(5) {
            value = Some(value.unwrap_or(0) * 10 + u32::from(b.checked_sub(b'0').filter(|d| *d < 10)?));
        }
        value
    })
}

fn read_effects(now_ours: &mut u32, scene: u8, key: u8, rest: &[u8]) {
    let Some(st) = state() else { return };
    let e = &st.efx;
    let kept = e.scenes.get(scene.wrapping_sub(b'A') as usize);
    let pair = || numbers(rest).take(efx::SLOTS).enumerate().fold(0, |bits, (n, v)| bits | u32::from(v == Some(1)) << n);
    match (key, kept) {
        (b'V', Some(kept)) => kept.ours.store(1 + pair(), Relaxed),
        (b'V', None) => *now_ours = pair(),
        (b'M', _) => {
            for (mode, value) in e.modes.iter().zip(numbers(rest)) {
                mode.store(value.unwrap_or(0).min(efx::OURS_ONLY), Relaxed);
            }
        }
        (b'F', _) => st.filter.read((scene.wrapping_sub(b'A') as usize, scene == b'N'), numbers(rest)),
        (b'L', _) => st.lfo.read(if scene == b'N' { lfo::NOW } else { scene.wrapping_sub(b'A') as usize }, numbers(rest)),
        (b'B', _) => {
            if let Some(Some(ms)) = numbers(rest).next() {
                st.lfo.keep_beat(ms);
            }
        }
        (b'O', _) => st.orbite.read_ways(numbers(rest)),
        (b'W', _) => st.filter.read_ways(numbers(rest)),
        _ => {
            let slot = usize::from(key == b'S');
            for (index, value) in numbers(rest).take(efx::PARAMETERS).enumerate() {
                let Some(value) = value else { continue };
                match kept {
                    Some(kept) => {
                        if let Some(to) = kept.values.get(slot).and_then(|v| v.get(index)) {
                            to.store(1 + efx::limited(slot, index, value), Relaxed);
                        }
                    }
                    None => e.set_value(slot, index, value),
                }
            }
        }
    }
}

fn write_effects(out: &mut Writer) {
    let Some(st) = state() else { return };
    let e = &st.efx;
    let mut line = |scene: u8, key: u8, values: &mut dyn Iterator<Item = u32>| {
        out.put(&[scene, b' ', key]);
        for (n, value) in values.enumerate() {
            out.put(if n == 0 { b"=" } else { b"," });
            let digits = if value > 999 { 4 } else if value > 99 { 3 } else if value > 9 { 2 } else { 1 };
            out.number(value, digits, false);
        }
        out.put(b"\r\n");
    };
    let bits = |ours: u32| (0..efx::SLOTS as u32).map(move |n| ours >> n & 1);
    line(b'N', b'M', &mut e.modes.iter().map(|m| m.load(Relaxed)));
    line(b'N', b'V', &mut bits(efx::ours()));
    for (slot, key) in [b'T', b'S'].into_iter().enumerate() {
        line(b'N', key, &mut (0..efx::PARAMETERS).map(|n| e.value(slot, n)));
    }
    line(b'N', b'W', &mut st.filter.ways().into_iter());
    line(b'N', b'F', &mut st.filter.knobs(None));
    for scene in 0..SCENES {
        if st.filter.has(scene) {
            line(b'A' + scene as u8, b'F', &mut st.filter.knobs(Some(scene)));
        }
    }
    line(b'N', b'B', &mut [st.lfo.beat()].into_iter());
    for set in 0..lfo::SETS {
        if let Some(mut values) = st.lfo.kept(set) {
            line(if set == lfo::NOW { b'N' } else { b'A' + set as u8 }, b'L', &mut values);
        }
    }
    if st.orbite.awake() {
        line(b'N', b'O', &mut st.orbite.kept_ways());
        for sky in 0..orbite::SKIES {
            line(b'X' + sky as u8, b'K', &mut st.orbite.kept_voice(sky));
            for orbit in 0..orbite::ORBITS {
                line(b'X' + sky as u8, b'1' + orbit as u8, &mut st.orbite.kept(sky, orbit));
            }
        }
    }
    for (scene, kept) in e.scenes.iter().enumerate() {
        let ours = kept.ours.load(Relaxed);
        if ours == 0 {
            continue;
        }
        let letter = b'A' + scene as u8;
        line(letter, b'V', &mut bits(ours - 1));
        for (values, key) in kept.values.iter().zip([b'T', b'S']) {
            line(letter, key, &mut values.iter().map(|v| v.load(Relaxed).saturating_sub(1)));
        }
    }
}

pub fn effects_of_now() -> u32 {
    table().map_or(0, |t| t.now_ours)
}

/// Written a little after the last change: a slider moves many times.
pub fn changed() {
    if let Some(t) = table() {
        t.settling = now().max(1);
    }
}

/// Task: a change that has settled.
pub fn step() {
    if let Some(t) = table() {
        if t.settling != 0 && now().wrapping_sub(t.settling) > 1500 {
            t.settling = 0;
            let _ = t.slot(0, 0);
            t.touch();
        }
    }
}

pub unsafe fn load() {
    let Some(t) = table() else { return };
    if t.changed {
        // Not written yet: what is in memory is newer.
        return;
    }
    let Ok(mut file) = (unsafe { File::open_read(FILE_PATH.as_ptr()) }) else {
        t.clear();
        return;
    };
    let read = unsafe { file.read(&mut t.text) };
    let _ = unsafe { file.close() };
    let Ok(count) = read else { return };
    t.clear();
    let text = unsafe { core::slice::from_raw_parts(t.text.as_ptr(), count.min(FILE_ROOM)) };
    for line in text.split(|b| *b == b'\n') {
        match trim(line) {
            [scene, b' ', b'U', b'=', on @ (b'0' | b'1'), ..] => {
                if let Some(alone) = t.alone.get_mut(scene.wrapping_sub(b'A') as usize) {
                    *alone = on - b'0';
                }
            }
            [scene, b' ', key @ (b'T' | b'S' | b'V' | b'M' | b'F' | b'W' | b'O' | b'L' | b'B'), b'=', rest @ ..] => {
                read_effects(&mut t.now_ours, *scene, *key, rest);
            }
            [sky @ b'X'..=b'Z', b' ', b'K', b'=', rest @ ..] => {
                if let Some(st) = state() {
                    st.orbite.read_voice(usize::from(sky - b'X'), numbers(rest));
                }
            }
            [sky @ b'X'..=b'Z', b' ', orbit @ b'1'..=b'6', b'=', rest @ ..] => {
                if let Some(st) = state() {
                    st.orbite.read(usize::from(sky - b'X'), usize::from(orbit - b'1'), numbers(rest));
                }
            }
            [scene, pad, kind @ (b'=' | b' '), rest @ ..] => {
                let (scene, pad) = (scene.wrapping_sub(b'A') as usize, pad.wrapping_sub(b'1') as usize);
                let Some(slot) = t.slots.get_mut(scene).and_then(|s| s.get_mut(pad)) else { continue };
                if *kind == b'=' {
                    let value = trim(rest);
                    let (folder, name) = split_folder(value);
                    slot.folder = folder;
                    slot.kind = if value == b"-" {
                        LEAVE
                    } else if value.is_empty() {
                        NONE
                    } else if slot.set_name(Letters(name.iter())) {
                        FILE
                    } else {
                        LEAVE
                    };
                } else {
                    let byte = |v: Option<u32>| v.map_or(KEEP, |v| v as u8);
                    let half = |v: Option<u32>| v.map_or(KEEP16, |v| v as u16);
                    slot.level = byte(field(rest, b'L', 59));
                    slot.mode = byte(field(rest, b'M', u32::from(MODE_PAUSE)));
                    slot.fade_in = half(field(rest, b'I', MAX_FADE_MS));
                    slot.fade_out = half(field(rest, b'O', MAX_FADE_MS));
                    slot.send = byte(field(rest, b'E', 100));
                }
            }
            _ => {}
        }
    }
}

/// True when the card has it.
pub unsafe fn store_if_changed() -> bool {
    let Some(t) = table() else { return false };
    if !t.changed {
        return true;
    }
    let mut out = Writer(t.text.iter_mut());
    out.put(HEADER);
    for (scene, pads) in t.slots.iter().enumerate() {
        let letter = b'A' + scene as u8;
        for (pad, slot) in pads.iter().enumerate() {
            let digit = b'1' + pad as u8;
            out.put(&[letter, digit, b'=']);
            match slot.kind {
                LEAVE => out.put(b"-"),
                FILE => {
                    match slot.folder {
                        COMMON => out.put(b"COMUNE/"),
                        n @ 0..=3 => out.put(&[b'P', b'A', b'D', b'1' + n, b'/']),
                        _ => {}
                    }
                    slot.letters().for_each(|c| out.letter(c));
                }
                _ => {}
            }
            out.put(&[b'\r', b'\n', letter, digit]);
            out.put(b" L=");
            out.number(u32::from(slot.level), 2, slot.level == KEEP);
            out.put(b" M=");
            out.number(u32::from(slot.mode), 1, slot.mode == KEEP);
            out.put(b" I=");
            out.number(u32::from(slot.fade_in), 4, slot.fade_in == KEEP16);
            out.put(b" O=");
            out.number(u32::from(slot.fade_out), 4, slot.fade_out == KEEP16);
            out.put(b" E=");
            out.number(u32::from(slot.send), 3, slot.send == KEEP);
            out.put(b"\r\n");
        }
    }
    for (scene, alone) in t.alone.iter().enumerate() {
        out.put(&[b'A' + scene as u8]);
        out.put(b" U=");
        out.number(u32::from(*alone), 1, *alone == KEEP);
        out.put(b"\r\n");
    }
    write_effects(&mut out);
    let left = out.0.len();
    let Ok(mut file) = (unsafe { File::create(FILE_PATH.as_ptr()) }) else { return false };
    // Always as long as the longest, so an old longer file leaves no tail.
    for b in t.text.iter_mut().rev().take(left) {
        *b = b'\n';
    }
    let written = unsafe { file.write_all(&t.text) };
    let closed = unsafe { file.close() };
    let done = written.is_ok() && closed.is_ok();
    if done {
        t.changed = false;
    }
    done
}

// ---------------------------------------------------------------- pads

/// The file on a pad: its folder and name, if it has one.
unsafe fn pad_file(pad: usize) -> Option<(u8, *const u16)> {
    unsafe {
        let path = sound_pad_settings_path(pad as u32);
        files::name_in(path).map(|name| (files::folder_in(path), name))
    }
}

pub fn lower(c: u16) -> u16 {
    if (b'A' as u16..=b'Z' as u16).contains(&c) { c + 32 } else { c }
}

/// Where a file is in the pad's list. Names without case, as on the card.
pub fn find(pad: usize, slot: &Slot) -> Option<i32> {
    let folder = if slot.folder == ANYWHERE { pad as u8 } else { slot.folder };
    files::find(pad as u32, folder, slot.letters())
}

/// Name of a file of the pad's list.
pub unsafe fn name_at(pad: u32, index: i32) -> impl Iterator<Item = u16> + Clone {
    unsafe { files::letters(sound_pad_file_name(pad, index)) }
}

/// 0 when the pads can play it as it is.
pub unsafe fn validate(pad: usize, index: i32) -> i32 {
    unsafe { sound_pad_validate(sound_pad_file_path(pad as u32, index), pad as u32, index) }
}

unsafe fn file_changes(slot: &Slot, pad: usize) -> bool {
    let current = unsafe { pad_file(pad) };
    match (slot.kind, current) {
        (FILE, Some((folder, name))) => {
            (slot.folder != ANYWHERE && slot.folder != folder)
                || !slot.letters().map(lower).eq(unsafe { files::letters(name) }.map(lower))
        }
        (FILE, None) => true,
        (NONE, current) => current.is_some(),
        _ => false,
    }
}

/// Puts the slot's file on the pad with the stock worker. True when queued.
unsafe fn apply_file(slot: &Slot, pad: usize) -> bool {
    let number = pad as u32;
    if slot.kind == NONE {
        unsafe { sound_pad_assign_request(2, core::ptr::null(), number, 0, 0, 0) };
        return false;
    }
    let index = find(pad, slot);
    let Some(index) = index.filter(|index| unsafe { validate(pad, *index) } == 0) else {
        // Not on the card any more: the pad keeps what it has.
        if let Some(st) = state() {
            st.pads.missing.fetch_or(1 << pad, Relaxed);
        }
        return false;
    };
    unsafe {
        sound_pad_stop(number);
        // The path comes back in a buffer the next pad reuses: keep it in the
        // pad's settings and queue it from there.
        sound_pad_store_path(number, sound_pad_file_path(number, index));
        let count = sound_pad_file_count(number);
        sound_pad_assign_request(0, sound_pad_settings_path(number), number, index, count as u32, 1);
    }
    true
}

/// Task: the listed pads as `slots` say.
pub unsafe fn apply(slots: &[Slot; PADS], mask: u32, change: u32) {
    let Some(st) = state() else { return };
    let p = &st.pads;
    p.missing.fetch_and(!mask, Relaxed);
    let listed = || slots.iter().enumerate().filter(|(pad, _)| mask & 1 << *pad != 0);
    let (mut changing, mut playing) = (0u32, 0u32);
    for (pad, slot) in listed() {
        // Without the card, or with a take to protect from reading it twice,
        // the files stay as they are.
        if card() && unsafe { file_changes(slot, pad) } {
            changing |= 1 << pad;
            if p.playing(pad) {
                playing |= 1 << pad;
            }
        }
    }
    if (change == CHANGE_FADE || change == CHANGE_RESTART) && playing != 0 {
        unsafe { p.fade_out_and_wait(playing) };
    }
    let mut queued = 0u32;
    let mut stock_changed = false;
    for (pad, slot) in listed() {
        if slot.level != KEEP {
            stock_changed |= unsafe { sound_pad_level(pad as u32) } != slot.level;
            unsafe { apply_level(pad as u32, slot.level) };
        }
        if slot.mode != KEEP {
            stock_changed |= p.mode(pad) != slot.mode;
            unsafe { p.set_mode(pad, slot.mode) };
        }
        // After the fade out of the old scene, which uses its own time.
        p.set_params(
            pad,
            (slot.fade_in != KEEP16).then_some(u32::from(slot.fade_in)),
            (slot.fade_out != KEEP16).then_some(u32::from(slot.fade_out)),
            (slot.send != KEEP).then_some(u32::from(slot.send)),
        );
        if changing & 1 << pad != 0 && unsafe { apply_file(slot, pad) } {
            queued |= 1 << pad;
        }
    }
    keep_settings();
    unsafe { wait_assignments(queued) };
    if change == CHANGE_RESTART {
        for pad in 0..PADS {
            if playing & queued & 1 << pad != 0 {
                unsafe { sound_pad_play(pad as u32) };
            }
        }
    }
    if stock_changed {
        save_stock_settings();
    }
}

/// Has the scene a say on any pad's file?
pub fn has_pads(scene: usize) -> bool {
    table().is_some_and(|t| t.known && t.slots.get(scene).is_some_and(|pads| pads.iter().any(|slot| slot.kind != LEAVE)))
}

/// Task: the pads of a scene.
pub unsafe fn switch(scene: usize, mask: u32) {
    let (Some(st), Some(t)) = (state(), table()) else { return };
    if !t.known {
        return;
    }
    let Some(slots) = t.slots.get(scene).copied() else { return };
    match t.alone.get(scene) {
        Some(&on) if on != KEEP => st.pads.set_alone(on != 0),
        _ => {}
    }
    unsafe { apply(&slots, mask, st.pads.change()) };
}

/// A pad as it is now.
pub unsafe fn current(pad: usize) -> Slot {
    let mut slot = Slot::EMPTY;
    let Some(st) = state() else { return slot };
    let p = &st.pads;
    let name = unsafe { pad_file(pad) };
    slot.kind = match name {
        None => NONE,
        Some((folder, name)) => {
            slot.folder = folder;
            if slot.set_name(unsafe { files::letters(name) }) {
                FILE
            } else {
                slot.name = [0; NAME + 1];
                LEAVE
            }
        }
    };
    slot.level = unsafe { sound_pad_level(pad as u32) }.min(59);
    slot.mode = p.mode(pad).min(MODE_PAUSE);
    slot.fade_in = p.fade_in_ms(pad) as u16;
    slot.fade_out = p.fade_out_ms(pad) as u16;
    slot.send = p.send_percent(pad) as u8;
    slot
}

/// Task, after a scene is saved: its pads are those of now.
pub unsafe fn remember(scene: usize) {
    let (Some(st), Some(t)) = (state(), table()) else { return };
    for pad in 0..PADS {
        let now = unsafe { current(pad) };
        if let Some(slot) = t.slot(scene, pad) {
            *slot = now;
        }
    }
    if let Some(alone) = t.alone.get_mut(scene) {
        *alone = u8::from(st.pads.alone());
    }
    t.touch();
    if card() && !recording() {
        unsafe { store_if_changed() };
    }
}
