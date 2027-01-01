//! AUX stereo, the way of the L6max Extended:
//!
//! - Mono: the stock two mono sends, nothing changes.
//! - Stereo: AUX SEND 1 is the left side and AUX SEND 2 the right side of one
//!   send. The AUX 1 knob sets how much of the channel goes there (with AUX 1's
//!   pre/post and mute); the AUX 2 knob is its position there, a pan of its own
//!   that starts from the main one. One mute per channel: both AUX buttons
//!   show and change the same.
//!
//! The choice is in the two bytes thade's firmware uses for his stereo AUX.
//! What the mono sends were is kept until power-off.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::{CONFIG, now, recording, state};
use crate::rust::prelude::*;

const MODE_BYTES: usize = CONFIG + 0x30d;
const STEREO: [u8; 2] = [0xa5, 0x5a];

pub const B: usize = 0x2001_0a48;
pub const C: usize = 0x2001_6f68;
pub const LANES: usize = 10;
pub const CHANNELS: usize = 6;

/// Mixer record of a lane, 0x15 bytes.
const RECORD: usize = 0x15;
pub const REC_PAN: usize = 0x08;
pub const REC_AUX: usize = 0x0c;
const REC_MUTE: usize = 0x0e;
/// The send a mute keeps.
const REC_KEPT: usize = 0x10;

/// Mono pan: left T[p], right T[127 - p]. Balance of a stereo channel: left lane
/// T[p], right lane T[127 - p]. Send v: T[127 - v].
pub const PAN_LAW: usize = 0x8008_db18;
pub const BALANCE_LAW: usize = 0x8007_b6c0;
pub const SEND_LAW: usize = 0x8008_dd24;

const VIEW_AUX1: u8 = 4;
const VIEW_AUX2: u8 = 5;
const VIEW_PAN: u32 = 7;
const KEY_AUX1: u32 = 16;
const KEY_AUX2: u32 = 17;
const HOLD_MS: u32 = 1500;
const SHOW_MS: u32 = 2000;

pub struct Aux {
    /// Per channel, what AUX 2 was in the other mode: value, bit 8 valid, bit 9
    /// mute, bits 10-16 the kept send.
    parked_mono: [AtomicU32; CHANNELS],
    parked_stereo: [AtomicU32; CHANNELS],
    /// A reset wrote the gains directly: compute them again.
    redo: AtomicU32,
    // The hold of the two keys (task).
    held_since: AtomicU32,
    holding: AtomicU32,
    up: AtomicU32,
    polled_at: AtomicU32,
    shown_until: AtomicU32,
}

pub fn table(base: usize, index: usize) -> f32 {
    unsafe { ((base + 4 * index.min(127)) as *const f32).read_volatile() }
}
pub fn c_u8(offset: usize) -> u8 {
    unsafe { ((C + offset) as *const u8).read_volatile() }
}
pub fn c_f32(offset: usize) -> f32 {
    unsafe { ((C + offset) as *const f32).read_volatile() }
}
fn record(lane: usize, field: usize) -> *mut u8 {
    (CONFIG + RECORD * lane + field) as *mut u8
}
pub fn get(lane: usize, field: usize) -> usize {
    (unsafe { record(lane, field).read_volatile() } as i8).clamp(0, 127) as usize
}
fn put(lane: usize, field: usize, value: usize) {
    unsafe { record(lane, field).write_volatile(value as u8) }
}

pub fn stereo() -> bool {
    let bytes = MODE_BYTES as *const u8;
    state().is_some() && unsafe { bytes.read_volatile() == STEREO[0] && bytes.add(1).read_volatile() == STEREO[1] }
}

/// First lane of a panel channel, and its right one if it is stereo.
pub fn lanes(channel: usize) -> (usize, Option<usize>) {
    if channel < 2 {
        (channel, None)
    } else {
        (2 * channel - 2, Some(2 * channel - 1))
    }
}

/// The AUX 2 value the stock code last set for a lane, from its gain.
pub fn position(lane: usize) -> usize {
    let gain = c_f32(0x160 + 8 * lane);
    let (mut best, mut best_error) = (64, f32::MAX);
    for value in 0..128 {
        let error = (table(SEND_LAW, 127 - value) - gain).abs();
        if error < best_error {
            (best, best_error) = (value, error);
        }
    }
    best
}

/// The two gains of a lane in stereo, as ramps like the stock ones.
unsafe fn update(lane: usize) {
    let mut gain = c_f32(0x110 + 8 * lane);
    if unsafe { ((C + 0x114 + 8 * lane) as *const u8).read_volatile() } != 0 {
        gain *= c_f32(0x70 + 4 * lane) * c_f32(0x98 + 4 * lane);
    }
    let p = position(lane);
    let (left, right) = if lane < 2 {
        (table(PAN_LAW, p), table(PAN_LAW, 127 - p))
    } else if lane % 2 == 0 {
        (table(BALANCE_LAW, p), 0.0)
    } else {
        (0.0, table(BALANCE_LAW, 127 - p))
    };
    unsafe {
        mixer_gain_ramp((B + 0x5e84 + 4 * lane) as *mut f32, 0x10, (B + 0x5fc4 + 12 * lane) as *mut u8, gain * left);
        mixer_gain_ramp((B + 0x5eac + 4 * lane) as *mut f32, 0x10, (B + 0x603c + 12 * lane) as *mut u8, gain * right);
    }
}

fn moved(lane: usize, row: u32) -> bool {
    state().is_some_and(|st| st.lfo.owns(lane, row))
}

#[function_entry_hook(mixer_update_lane_gain)]
pub unsafe fn extended_lane_gain(lane: u32, row: u32, ramp: u32) {
    if moved(lane as usize, row) {
        // An LFO has it: its next step takes the new values.
        return hook_done();
    }
    if (row == 1 || row == 2) && (lane as usize) < LANES && stereo() {
        unsafe { update(lane as usize) };
        return hook_done();
    }
    hook_continue(lane, row, ramp)
}

/// Scenes and start: the stock code asks for every gain by itself; the AUX
/// ones are asked again right after, as they are in stereo.
#[function_entry_hook(mixer_recompute_gains)]
pub unsafe fn extended_recompute(ramp: u32) {
    let done = hook_continue(ramp);
    if stereo() {
        for lane in (0..LANES).filter(|lane| !moved(*lane, 1)) {
            unsafe { update(lane) };
        }
    }
    done
}

fn ask_redo() {
    if let Some(st) = state() {
        st.aux.redo.store(1, Release);
    }
}

#[function_entry_hook(mixer_reset_1)]
pub unsafe fn extended_reset_1(flag: u32) {
    let done = hook_continue(flag);
    ask_redo();
    done
}

#[function_entry_hook(mixer_reset_2)]
pub unsafe fn extended_reset_2(flag: u32) {
    let done = hook_continue(flag);
    ask_redo();
    done
}

fn view() -> u8 {
    unsafe { panel_view.read() }
}

/// In the AUX 2 view: ring and light of the channel as they are in stereo.
fn show_channel(channel: usize) {
    if view() == VIEW_AUX2 {
        let (lane, _) = lanes(channel);
        unsafe {
            panel_draw_ring(channel as u32, VIEW_PAN, get(lane, REC_AUX + 1) as u32);
            panel_mute_light(channel as u32, get(lane, REC_MUTE) as u32);
        }
    }
}

/// AUX 2's mute is AUX 1's.
fn mirror_mute(channel: usize) {
    let (lane, _) = lanes(channel);
    put(lane, REC_MUTE + 1, get(lane, REC_MUTE));
}

#[function_entry_hook(mixer_aux_mute_toggle)]
pub unsafe fn extended_aux_mute(bus: u32, channel: u32) {
    if bus <= 1 && (channel as usize) < CHANNELS && stereo() {
        let done = hook_continue(0, channel);
        mirror_mute(channel as usize);
        show_channel(channel as usize);
        return done;
    }
    hook_continue(bus, channel)
}

#[function_entry_hook(mixer_aux_knob)]
pub unsafe fn extended_aux_knob(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) {
    let done = hook_continue(channel, mode, absolute, delta, value);
    if (channel as usize) < CHANNELS && (mode == 4 || mode == 5) && stereo() {
        mirror_mute(channel as usize);
        show_channel(channel as usize);
    }
    done
}

/// In stereo the AUX 2 view shows positions: the rings are those of PAN.
#[function_entry_hook(panel_draw_ring)]
pub unsafe fn extended_ring(channel: u32, view: u32, value: u32) {
    let view = if view == u32::from(VIEW_AUX2) && stereo() { VIEW_PAN } else { view };
    hook_continue(channel, view, value)
}

fn set_position(channel: usize, value: usize) {
    let value = value.min(127);
    let (lane, other) = lanes(channel);
    put(lane, REC_AUX + 1, value);
    let gain = table(SEND_LAW, 127 - value);
    for l in [Some(lane), other].into_iter().flatten() {
        unsafe { ((C + 0x160 + 8 * l) as *mut f32).write_volatile(gain) };
    }
}

const VALID: u32 = 0x100;

pub fn switch(to_stereo: bool) {
    let Some(st) = state() else { return };
    if stereo() == to_stereo {
        return;
    }
    for channel in 0..CHANNELS {
        let (lane, _) = lanes(channel);
        let current = get(lane, REC_AUX + 1) as u32
            | VALID
            | (get(lane, REC_MUTE + 1) as u32 & 1) << 9
            | (get(lane, REC_KEPT + 1) as u32) << 10;
        let (keep, take) = if to_stereo {
            (&st.aux.parked_mono[channel], &st.aux.parked_stereo[channel])
        } else {
            (&st.aux.parked_stereo[channel], &st.aux.parked_mono[channel])
        };
        keep.store(current, Relaxed);
        let parked = take.load(Relaxed);
        let valid = parked & VALID != 0;
        set_position(
            channel,
            if valid {
                (parked & 0x7f) as usize
            } else if to_stereo {
                get(lane, REC_PAN)
            } else {
                0
            },
        );
        if to_stereo {
            mirror_mute(channel);
        } else {
            put(lane, REC_MUTE + 1, if valid { (parked >> 9 & 1) as usize } else { 0 });
            put(lane, REC_KEPT + 1, if valid { (parked >> 10 & 0x7f) as usize } else { 0 });
        }
    }
    let bytes = MODE_BYTES as *mut u8;
    unsafe {
        bytes.write_volatile(if to_stereo { STEREO[0] } else { 0 });
        bytes.add(1).write_volatile(if to_stereo { STEREO[1] } else { 0 });
        mixer_recompute_gains(1);
        settings_save();
    }
    redraw();
}

/// Rings and mute lights of the view in force, if it is an AUX one.
fn redraw() {
    let view = view();
    if view != VIEW_AUX1 && view != VIEW_AUX2 {
        return;
    }
    let bus = usize::from(view - VIEW_AUX1);
    for channel in 0..CHANNELS {
        let (lane, _) = lanes(channel);
        unsafe {
            panel_draw_ring(channel as u32, u32::from(view), get(lane, REC_AUX + bus) as u32);
            panel_mute_light(channel as u32, get(lane, REC_MUTE + bus) as u32);
        }
    }
}

/// Send, AUX 2 value (the position in stereo) and mutes of a channel.
pub fn values(channel: usize) -> [u32; 3] {
    let (lane, _) = lanes(channel.min(CHANNELS - 1));
    [
        get(lane, REC_AUX) as u32,
        get(lane, REC_AUX + 1) as u32,
        (get(lane, REC_MUTE) & 1 | (get(lane, REC_MUTE + 1) & 1) << 1) as u32,
    ]
}

/// From the editor, as the encoder would.
pub fn set(channel: usize, bus: usize, value: u32) {
    if channel < CHANNELS && bus < 2 && value < 128 {
        unsafe { mixer_aux_knob(channel as u32, 4 + bus as u32, 1, 0, value) };
    }
}

fn set_lights(on: bool) {
    unsafe {
        panel_select_light(u32::from(VIEW_AUX1), u32::from(on));
        panel_select_light(u32::from(VIEW_AUX2), u32::from(on));
    }
}

/// Task, every 10 ms: the hold of AUX 1 + AUX 2, its lights, and the gains
/// after a reset.
pub fn step() {
    let Some(st) = state() else { return };
    let aux = &st.aux;
    if aux.redo.swap(0, AcqRel) != 0 && stereo() {
        unsafe { mixer_recompute_gains(1) };
    }
    let time = now();
    // For 2 s both lights: blinking in stereo, steady in mono.
    let until = aux.shown_until.load(Relaxed);
    if until != 0 {
        let left = until.wrapping_sub(time) as i32;
        if left <= 0 {
            aux.shown_until.store(0, Relaxed);
            let view = u32::from(view());
            for light in 0..9 {
                unsafe { panel_select_light(light, u32::from(light == view)) };
            }
        } else if left % 200 < 10 {
            set_lights(!stereo() || left / 200 % 2 == 0);
        }
    }
    // The first seconds the keys' state is not to be trusted.
    if time < 4000 || time.wrapping_sub(aux.polled_at.load(Relaxed)) < 20 {
        return;
    }
    aux.polled_at.store(time, Relaxed);
    let both = unsafe { panel_key(KEY_AUX1) == 1 && panel_key(KEY_AUX2) == 1 };
    if !both {
        // One misread does not end a hold.
        if aux.up.fetch_add(1, Relaxed) >= 2 {
            aux.holding.store(0, Relaxed);
        }
        return;
    }
    aux.up.store(0, Relaxed);
    match aux.holding.load(Relaxed) {
        0 => {
            aux.held_since.store(time, Relaxed);
            aux.holding.store(1, Relaxed);
        }
        1 if time.wrapping_sub(aux.held_since.load(Relaxed)) >= HOLD_MS => {
            aux.holding.store(2, Relaxed);
            if !recording() {
                switch(!stereo());
                aux.shown_until.store((time + SHOW_MS) | 1, Relaxed);
            }
        }
        _ => {}
    }
}

/// Audio, before output gains and limiters: in stereo the two AUX limiters
/// start from the louder side, so a peak does not move the image.
#[function_entry_hook(dsp_output_stage)]
pub unsafe fn extended_output_stage() {
    if let Some(st) = state() {
        unsafe { st.lfo.audio() };
    }
    if stereo() {
        const LIMITERS: [usize; 2] = [B + 0x6260, B + 0x6290];
        let mut top = 0.0f32;
        for (bus, limiter) in LIMITERS.into_iter().enumerate() {
            let plane = (B + 0x35b8 + 0x100 * bus) as *const f32;
            let gain = unsafe { ((B + 0x6218 + 4 * bus) as *const f32).read_volatile() };
            for frame in 0..64 {
                top = top.max((unsafe { plane.add(frame).read() } * gain).abs());
            }
            top = top.max(unsafe { ((limiter + 0xc) as *const f32).read_volatile() });
        }
        // Full scale is 2^31. Never spread a bad value.
        if top < 1e13 {
            for limiter in LIMITERS {
                unsafe { ((limiter + 0xc) as *mut f32).write_volatile(top) };
            }
        }
    }
    hook_continue()
}
