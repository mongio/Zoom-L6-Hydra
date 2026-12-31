//! Sound pads that follow the scenes (from pad-per-scena of the L6max Extended).
//!
//! - Holding SCENE saves the pads with the scene you are in; recalling a
//!   scene puts its pads back: file, level, mode, fades, EFX send.
//! - Pausa: press starts; the next press pauses at once; the release of the
//!   one after resumes from there. Held 1.3 s it stops and rewinds.
//! - One at a time: starting a pad sends the one that plays away.
//!
//! The pad renderer multiplies every sample by a per-pad envelope with a
//! per-sample step (the stock 4 ms stop ramp); this drives that envelope and,
//! before each audio block, finishes fades and holds paused pads in place.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::{CONFIG, card, efx, now, recording, state, table};
use crate::rust::prelude::*;

pub const PADS: usize = 4;
pub const SCENES: usize = 3;
const BLOCK: f32 = 64.0;
const LONG_PRESS_MS: u32 = 1300;
pub const MAX_FADE_MS: u32 = 5000;
/// Fade times that fit the settings: one of these for each fade.
const FADES: [u32; 15] = [0, 20, 50, 100, 200, 300, 500, 750, 1000, 1500, 2000, 2500, 3000, 4000, 5000];

const PRESS_PAUSED: u32 = 2;
const PRESS_RESUMES: u32 = 3;

pub const CHANGE_STOP: u32 = 0;
pub const CHANGE_FADE: u32 = 1;
pub const CHANGE_RESTART: u32 = 2;

const NORMAL: u32 = 0;
const FADING_IN: u32 = 1;
const LANDING: u32 = 2;
const FADING_TO_STOP: u32 = 3;
const FADING_TO_PAUSE: u32 = 4;
const PAUSED: u32 = 5;

/// What starts as zero is right for a mixer that has never been set.
pub struct Pads {
    phase: [AtomicU32; PADS],
    saved_index: [AtomicU32; PADS],
    saved_frame: [AtomicU32; PADS],
    press_tick: [AtomicU32; PADS],
    press_kind: [AtomicU32; PADS],
    fade_in: [AtomicU32; PADS],
    fade_out: [AtomicU32; PADS],
    send: [AtomicU32; PADS],
    pause: AtomicU32,
    alone: AtomicU32,
    /// 1 = the pads do not follow the scenes.
    off: AtomicU32,
    change: AtomicU32,
    send_ready: AtomicU32,
    in_event: AtomicU32,
    in_play: AtomicU32,
    /// Scene + 1 the pads belong to; 0 none yet.
    scene: AtomicU32,
    /// Scene + 1 to put on the pads.
    pending: AtomicU32,
    /// Scene + 1 whose pads are to be remembered.
    remember: AtomicU32,
    /// Scene + 1 saved from elsewhere: its own pads win, if it has any.
    remember_new: AtomicU32,
    /// Pads whose file was missing at the last recall.
    pub missing: AtomicU32,
}

/// The patch without memory plays as the stock firmware.
macro_rules! pads {
    ($otherwise:expr) => {
        match state() {
            Some(st) => &st.pads,
            None => return $otherwise,
        }
    };
}

// ---------------------------------------------------------------- players

fn player(pad: usize) -> *mut u8 {
    (0x2001_5e4c + pad * 0x3c) as *mut u8
}
fn word(pad: usize, offset: usize) -> u32 {
    unsafe { player(pad).add(offset).cast::<u32>().read_volatile() }
}
fn set_word(pad: usize, offset: usize, value: u32) {
    unsafe { player(pad).add(offset).cast::<u32>().write_volatile(value) }
}
/// Nonzero while it plays.
pub fn running(pad: usize) -> bool {
    word(pad, 0) != 0
}
fn env(pad: usize) -> f32 {
    f32::from_bits(word(pad, 0x24))
}
fn step_of(pad: usize) -> f32 {
    f32::from_bits(word(pad, 0x28))
}
fn set_env(pad: usize, value: f32) {
    set_word(pad, 0x24, value.to_bits())
}
fn set_step(pad: usize, value: f32) {
    set_word(pad, 0x28, value.to_bits())
}
fn frames(ms: u32) -> f32 {
    (ms * 48).max(1) as f32
}

impl Pads {
    fn phase(&self, pad: usize) -> u32 {
        self.phase.get(pad).map_or(NORMAL, |p| p.load(Acquire))
    }
    fn set_phase(&self, pad: usize, value: u32) {
        if let Some(p) = self.phase.get(pad) {
            p.store(value, Release);
        }
    }
    pub fn fade_in_ms(&self, pad: usize) -> u32 {
        self.fade_in.get(pad).map_or(0, |v| v.load(Relaxed))
    }
    pub fn fade_out_ms(&self, pad: usize) -> u32 {
        self.fade_out.get(pad).map_or(0, |v| v.load(Relaxed))
    }
    pub fn send_percent(&self, pad: usize) -> u32 {
        self.send.get(pad).map_or(0, |v| v.load(Relaxed))
    }
    pub fn paused_mode(&self, pad: usize) -> bool {
        self.pause.load(Relaxed) & 1 << pad != 0
    }
    pub fn alone(&self) -> bool {
        self.alone.load(Relaxed) != 0
    }
    pub fn enabled(&self) -> bool {
        self.off.load(Relaxed) == 0
    }
    pub fn change(&self) -> u32 {
        self.change.load(Relaxed)
    }
    /// The scene the pads belong to, if any.
    pub fn scene(&self) -> Option<usize> {
        (self.scene.load(Acquire) as usize).checked_sub(1).filter(|s| *s < SCENES)
    }
    pub fn playing(&self, pad: usize) -> bool {
        running(pad) && self.phase(pad) != PAUSED
    }
    pub fn paused(&self, pad: usize) -> bool {
        running(pad) && matches!(self.phase(pad), PAUSED | FADING_TO_PAUSE)
    }

    fn start_fade_out(&self, pad: usize, then: u32) {
        let ms = self.fade_out_ms(pad);
        // No fade out set: a short ramp (~1.3 ms) instead of a click.
        let length = if ms == 0 { BLOCK } else { frames(ms) };
        set_step(pad, -env(pad).max(0.001) / length);
        self.set_phase(pad, then);
    }

    fn start_fade_in(&self, pad: usize) {
        let ms = self.fade_in_ms(pad);
        if ms == 0 {
            set_env(pad, 1.0);
            set_step(pad, 0.0);
            self.set_phase(pad, NORMAL);
        } else {
            set_env(pad, 0.0);
            set_step(pad, 1.0 / frames(ms));
            self.set_phase(pad, FADING_IN);
        }
    }

    /// Resume: from the envelope as it is, without moving the position.
    fn resume(&self, pad: usize) {
        let ms = self.fade_in_ms(pad);
        let left = 1.0 - env(pad).max(0.0);
        if ms == 0 {
            set_step(pad, (left / BLOCK).max(0.0));
            self.set_phase(pad, LANDING);
        } else {
            set_step(pad, (left / frames(ms)).max(0.0));
            self.set_phase(pad, FADING_IN);
        }
    }

    fn send_others_away(&self, pad: usize) {
        if !self.alone() {
            return;
        }
        for other in 0..PADS {
            if other == pad || !running(other) {
                continue;
            }
            let current = self.phase(other);
            if self.paused_mode(other) {
                if !matches!(current, PAUSED | FADING_TO_PAUSE | FADING_TO_STOP) {
                    self.start_fade_out(other, FADING_TO_PAUSE);
                }
            } else if current != FADING_TO_STOP {
                self.start_fade_out(other, FADING_TO_STOP);
            }
        }
    }

    /// Audio: a Pausa press held long enough stops and rewinds the pad while
    /// the button is still down; its release then does nothing.
    fn long_press(&self, pad: usize) {
        let (Some(kind), Some(tick)) = (self.press_kind.get(pad), self.press_tick.get(pad)) else { return };
        let pending = kind.load(Acquire);
        if pending == 0
            || now().wrapping_sub(tick.load(Relaxed)) < LONG_PRESS_MS
            || kind.compare_exchange(pending, 0, AcqRel, Acquire).is_err()
            || !running(pad)
        {
            return;
        }
        match self.phase(pad) {
            PAUSED => {
                set_step(pad, 0.0);
                set_word(pad, 0, 0);
                self.set_phase(pad, NORMAL);
            }
            FADING_TO_PAUSE => self.set_phase(pad, FADING_TO_STOP),
            FADING_TO_STOP => {}
            _ => self.start_fade_out(pad, FADING_TO_STOP),
        }
    }

    /// Audio, before each block of 64 frames is rendered.
    fn block(&self) {
        for pad in 0..PADS {
            self.long_press(pad);
            let current = self.phase(pad);
            if current == NORMAL {
                continue;
            }
            if !running(pad) {
                // Stopped meanwhile (end of the file, stock stop).
                set_step(pad, 0.0);
                self.set_phase(pad, NORMAL);
                continue;
            }
            let level = env(pad);
            match current {
                FADING_IN => {
                    // The renderer only clamps at 0: land exactly on 1.
                    if level + step_of(pad) * BLOCK >= 1.0 {
                        set_step(pad, ((1.0 - level) / BLOCK).max(0.0));
                        self.set_phase(pad, LANDING);
                    }
                }
                LANDING => {
                    set_env(pad, 1.0);
                    set_step(pad, 0.0);
                    self.set_phase(pad, NORMAL);
                }
                FADING_TO_STOP => {
                    if level <= 0.0 {
                        set_step(pad, 0.0);
                        set_word(pad, 0, 0);
                        self.set_phase(pad, NORMAL);
                    }
                }
                FADING_TO_PAUSE => {
                    if level <= 0.0 {
                        set_step(pad, 0.0);
                        if let (Some(i), Some(f)) = (self.saved_index.get(pad), self.saved_frame.get(pad)) {
                            i.store(word(pad, 0x10), Relaxed);
                            f.store(word(pad, 0x18), Relaxed);
                        }
                        self.set_phase(pad, PAUSED);
                    }
                }
                PAUSED => {
                    // Hold the read position; the block will be silent.
                    if let (Some(i), Some(f)) = (self.saved_index.get(pad), self.saved_frame.get(pad)) {
                        set_word(pad, 0x10, i.load(Relaxed));
                        set_word(pad, 0x18, f.load(Relaxed));
                    }
                }
                _ => self.set_phase(pad, NORMAL),
            }
        }
        self.send_ready.store(1, Release);
    }

    /// Audio: each pad, at its send, into the mixer's EFX bus.
    fn into_effect(&self) {
        const PLANES: usize = 0x2001_0a48 + 0x2bb8;
        const BUS: usize = 0x2001_0a48 + 0x29b8;
        for pad in 0..PADS {
            let percent = self.send_percent(pad).min(100);
            if percent == 0 || !running(pad) {
                continue;
            }
            // Mono bus: half of left plus right, so 100 % keeps the level.
            let gain = percent as f32 * 0.005;
            let plane = (PLANES + pad * 0x200) as *const f32;
            for frame in 0..64 {
                unsafe {
                    let at = (BUS as *mut f32).add(frame);
                    at.write(at.read() + gain * (plane.add(frame).read() + plane.add(64 + frame).read()));
                }
            }
        }
    }
}

#[function_entry_hook(audio_block)]
pub unsafe fn extended_block(input: *const u32, more: *const u32) {
    if let Some(st) = state() {
        st.pads.block();
    }
    hook_continue(input, more)
}

#[function_entry_hook(effect_stream_step)]
pub unsafe fn extended_effect() {
    if let Some(st) = state() {
        if st.pads.send_ready.swap(0, AcqRel) != 0 {
            st.pads.into_effect();
        }
        unsafe { st.orbite.into_effect() };
    }
    hook_continue()
}

// ---------------------------------------------------------------- settings

/// Eleven spare bytes of the settings the mixer keeps in its flash (after the
/// four of thade's firmware): mark, flags, fades and sends of the pads, mark.
const SETTINGS: usize = CONFIG + 0x311;
const MARKS: [u8; 2] = [0xe6, 0x1c];

fn setting(n: usize) -> *mut u8 {
    (SETTINGS + n) as *mut u8
}

fn fade_step(ms: u32) -> u8 {
    FADES.iter().take_while(|f| **f < ms).count().min(FADES.len() - 1) as u8
}
fn fade_time(step: u8) -> u32 {
    FADES.get(usize::from(step & 15)).copied().unwrap_or(0)
}

pub fn load_settings() {
    let p = pads!(());
    let get = |n: usize| unsafe { setting(n).read_volatile() };
    if get(0) != MARKS[0] || get(10) != MARKS[1] {
        return;
    }
    let flags = u32::from(get(1));
    p.off.store(flags & 1, Relaxed);
    p.change.store((flags >> 1 & 3).min(CHANGE_RESTART), Relaxed);
    p.alone.store(flags >> 3 & 1, Relaxed);
    p.pause.store(flags >> 4, Relaxed);
    for pad in 0..PADS {
        let fades = get(2 + pad);
        p.fade_in[pad].store(fade_time(fades >> 4), Relaxed);
        p.fade_out[pad].store(fade_time(fades), Relaxed);
        p.send[pad].store(u32::from(get(6 + pad)).min(100), Relaxed);
    }
}

/// The settings block goes to the flash by itself when it changes.
pub fn keep_settings() {
    let p = pads!(());
    let put = |n: usize, value: u8| unsafe { setting(n).write_volatile(value) };
    let flags = p.off.load(Relaxed) & 1
        | p.change.load(Relaxed) << 1
        | (p.alone.load(Relaxed) & 1) << 3
        | (p.pause.load(Relaxed) & 15) << 4;
    put(1, flags as u8);
    for pad in 0..PADS {
        put(2 + pad, fade_step(p.fade_in_ms(pad)) << 4 | fade_step(p.fade_out_ms(pad)));
        put(6 + pad, p.send_percent(pad).min(100) as u8);
    }
    put(0, MARKS[0]);
    put(10, MARKS[1]);
}

impl Pads {
    pub fn set_params(&self, pad: usize, fade_in: Option<u32>, fade_out: Option<u32>, send: Option<u32>) {
        if pad >= PADS {
            return;
        }
        if let Some(v) = fade_in {
            self.fade_in[pad].store(v.min(MAX_FADE_MS), Relaxed);
        }
        if let Some(v) = fade_out {
            self.fade_out[pad].store(v.min(MAX_FADE_MS), Relaxed);
        }
        if let Some(v) = send {
            self.send[pad].store(v.min(100), Relaxed);
        }
    }
    pub fn set_alone(&self, on: bool) {
        self.alone.store(u32::from(on), Relaxed);
    }
    pub fn set_enabled(&self, on: bool) {
        self.off.store(u32::from(!on), Relaxed);
    }
    pub fn set_change(&self, value: u32) {
        self.change.store(value.min(CHANGE_RESTART), Relaxed);
    }
    /// Pausa needs the stock one-shot mode underneath.
    pub unsafe fn set_mode(&self, pad: usize, mode: u8) {
        let bit = 1 << pad;
        if mode == table::MODE_PAUSE {
            self.pause.fetch_or(bit, Relaxed);
            unsafe { apply_mode(pad as u32, 0) };
        } else {
            self.pause.fetch_and(!bit, Relaxed);
            unsafe { apply_mode(pad as u32, mode) };
        }
    }
    pub fn mode(&self, pad: usize) -> u8 {
        if self.paused_mode(pad) { table::MODE_PAUSE } else { unsafe { sound_pad_mode(pad as u32) } }
    }
}

/// Stock mode of a pad, as the editor's command sets it.
unsafe fn apply_mode(pad: u32, mode: u8) {
    unsafe {
        if sound_pad_mode(pad) == mode {
            return;
        }
        sound_pad_stop(pad);
        sound_pad_store_mode(pad, u32::from(mode));
        sound_pad_apply_loop(pad, u32::from(mode != 0));
        sound_pad_apply_mode(pad, u32::from(mode));
    }
}

pub unsafe fn apply_level(pad: u32, level: u8) {
    unsafe {
        if sound_pad_level(pad) != level {
            sound_pad_store_level(pad, u32::from(level));
            sound_pad_apply_level(pad, u32::from(level), 1);
        }
    }
}

// ---------------------------------------------------------------- buttons

/// Every pad start: the stock code stops a playing pad first, quickly; then
/// the fade in begins.
#[function_entry_hook(sound_pad_play)]
pub unsafe fn extended_play(pad: u32) {
    let Some(st) = state() else { return hook_continue(pad) };
    let (p, index) = (&st.pads, pad as usize);
    p.in_play.fetch_add(1, AcqRel);
    p.set_phase(index, NORMAL);
    let action = hook_continue(pad);
    p.in_play.fetch_sub(1, AcqRel);
    if index < PADS && running(index) {
        p.start_fade_in(index);
        p.send_others_away(index);
    }
    action
}

/// Stops asked by a pad button fade out instead of cutting. Other stops (pad
/// start, assignment, a scene after its own fade) stay stock.
#[function_entry_hook(sound_pad_halt)]
pub unsafe fn extended_halt(pad: u32) {
    let Some(st) = state() else { return hook_continue(pad) };
    let (p, index) = (&st.pads, pad as usize);
    if index < PADS {
        let current = p.phase(index);
        if p.in_event.load(Acquire) != 0
            && p.in_play.load(Acquire) == 0
            && p.fade_out_ms(index) != 0
            && running(index)
            && current != PAUSED
        {
            if current != FADING_TO_STOP {
                p.start_fade_out(index, FADING_TO_STOP);
            }
            return hook_done();
        }
        p.set_phase(index, NORMAL);
    }
    hook_continue(pad)
}

#[function_entry_hook(sound_pad_event)]
pub unsafe fn extended_event(pad: u32, arg: u32, event: u32) {
    let Some(st) = state() else { return hook_continue(pad, arg, event) };
    let (p, index) = (&st.pads, pad as usize);
    // REC held and a pad: the stock code samples onto it.
    let sampling = recording() || unsafe { panel_key(31) } == 1;
    if let (true, Some(tick), Some(kind)) =
        (index < PADS && p.paused_mode(index) && running(index) && !sampling, p.press_tick.get(index), p.press_kind.get(index))
    {
        match event {
            1 => {
                tick.store(now(), Relaxed);
                if matches!(p.phase(index), PAUSED | FADING_TO_PAUSE) {
                    kind.store(PRESS_RESUMES, Release);
                } else {
                    p.start_fade_out(index, FADING_TO_PAUSE);
                    kind.store(PRESS_PAUSED, Release);
                }
            }
            0 => {
                if kind.swap(0, AcqRel) == PRESS_RESUMES && running(index) {
                    p.resume(index);
                    p.send_others_away(index);
                }
            }
            _ => {}
        }
        return hook_done();
    }
    p.in_event.fetch_add(1, AcqRel);
    let action = hook_continue(pad, arg, event);
    p.in_event.fetch_sub(1, AcqRel);
    action
}

// ---------------------------------------------------------------- scenes

#[function_entry_hook(scene_recall)]
pub unsafe fn extended_recall(index: u32) -> i32 {
    efx::before_recall(index as usize);
    let action = hook_continue(index);
    unsafe { efx::after_recall() };
    let result = match &action {
        crate::rust::EntryHookAction::Continue(v) | crate::rust::EntryHookAction::Done(v) => *v,
    };
    if let (true, Some(st)) = (result >= 0 && (index as usize) < SCENES, state()) {
        st.pads.scene.store(index + 1, Release);
        if st.pads.enabled() {
            st.pads.pending.store(index + 1, Release);
        }
    }
    action
}

#[function_entry_hook(scene_save)]
pub unsafe fn extended_save(index: u32) {
    let action = hook_continue(index);
    if let (true, Some(st)) = ((index as usize) < SCENES, state()) {
        efx::scene_saved(index);
        let p = &st.pads;
        let before = p.scene.swap(index + 1, AcqRel);
        if p.enabled() {
            if before == index + 1 {
                p.remember.store(index + 1, Release);
            } else {
                // Saved over another scene, or the first since the start: the
                // mixer is copied, the pads the scene already has (the editor may
                // have set them) stay its own and come on with it.
                p.remember_new.store(index + 1, Release);
            }
        }
    }
    action
}

/// Task, every 10 ms.
pub unsafe fn step() {
    let p = pads!(());
    let remember = p.remember.swap(0, AcqRel);
    if remember != 0 {
        unsafe { table::remember(remember as usize - 1) };
    }
    let new = p.remember_new.swap(0, AcqRel);
    if new != 0 {
        let scene = new as usize - 1;
        if table::has_pads(scene) {
            unsafe { table::switch(scene, 0b1111) };
        } else {
            unsafe { table::remember(scene) };
        }
    }
    let pending = p.pending.swap(0, AcqRel);
    if pending != 0 {
        unsafe { table::switch(pending as usize - 1, 0b1111) };
    }
}

impl Pads {
    /// The editor's stop: like a button's, with the pad's fade out.
    pub unsafe fn stop(&self, pad: u32) {
        self.in_event.fetch_add(1, AcqRel);
        unsafe { sound_pad_stop(pad) };
        self.in_event.fetch_sub(1, AcqRel);
    }

    /// Fade the listed pads out and wait (at most the fade plus a margin).
    pub unsafe fn fade_out_and_wait(&self, mask: u32) {
        let listed = |pad: &usize| mask & 1 << *pad != 0;
        for pad in (0..PADS).filter(listed) {
            self.start_fade_out(pad, FADING_TO_STOP);
        }
        let limit = (0..PADS).filter(listed).map(|pad| self.fade_out_ms(pad)).max().unwrap_or(0) + 300;
        let mut waited = 0;
        while waited < limit && (0..PADS).filter(listed).any(running) {
            unsafe { task_delay(5) };
            waited += 5;
        }
    }
}

fn pending_assignment(pad: usize) -> bool {
    unsafe { ((sound_pad_assignments.address() + pad) as *const u8).read_volatile() != 0 }
}

pub unsafe fn wait_assignments(mask: u32) {
    let mut waited = 0;
    while waited < 3000 && (0..PADS).any(|pad| mask & 1 << pad != 0 && pending_assignment(pad)) {
        unsafe { task_delay(10) };
        waited += 10;
    }
}

/// Level and mode on the card, as the stock commands do.
pub fn save_stock_settings() {
    if card() && !recording() {
        unsafe { sound_pad_save_settings() };
    }
}
