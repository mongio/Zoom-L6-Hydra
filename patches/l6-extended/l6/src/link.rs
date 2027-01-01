//! The web editor, over the Editor port: `F0 52 00 00 4D command ... F7`.
//! The stock code looks at our messages, does not know the number and lets
//! them be. All of it is done by the task; without an editor that asks, the
//! mixer sends nothing. docs/protocollo.md has the messages.

use super::pads::{PADS, SCENES, keep_settings};
use super::files::{self, ANYWHERE};
use super::table::{self, FILE, KEEP, KEEP16, LEAVE, NAME, NONE, Slot};
use super::wire::{LONGEST, OURS, Out, unpacked};
use super::{RELEASE, aux_stereo, card, efx, now, recording, state, lfo, orbite};
use crate::rust::prelude::*;
use core::sync::atomic::Ordering::*;

const VERSION: u32 = 3;
/// The Editor port.
const CABLE: u32 = 2;

const HELLO: u8 = 0x00;
const STATUS: u8 = 0x10;
/// What (0 stereo AUX, 1 pads follow the scenes, 2 what a change does to a
/// playing pad), value.
const OPTION: u8 = 0x11;
/// Scene (3 = the pads now), pad.
const READ: u8 = 0x12;
const WRITE: u8 = 0x13;
/// First file (14 bits) of the one list.
const FILES: u8 = 0x14;
const PLAY: u8 = 0x15;
/// Scene (3 = now), 0 / 1 / 7F no matter.
const ALONE: u8 = 0x16;
/// Channel, AUX (0-1), value.
const AUX: u8 = 0x17;

/// Folder, 1 a 48 kHz copy / 2 in its place, name: the stock conversion.
const CONVERT: u8 = 0x18;

/// The effects: with nothing after, how they are; 0, slot, mode; 1, type, ours;
/// 2, slot, parameter, value (14 bits).
const EFX: u8 = 0x19;

/// A key as if pressed on the mixer: 0 scene / 1 pad, number, 1 down / 0 up.
const KEY: u8 = 0x1a;
/// OCTO: with nothing after, how it is; 0, off / on; 1, index, value (14 bits);
/// 2, preset; 3, voice, down; 4, encoders to OCTO; 5, HOLD; 6, note, down;
/// 7, page; 8, MIDI channel.
const OCTO: u8 = 0x1b;
/// Its presets: with nothing after, the names of the bank; 1, place, name: save;
/// 2, place: empty; 3, bank.
const PRESETS: u8 = 0x1c;
/// The channels' filters: with nothing after, how they are; 0, off / on; 1,
/// channel, knob, used; 2, how much they ring, how the knobs travel; 3, what the
/// mixer says goes to MIDI OUT too.
const FILTER: u8 = 0x1d;
/// ORBITE: with nothing after, how it is; 0, stop / play; 1, turn, value, to
/// (+ 64 where it may be below zero); 2, sky; 3, all together; 4, turn, a hand on
/// it; 5, turn, how far by hand (14 bits, + 8192, a whole turn is 8192); 6, way,
/// to; 7, page + 1 or 0 to close.
const ORBITE: u8 = 0x1e;
/// The LFOs. Set 0-2 the scenes, 3 now. 0, set: how they are; 1, set, LFO, value,
/// to; 2, set, set: copied; 3, ms of a beat (14 bits); 4, page of the mixer.
const LFOS: u8 = 0x1f;
const PAD_KEYS: u32 = 0x15;
const SCENE_KEYS: u32 = 0x1b;
/// A pad held from a phone that is gone is let go after this long, in ms.
const GONE: u32 = 1500;

const NOW: usize = SCENES;
const NO_MATTER: u32 = 0x7f;
const NO_MATTER_WIDE: u32 = 0x3fff;
const AT_ONCE: usize = 4;

// Answers to WRITE.
const DONE: u32 = 0;
const MISSING: u32 = 1;
const WRONG_FORMAT: u32 = 2;
const NO_CARD: u32 = 3;
const RECORDING: u32 = 4;
const BAD: u32 = 5;
/// Good but not at 48 kHz: CONVERT makes it so.
const TO_CONVERT: u32 = 6;

pub struct Link {
    buffer: [u8; 256],
    path: [u16; files::PATH],
    /// Pads held by KEY, a bit each, and when the editor last wrote.
    held: u32,
    heard: u32,
}

/// A SysEx of the Editor port: its length, then its bytes from F0 to F7.
#[function_entry_hook(editor_message)]
pub unsafe fn extended_editor(message: *const u8) {
    let length = unsafe { (message as *const u32).read() } as usize;
    if (7..=LONGEST).contains(&length) {
        let bytes = unsafe { core::slice::from_raw_parts(message.add(4), length) };
        if let (Some(0x52), Some(&OURS), Some(body), Some(st)) =
            (bytes.get(1), bytes.get(4), bytes.get(5..length - 1), state())
        {
            st.queue.push(body);
            return hook_done();
        }
    }
    hook_continue(message)
}

fn send(mut out: Out) {
    let bytes = out.end();
    unsafe { midi_send(bytes.as_ptr(), bytes.len() as u32, CABLE) };
}

pub unsafe fn step() {
    let Some(st) = state() else { return };
    let link = unsafe { &mut *st.link.get() };
    for _ in 0..4 {
        let Some(message) = st.queue.pop(&mut link.buffer) else { break };
        link.heard = now();
        unsafe { answer(message) };
    }
    let link = unsafe { &mut *st.link.get() };
    if now().wrapping_sub(link.heard) > GONE {
        st.octo.let_go(false);
    }
    if link.held != 0 && now().wrapping_sub(link.heard) > GONE {
        for pad in 0..PADS as u32 {
            unsafe { pad_key(pad, false) };
        }
    }
}

unsafe fn pad_key(pad: u32, down: bool) {
    let Some(st) = state() else { return };
    let link = unsafe { &mut *st.link.get() };
    let held = link.held >> pad & 1 != 0;
    if held != down {
        link.held ^= 1 << pad;
        unsafe { ui_event(0, u32::from(!down), PAD_KEYS + pad, 0, 0) };
    }
}

/// Changes when a pad has another file or the folders have been read again.
fn files_mark(st: &super::State) -> u32 {
    let mut mark = st.files.scans.load(Relaxed);
    for pad in 0..PADS as u32 {
        for c in unsafe { files::letters(sound_pad_settings_path(pad)) } {
            mark = mark.wrapping_mul(31).wrapping_add(u32::from(c));
        }
        mark = mark.wrapping_mul(31);
    }
    (mark ^ mark >> 14 ^ mark >> 28) & 0x3fff
}

fn byte(value: u8) -> u32 {
    if value == KEEP { NO_MATTER } else { u32::from(value) }
}
fn half(value: u16) -> u32 {
    if value == KEEP16 { NO_MATTER_WIDE } else { u32::from(value) }
}

fn send_slot(scene: usize, pad: usize, slot: &Slot) {
    // Bit 0: the file is on the card.
    let found = slot.kind != FILE || table::find(pad, slot).is_some();
    send(
        Out::new(READ)
            .plain(scene as u32)
            .plain(pad as u32)
            .plain(u32::from(slot.kind))
            .plain(u32::from(found))
            .plain(byte(slot.level))
            .plain(byte(slot.mode))
            .wide(half(slot.fade_in))
            .wide(half(slot.fade_out))
            .plain(byte(slot.send))
            .plain(u32::from(slot.folder))
            .packed(slot.letters().flat_map(u16::to_le_bytes)),
    );
}

fn read_name(slot: &mut Slot, packed: &[u8]) -> bool {
    let mut bytes = unpacked(packed);
    let letters = core::iter::from_fn(|| Some(u16::from_le_bytes([bytes.next()?, bytes.next()?])));
    slot.set_name(letters.take(NAME + 1)) && slot.name[0] != 0
}

/// The stock conversion of a file that is not at 48 kHz, here on the task: it
/// takes a while. The new file's folder and name go back.
unsafe fn convert(rest: &[u8]) {
    let fail = |result| send(Out::new(CONVERT).plain(result));
    let [folder, option @ 1..=2, name @ ..] = rest else { return fail(BAD) };
    if !card() {
        return fail(NO_CARD);
    }
    if recording() {
        return fail(RECORDING);
    }
    let Some(st) = state() else { return };
    let mut slot = Slot { folder: *folder, ..Slot::EMPTY };
    if !read_name(&mut slot, name) {
        return fail(BAD);
    }
    let Some(index) = table::find(0, &slot) else { return fail(MISSING) };
    let link = unsafe { &mut *st.link.get() };
    if unsafe { table::validate(0, index) } != 4 || !unsafe { files::write_path(0, index, &mut link.path) } {
        return fail(WRONG_FORMAT);
    }
    // The stock worker shares the conversion's memory.
    unsafe { super::pads::wait_assignments(0b1111) };
    let path = link.path.as_mut_ptr();
    let count = unsafe { sound_pad_file_count(0) }.max(0) as u32;
    if unsafe { sound_pad_convert(path, count, u32::from(*option)) } != 0 {
        return fail(WRONG_FORMAT);
    }
    let Some(name) = (unsafe { files::name_in(path) }) else { return fail(BAD) };
    send(
        Out::new(CONVERT)
            .plain(DONE)
            .plain(u32::from(unsafe { files::folder_in(path) }))
            .packed(unsafe { files::letters(name) }.take(NAME + 1).flat_map(u16::to_le_bytes)),
    );
}

unsafe fn write_slot(scene: usize, pad: usize, rest: &[u8]) -> u32 {
    let [kind, level, mode, in_low, in_high, out_low, out_high, send, folder, name @ ..] = rest else { return BAD };
    if scene > NOW || pad >= PADS || *kind > FILE {
        return BAD;
    }
    if !card() {
        return NO_CARD;
    }
    if recording() {
        return RECORDING;
    }
    let small = |value: u8, max: u8| if value <= max { value } else { KEEP };
    let wide = |low: u8, high: u8| {
        let value = u16::from(low) | u16::from(high) << 7;
        if value <= 5000 { value } else { KEEP16 }
    };
    let mut slot = Slot {
        kind: *kind,
        folder: (*folder).min(ANYWHERE),
        level: small(*level, 59),
        mode: small(*mode, table::MODE_PAUSE),
        fade_in: wide(*in_low, *in_high),
        fade_out: wide(*out_low, *out_high),
        send: small(*send, 100),
        ..Slot::EMPTY
    };
    if slot.kind == FILE {
        if !read_name(&mut slot, name) {
            return BAD;
        }
        let Some(index) = table::find(pad, &slot) else { return MISSING };
        match unsafe { table::validate(pad, index) } {
            0 => {}
            4 => return TO_CONVERT,
            _ => return WRONG_FORMAT,
        }
        slot.folder = files::folder(pad as u32, index);
        // The name as the card has it.
        slot.set_name(unsafe { table::name_at(pad as u32, index) });
    }
    let Some(st) = state() else { return BAD };
    if scene == NOW {
        let mut slots = [Slot::EMPTY; PADS];
        if let Some(to) = slots.get_mut(pad) {
            *to = slot;
        }
        unsafe { table::apply(&slots, 1 << pad, st.pads.change()) };
        return DONE;
    }
    let Some(t) = table::table() else { return BAD };
    let Some(to) = t.slot(scene, pad) else { return BAD };
    *to = slot;
    t.touch();
    let written = unsafe { table::store_if_changed() };
    if st.pads.enabled() && st.pads.scene() == Some(scene) {
        unsafe { table::switch(scene, 1 << pad) };
    }
    if written { DONE } else { NO_CARD }
}

unsafe fn status() {
    let Some(st) = state() else { return };
    let p = &st.pads;
    let mut alone = [KEEP; SCENES];
    if let Some(t) = table::table() {
        // Makes sure the table is not the zeros it starts from.
        let _ = t.slot(0, 0);
        alone = t.alone;
    }
    let mut out = Out::new(STATUS)
        .plain(u32::from(aux_stereo::stereo()))
        .plain(u32::from(p.enabled()))
        .plain(p.change())
        .plain(u32::from(p.alone()))
        .plain(p.scene().map_or(NOW, |s| s) as u32)
        .plain(unsafe { scene_saved_mask() } & 7)
        .plain(u32::from(card()) | u32::from(recording()) << 1)
        .plain(p.missing.load(Relaxed));
    for pad in 0..PADS {
        out = out.plain(if p.paused(pad) { 2 } else { u32::from(p.playing(pad)) });
    }
    for value in alone {
        out = out.plain(byte(value));
    }
    for channel in 0..aux_stereo::CHANNELS {
        for value in aux_stereo::values(channel) {
            out = out.plain(value);
        }
    }
    let (tempo, age) = efx::tempo();
    send(out.plain(efx::kind()).plain(efx::ours()).wide(tempo).wide(age).wide(files_mark(st)));
}

fn send_effects() {
    let Some(st) = state() else { return };
    let e = &st.efx;
    let mut out = Out::new(EFX).plain(efx::kind()).plain(efx::ours());
    for mode in &e.modes {
        out = out.plain(mode.load(Relaxed));
    }
    for slot in 0..efx::SLOTS {
        for index in 0..efx::PARAMETERS {
            out = out.wide(e.value(slot, index));
        }
    }
    send(out);
}

unsafe fn answer(message: &[u8]) {
    let (Some(st), Some((&command, rest))) = (state(), message.split_first()) else { return };
    let number = |n: usize| rest.get(n).map_or(0, |b| u32::from(*b));
    match command {
        HELLO => send(Out::new(HELLO).plain(VERSION).plain(0x0b).plain(RELEASE[0]).plain(RELEASE[1])),
        STATUS => unsafe { status() },
        OPTION => {
            let value = number(1);
            match number(0) {
                0 => {
                    if !recording() {
                        aux_stereo::switch(value != 0);
                    }
                }
                1 => st.pads.set_enabled(value != 0),
                2 => st.pads.set_change(value),
                _ => {}
            }
            keep_settings();
            unsafe { status() };
        }
        READ => {
            let (scene, pad) = (number(0) as usize, number(1) as usize);
            if scene > NOW || pad >= PADS {
                return;
            }
            let slot = if scene == NOW {
                unsafe { table::current(pad) }
            } else {
                table::table().and_then(|t| t.slot(scene, pad).copied()).unwrap_or(Slot::EMPTY)
            };
            send_slot(scene, pad, &slot);
        }
        WRITE => {
            let (scene, pad) = (number(0) as usize, number(1) as usize);
            let result = unsafe { write_slot(scene, pad, rest.get(2..).unwrap_or(&[])) };
            send(Out::new(WRITE).plain(scene as u32).plain(pad as u32).plain(result));
        }
        FILES => {
            let from = number(0) | number(1) << 7;
            let count = if card() { unsafe { sound_pad_file_count(0) }.max(0) as u32 } else { 0 };
            if from >= count {
                send(Out::new(FILES).wide(from).wide(count));
            }
            for n in (from..count).take(AT_ONCE) {
                let index = i32::from(unsafe { sound_pad_file_ordinal(0, n as i32) });
                let out = Out::new(FILES).wide(n).wide(count);
                send(if index < 0 {
                    out
                } else {
                    // Longer names cannot be kept in a scene: sent cut, one
                    // letter over, so the editor knows.
                    out.plain(u32::from(files::folder(0, index)))
                        .packed(unsafe { table::name_at(0, index) }.take(NAME + 1).flat_map(u16::to_le_bytes))
                });
            }
        }
        CONVERT => unsafe { convert(rest) },
        EFX => {
            match rest {
                [0, slot, mode] => {
                    unsafe { efx::set_mode(usize::from(*slot), u32::from(*mode)) };
                    table::changed();
                }
                [1, kind, ours] => unsafe { efx::choose(u32::from(*kind), *ours != 0) },
                [2, slot, index, low, high] => {
                    st.efx.set_value(usize::from(*slot), usize::from(*index), u32::from(*low) | u32::from(*high) << 7);
                    table::changed();
                }
                _ => {}
            }
            send_effects();
        }
        KEY => {
            let (index, down) = (number(1), number(2) != 0);
            match number(0) {
                // Down and up at once: held, a scene would be written over.
                0 if (index as usize) < SCENES && !down => {}
                0 if (index as usize) < SCENES => unsafe {
                    ui_event(orbite::PLAIN, 0, SCENE_KEYS + index, 0, 0);
                    ui_event(orbite::PLAIN, 1, SCENE_KEYS + index, 0, 0);
                },
                1 if (index as usize) < PADS => unsafe { pad_key(index, down) },
                _ => {}
            }
        }
        OCTO => {
            st.octo.wake();
            match rest {
                [0, on] => unsafe { st.octo.turn(*on != 0) },
                [1, index, low, high] => {
                    st.octo.set(usize::from(*index), u32::from(*low) | u32::from(*high) << 7);
                    st.octo.stale();
                }
                [2, preset] => {
                    let _ = st.octo.load(usize::from(*preset));
                }
                [3, voice, down] => st.octo.voice(usize::from(*voice), *down != 0, true),
                [4, mine] => st.octo.set_mine(*mine != 0),
                [5, hold] => {
                    st.octo.set_hold(*hold != 0);
                    st.octo.mark();
                }
                [6, note, down] => st.octo.key(u32::from(*note), if *down != 0 { 100 } else { 0 }, true),
                [7, page] => st.octo.press_page(usize::from(*page)),
                [8, channel] => {
                    st.octo.set_channel(u32::from(*channel));
                    st.octo.mark();
                }
                _ => {}
            }
            send(st.octo.report(Out::new(OCTO)));
        }
        FILTER => {
            let f = &st.filter;
            match rest {
                [0, on] => f.turn_on(*on != 0),
                [1, channel, knob, used] => f.put(usize::from(*channel), u32::from(*knob), *used != 0),
                [2, ring, travel] => f.set_ways([u32::from(*ring), u32::from(*travel), f.ways()[2]]),
                [3, out] => f.set_ways([f.ways()[0], f.ways()[1], u32::from(*out)]),
                _ => {}
            }
            send(f.report(Out::new(FILTER)));
        }
        LFOS => {
            let l = &st.lfo;
            l.wake();
            let set = match rest {
                [0, set] | [1, set, ..] => usize::from(*set),
                [2, _, to] => usize::from(*to),
                _ => lfo::NOW,
            };
            match rest {
                [1, set, n, index, to] => l.set(usize::from(*set), usize::from(*n), usize::from(*index), u32::from(*to)),
                [2, from, to] => l.copy(usize::from(*from), usize::from(*to)),
                [3, low, high] => l.set_beat(u32::from(*low) | u32::from(*high) << 7),
                [4, page] => l.open(u32::from(*page)),
                _ => {}
            }
            send(l.report(Out::new(LFOS), set));
        }
        ORBITE => {
            let o = &st.orbite;
            o.wake();
            match rest {
                [0, on] => o.play(*on != 0),
                [1, orbit, index, to] => o.set_plain(usize::from(*orbit), usize::from(*index), i32::from(*to)),
                [2, sky] => o.go_sky(usize::from(*sky)),
                [3] => o.all_together(),
                [4, orbit, down] => o.hand(usize::from(*orbit), *down != 0),
                [5, orbit, low, high] => o.shift(usize::from(*orbit), (i32::from(*low) | i32::from(*high) << 7) - 8192),
                [6, way, to] => o.set_way(usize::from(*way), u32::from(*to)),
                [8, index, to] => o.set_voice(usize::from(*index), u32::from(*to)),
                [7, 0] => o.leave(),
                [7, page] => o.press_page(usize::from(*page) - 1),
                _ => {}
            }
            send(o.report(Out::new(ORBITE), &st.octo));
        }
        PRESETS => {
            st.octo.wake();
            let result = |what: u32, result: u32| send(Out::new(PRESETS).plain(what).plain(result));
            match rest {
                [1, place, name @ ..] => result(1, unsafe { st.octo.save(usize::from(*place), name) }),
                [2, place] => result(2, unsafe { st.octo.empty(usize::from(*place)) }),
                [3, bank] => result(3, unsafe { st.octo.go(usize::from(*bank)) }),
                _ => (0..2).for_each(|half| send(st.octo.names(half, Out::new(PRESETS).plain(0)))),
            }
        }
        PLAY => {
            let pad = number(0);
            if (pad as usize) < PADS && !recording() {
                unsafe {
                    if number(1) != 0 { sound_pad_play(pad) } else { st.pads.stop(pad) }
                }
            }
        }
        ALONE => {
            let (scene, value) = (number(0) as usize, number(1));
            if scene == NOW {
                st.pads.set_alone(value == 1);
                keep_settings();
            } else if let Some(t) = table::table() {
                let _ = t.slot(0, 0);
                if let Some(alone) = t.alone.get_mut(scene) {
                    *alone = if value == NO_MATTER { KEEP } else { u8::from(value != 0) };
                    t.touch();
                    if st.pads.scene() == Some(scene) && value != NO_MATTER {
                        st.pads.set_alone(value != 0);
                        keep_settings();
                    }
                }
            }
            unsafe { status() };
        }
        AUX => aux_stereo::set(number(0) as usize, number(1) as usize, number(2)),
        _ => {}
    }
}

const _: () = assert!(LEAVE == 0 && NONE == 1);
