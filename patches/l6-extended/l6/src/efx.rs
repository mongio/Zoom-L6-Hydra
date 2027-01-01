//! Two effects more, without taking any away: TIMELAG next to Room and SCIA
//! next to Spring (both from the L6max Extended).
//!
//! The firmware keeps, in RAM, a row of functions for each effect type; choosing
//! an effect copies the type's row to the running one. Here the rows of Room and
//! Spring are ours or the stock ones, set right before each choice. The effects
//! work in the same memory as the stock ones, one at a time as ever.
//!
//! SEL goes Hall, Room, TIMELAG, Spring, SCIA, Delay, Echo: with ours the light of
//! Room or Spring goes out for a moment on every beat, together with TAP. A slot can also be kept to one of its two.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::pads::SCENES;
use super::{now, state};
use crate::rust::prelude::*;

#[path = "lastra.rs"]
mod lastra;
#[path = "linea.rs"]
pub mod linea;
#[path = "math.rs"]
mod math;
#[path = "scia.rs"]
mod scia;
#[path = "timelag.rs"]
mod timelag;

/// Room and Spring.
pub const SLOTS: usize = 2;
pub const PARAMETERS: usize = 8;
const FIRST: u32 = 1;

pub const BOTH: u32 = 0;
pub const STOCK_ONLY: u32 = 1;
pub const OURS_ONLY: u32 = 2;

/// Least, most and first value of every parameter: times in ms, 0/1, and the
/// rest in hundredths.
const RANGES: [[[u16; 3]; PARAMETERS]; SLOTS] = [
    // TIMELAG: tempo, ripetizioni, tono, usura, saturazione, ping-pong, larghezza, hold.
    [[20, 3400, 1500], [0, 100, 60], [0, 100, 60], [0, 100, 25], [0, 100, 30], [0, 1, 0], [0, 50, 0], [0, 1, 0]],
    // SCIA: tempo, ripetizioni, tono eco, decadimento, smorzamento, dimensione, modulazione, eco > riverbero.
    [[20, 2000, 375], [0, 100, 45], [0, 100, 60], [0, 100, 70], [0, 100, 35], [50, 150, 100], [0, 100, 40], [0, 100, 50]],
];
const TIME: usize = 0;
const HOLD: usize = 7;
/// ms.
const SHORTEST_BEAT: u32 = 240;
const BEAT_LIGHT: u32 = 80;

/// A row of the firmware's table: the block, two starts (before the memory is
/// cleared and after), the setters of the two stock parameters, their most.
type Row = [u32; 7];
const ROWS: usize = 0x800e_2bfc;
/// The running row's block; 0 while an effect is changed.
const RUNNING: *const u32 = 0x8042_a198 as *const u32;
/// Its first 256 bytes stay the firmware's.
const WORKSPACE: usize = 0x809c_5400 + 0x100;
const WORKSPACE_BYTES: usize = 0xb_b800 - 0x100;
const _: () = assert!(core::mem::size_of::<scia::Scia>() <= WORKSPACE_BYTES);
const _: () = assert!(core::mem::size_of::<timelag::TimeLag>() <= WORKSPACE_BYTES);
const _: () = assert!(core::mem::align_of::<scia::Scia>() <= 32);
const RATE: f32 = 48_000.0;
const FRAMES: usize = 64;
const FASTEST_TAP: u32 = 200;

/// What a scene keeps: value + 1, 0 = nothing kept.
pub struct Kept {
    pub ours: AtomicU32,
    pub values: [[AtomicU32; PARAMETERS]; SLOTS],
}

/// Zeros are a mixer that has never been set.
pub struct Efx {
    /// The stock rows, once read.
    stock: [[AtomicU32; 7]; SLOTS],
    pub modes: [AtomicU32; SLOTS],
    /// Bit per slot: ours is the one there.
    ours: AtomicU32,
    /// As in `Kept`.
    values: [[AtomicU32; PARAMETERS]; SLOTS],
    /// Slot + 1 whose effect is set up in the workspace.
    live: AtomicU32,
    changed: AtomicU32,
    /// 1 + ours, for the next choice by number.
    asked: AtomicU32,
    /// Scene + 1 to be remembered.
    remember: AtomicU32,
    pub scenes: [Kept; SCENES],
    /// What the LFOs add, in thousandths of a value's range.
    moves: [[core::sync::atomic::AtomicI32; PARAMETERS]; SLOTS],
    /// What the lights show: 0, or 2 * (type + 1), + 1 on the beat.
    blinking: AtomicU32,
    /// The last press of TAP, whatever the effect.
    pressed: AtomicU32,
    /// When a beat fell: the last tap.
    beat: AtomicU32,
}

macro_rules! efx {
    ($otherwise:expr) => {
        match state() {
            Some(st) => &st.efx,
            None => return $otherwise,
        }
    };
}

fn slot_of(kind: u32) -> Option<usize> {
    (kind.wrapping_sub(FIRST) < SLOTS as u32).then(|| (kind - FIRST) as usize)
}

/// A value as the parameter can be.
pub fn limited(slot: usize, index: usize, value: u32) -> u32 {
    RANGES.get(slot).and_then(|r| r.get(index)).map_or(0, |r| value.clamp(u32::from(r[0]), u32::from(r[1])))
}

pub fn kind() -> u32 {
    unsafe { mixer_efx_type(0) & 0xff }
}

impl Efx {
    fn is_ours(&self, slot: usize) -> bool {
        self.ours.load(Acquire) & 1 << slot != 0
    }

    pub fn value(&self, slot: usize, index: usize) -> u32 {
        let first = RANGES.get(slot).and_then(|r| r.get(index)).map_or(0, |r| u32::from(r[2]));
        match self.values.get(slot).and_then(|v| v.get(index)).map_or(0, |v| v.load(Relaxed)) {
            0 => first,
            kept => kept - 1,
        }
    }

    /// As it is heard: with what the LFOs add. Switches stay as set.
    fn moved(&self, slot: usize, index: usize) -> u32 {
        let value = self.value(slot, index);
        let by = self.moves.get(slot).and_then(|m| m.get(index)).map_or(0, |m| m.load(Relaxed));
        let Some([low, high, _]) = RANGES.get(slot).and_then(|r| r.get(index)).copied() else { return value };
        if by == 0 || high - low < 2 {
            return value;
        }
        (value as i32 + by * i32::from(high - low) / 1000).clamp(i32::from(low), i32::from(high)) as u32
    }

    /// From the LFOs, every step.
    pub fn set_moves(&self, moves: &[[i32; PARAMETERS]; SLOTS]) {
        for (slot, (cells, moves)) in self.moves.iter().zip(moves).enumerate() {
            let mut new = false;
            for (cell, to) in cells.iter().zip(moves) {
                new |= cell.swap(*to, Relaxed) != *to;
            }
            if new {
                self.changed.fetch_or(1 << slot, Release);
            }
        }
    }

    pub fn set_value(&self, slot: usize, index: usize, value: u32) {
        if let Some(cell) = self.values.get(slot).and_then(|v| v.get(index)) {
            cell.store(limited(slot, index, value) + 1, Relaxed);
            self.changed.fetch_or(1 << slot, Release);
        }
    }

    /// The row of the slot, as the next choice of its type will take it.
    fn put(&self, slot: usize, ours: bool) {
        let Some(stock) = self.stock.get(slot) else { return };
        if stock[0].load(Relaxed) == 0 {
            return;
        }
        let mut row: Row = [0; 7];
        for (to, from) in row.iter_mut().zip(stock) {
            *to = from.load(Relaxed);
        }
        if ours {
            row[0] = if slot == 0 { timelag_block as *const () } else { scia_block as *const () } as usize as u32 | 1;
            row[1] = efx_stop as *const () as usize as u32 | 1;
            row[2] = if slot == 0 { timelag_start as *const () } else { scia_start as *const () } as usize as u32 | 1;
            row[3] = 0;
            row[4] = 0;
            self.ours.fetch_or(1 << slot, Release);
        } else {
            self.ours.fetch_and(!(1 << slot), Release);
        }
        for (n, value) in row.into_iter().enumerate() {
            unsafe { row_at(slot).add(n).write_volatile(value) };
        }
    }

    /// The one a slot starts from, when nothing says which.
    fn put_first(&self, slot: usize) {
        self.put(slot, self.modes.get(slot).is_some_and(|m| m.load(Relaxed) == OURS_ONLY));
    }
}

fn row_at(slot: usize) -> *mut u32 {
    (ROWS + 28 * (FIRST as usize + slot)) as *mut u32
}

/// The running effect is another one than the type's row says: choose it again.
unsafe fn sync() {
    let kind = kind();
    let Some(slot) = slot_of(kind) else { return };
    unsafe {
        if RUNNING.read_volatile() != row_at(slot).read_volatile() {
            efx_apply(0, kind, efx_parameter(kind, 0, 0), efx_parameter(kind, 1, 0), 1);
        }
    }
}

/// Task, once, before anything else here.
pub fn begin() {
    let e = efx!(());
    for (slot, stock) in e.stock.iter().enumerate() {
        for (n, to) in stock.iter().enumerate().rev() {
            to.store(unsafe { row_at(slot).add(n).read_volatile() }, Relaxed);
        }
    }
}

/// Task, once the card's table is read at the start.
pub unsafe fn restore(ours: u32) {
    let e = efx!(());
    for slot in 0..SLOTS {
        match e.modes[slot].load(Relaxed) {
            STOCK_ONLY => e.put(slot, false),
            OURS_ONLY => e.put(slot, true),
            _ => e.put(slot, ours & 1 << slot != 0),
        }
    }
    unsafe { sync() };
}

/// Time of our effect in ms and how long ago its last beat was; 0 without.
pub fn tempo() -> (u32, u32) {
    let e = efx!((0, 0));
    match slot_of(kind()).filter(|slot| e.is_ours(*slot)) {
        Some(slot) => {
            let time = e.value(slot, TIME).max(1);
            (time, now().wrapping_sub(e.beat.load(Relaxed)) % time)
        }
        None => (0, 0),
    }
}

pub fn ours() -> u32 {
    efx!(0).ours.load(Acquire)
}

pub unsafe fn set_mode(slot: usize, mode: u32) {
    let e = efx!(());
    let Some(cell) = e.modes.get(slot) else { return };
    cell.store(mode.min(OURS_ONLY), Relaxed);
    if mode != BOTH {
        e.put(slot, mode == OURS_ONLY);
        unsafe { sync() };
    }
}

/// From the editor: the effect of this type, ours or the stock one.
pub unsafe fn choose(kind_wanted: u32, ours: bool) {
    let e = efx!(());
    if kind_wanted > 4 {
        return;
    }
    if kind_wanted == kind() {
        if let Some(slot) = slot_of(kind_wanted) {
            e.put(slot, ours);
            unsafe { sync() };
        }
    } else {
        e.asked.store(1 + u32::from(ours), Release);
        unsafe { efx_choose(1, kind_wanted) };
        e.asked.store(0, Release);
    }
}

/// SEL (`number` 0: the next one), and the choices by number of MIDI and editor.
#[function_entry_hook(efx_choose)]
pub unsafe fn extended_choose(number: u32, wanted: u32) {
    let Some(st) = state() else { return hook_continue(number, wanted) };
    let (e, from) = (&st.efx, kind());
    if number == 0 {
        if let Some(slot) = slot_of(from) {
            if e.modes[slot].load(Relaxed) == BOTH && !e.is_ours(slot) && e.stock[slot][0].load(Relaxed) != 0 {
                e.put(slot, true);
                unsafe { sync() };
                return hook_done();
            }
        }
    }
    let to = if number != 0 { wanted } else if from > 3 { 0 } else { from + 1 };
    if to != from {
        if let Some(slot) = slot_of(to) {
            match e.asked.swap(0, AcqRel) {
                0 => e.put_first(slot),
                asked => e.put(slot, asked == 2),
            }
        }
    }
    hook_continue(number, wanted)
}

/// TAP: the time between taps is the time of the echoes.
#[function_entry_hook(efx_tap)]
pub unsafe fn extended_tap() {
    let Some(st) = state() else { return hook_continue() };
    // Two presses closer than 300 BPM are one with a bad contact.
    if now().wrapping_sub(st.efx.pressed.load(Relaxed)) < FASTEST_TAP {
        return hook_done();
    }
    st.efx.pressed.store(now(), Relaxed);
    if st.orbite.page().is_some() {
        st.orbite.all_together();
        return hook_done();
    }
    st.lfo.tapped();
    let Some(slot) = slot_of(kind()).filter(|slot| st.efx.is_ours(*slot)) else { return hook_continue() };
    unsafe {
        st.efx.beat.store(now(), Relaxed);
        // As the stock code does for Delay and Echo.
        if efx_tap_first.read() != 0 {
            efx_tap_first.write(0);
            efx_tap_begin();
        } else {
            let mut ms = 0u16;
            if efx_tap_interval(&mut ms) != 0 {
                st.efx.set_value(slot, TIME, u32::from(ms));
            }
        }
        efx_tap_timer(0, 0x8004_0489, 3000);
    }
    hook_done()
}

// ---------------------------------------------------------------- scenes

/// Before the stock recall, which chooses the scene's effect.
pub fn before_recall(scene: usize) {
    let e = efx!(());
    if unsafe { scene_saved_mask() } & 1 << scene != 0 {
        if let Some(st) = state() {
            st.filter.recall(scene);
            st.lfo.recall(scene);
        }
    }
    let Some(kept) = e.scenes.get(scene) else { return };
    if unsafe { scene_saved_mask() } & 1 << scene == 0 {
        return;
    }
    let ours = kept.ours.load(Relaxed);
    for slot in 0..SLOTS {
        if e.modes[slot].load(Relaxed) == BOTH {
            e.put(slot, ours != 0 && (ours - 1) & 1 << slot != 0);
        }
        if ours != 0 {
            for (to, from) in e.values[slot].iter().zip(&kept.values[slot]) {
                to.store(from.load(Relaxed), Relaxed);
            }
            e.changed.fetch_or(1 << slot, Release);
        }
    }
}

/// After it: the same type, but another effect.
pub unsafe fn after_recall() {
    unsafe { sync() };
}

pub fn scene_saved(scene: u32) {
    efx!(()).remember.store(scene + 1, Release);
}

/// Task, every 10 ms. True when a scene has taken the effects of now.
pub fn step() -> bool {
    let e = efx!(false);
    let kind = kind();
    match slot_of(kind).filter(|slot| e.is_ours(*slot)) {
        Some(slot) => {
            // On the beat TAP lights up and the effect's own light goes out: two
            // lights, one time. A time too short to see beats every so many.
            let mut beat = e.value(slot, TIME).max(1);
            while beat < SHORTEST_BEAT {
                beat *= 2;
            }
            let before = e.blinking.load(Relaxed);
            if before & !1 != 2 * (kind + 1) {
                e.beat.store(now(), Relaxed);
            }
            let on_beat = now().wrapping_sub(e.beat.load(Relaxed)) % beat < BEAT_LIGHT;
            let phase = 2 * (kind + 1) + u32::from(on_beat);
            if before != phase {
                e.blinking.store(phase, Relaxed);
                light(kind, !on_beat);
                tap_light(on_beat);
            }
        }
        None => {
            if e.blinking.swap(0, Relaxed) != 0 {
                light(kind, true);
                // Delay and Echo have already taken TAP's light for theirs.
                if kind < 3 {
                    tap_light(false);
                }
            }
        }
    }
    let remember = e.remember.swap(0, AcqRel) as usize;
    let Some(kept) = remember.checked_sub(1).and_then(|scene| e.scenes.get(scene)) else { return false };
    if let Some(st) = state() {
        st.filter.remember(remember - 1);
        st.lfo.remember(remember - 1);
    }
    kept.ours.store(1 + e.ours.load(Relaxed), Relaxed);
    for slot in 0..SLOTS {
        for (index, to) in kept.values[slot].iter().enumerate() {
            to.store(1 + e.value(slot, index), Relaxed);
        }
    }
    true
}

fn tap_light(on: bool) {
    unsafe { panel_light(0, 5, 0, if on { 0x10 } else { 0 }) };
}

fn light(shown: u32, on: bool) {
    unsafe {
        panel_efx_light(shown, u32::from(on));
        // SEL pressed meanwhile: this light is not to stay.
        if kind() != shown {
            panel_efx_light(shown, 0);
        }
    }
}

// ---------------------------------------------------------------- audio

/// The rows' functions get two stock addresses; the second one's word 1 is the
/// block: 64 frames of left, then of right, full scale at +-1.
unsafe extern "C" fn efx_stop(_: *mut u8, _: *mut u8) {
    if let Some(st) = state() {
        st.efx.live.store(0, Release);
    }
}

fn part(value: u32) -> f32 {
    value as f32 * 0.01
}

fn timelag_values(e: &Efx) -> timelag::Parameters {
    let v = |index| e.moved(0, index);
    timelag::Parameters {
        time_ms: v(0) as f32,
        feedback: part(v(1)),
        tone: part(v(2)),
        wear: part(v(3)),
        drive: part(v(4)),
        ping_pong: v(5) != 0,
        spread: part(v(6)),
        hold: v(7) != 0,
    }
}

fn scia_values(e: &Efx) -> scia::Parameters {
    let v = |index| e.moved(1, index);
    scia::Parameters {
        time_ms: v(0) as f32,
        feedback: part(v(1)),
        tone: part(v(2)),
        decay: part(v(3)),
        damping: part(v(4)),
        size: part(v(5)),
        modulation: part(v(6)),
        mix: part(v(7)),
    }
}

/// The running block is already the new one, silent until `live` says so.
unsafe extern "C" fn timelag_start(_: *mut u8, _: *mut u8) {
    let e = efx!(());
    // Holding a loop that is still empty would be silence for ever.
    e.set_value(0, HOLD, 0);
    unsafe {
        memory_set(WORKSPACE as *mut u8, 0, core::mem::size_of::<timelag::TimeLag>());
        (*(WORKSPACE as *mut timelag::TimeLag)).init(timelag_values(e), RATE);
    }
    e.live.store(1, Release);
}

unsafe extern "C" fn scia_start(_: *mut u8, _: *mut u8) {
    let e = efx!(());
    unsafe {
        memory_set(WORKSPACE as *mut u8, 0, core::mem::size_of::<scia::Scia>());
        (*(WORKSPACE as *mut scia::Scia)).init(scia_values(e), RATE);
    }
    e.live.store(2, Release);
}

/// Left and right of the block, checked; None when it must stay silent.
unsafe fn sides<'a>(block: *mut u8, live: u32) -> Option<(&'a Efx, &'a mut [f32], &'a mut [f32])> {
    unsafe { follow_fade(block) };
    let buffer = unsafe { block.cast::<*mut f32>().add(1).read() };
    let e = state().map(|st| &st.efx).filter(|e| e.live.load(Acquire) == live);
    let good = unsafe { math::loudness(buffer) } < 1.0e6;
    let (Some(e), true) = (e, good) else {
        unsafe { silence(buffer) };
        return None;
    };
    unsafe {
        Some((
            e,
            core::slice::from_raw_parts_mut(buffer, FRAMES),
            core::slice::from_raw_parts_mut(buffer.add(FRAMES), FRAMES),
        ))
    }
}

/// The firmware's own fade of the effect goes on only if the block takes each of
/// its steps: the last one is where it is at the end of the block. A choice waits
/// for it.
unsafe fn follow_fade(block: *mut u8) {
    unsafe {
        let link = block.cast::<*const *mut u32>().add(7).read();
        let steps = block.cast::<*const u32>().add(8).read();
        if link.is_null() || steps.is_null() {
            return;
        }
        let to = link.read();
        if !to.is_null() {
            to.write_volatile(steps.add(FRAMES - 1).read_volatile());
        }
    }
}

unsafe fn silence(buffer: *mut f32) {
    for n in 0..2 * FRAMES {
        unsafe { buffer.add(n).write_volatile(0.0) };
    }
}

/// Never a bad value to the mixer.
unsafe fn check(left: *mut f32) {
    if !(unsafe { math::loudness(left) } < 1.0e6) {
        unsafe { silence(left) };
    }
}

unsafe extern "C" fn timelag_block(_: *mut u8, block: *mut u8) {
    let Some((e, left, right)) = (unsafe { sides(block, 1) }) else { return };
    let effect = unsafe { &mut *(WORKSPACE as *mut timelag::TimeLag) };
    if e.changed.load(Relaxed) & 1 != 0 && e.changed.fetch_and(!1, AcqRel) & 1 != 0 {
        effect.set_parameters(timelag_values(e));
    }
    effect.process_block(left, right);
    unsafe { check(left.as_mut_ptr()) };
}

unsafe extern "C" fn scia_block(_: *mut u8, block: *mut u8) {
    let Some((e, left, right)) = (unsafe { sides(block, 2) }) else { return };
    let effect = unsafe { &mut *(WORKSPACE as *mut scia::Scia) };
    if e.changed.load(Relaxed) & 2 != 0 && e.changed.fetch_and(!2, AcqRel) & 2 != 0 {
        effect.set_parameters(scia_values(e));
    }
    effect.process_block(left, right);
    unsafe { check(left.as_mut_ptr()) };
}
