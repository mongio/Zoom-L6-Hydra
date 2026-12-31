//! The voices' gates: HOLD, the keys of the page and of MIDI, the MUTE buttons.
//!
//! HOLD on: the four voices sound, a key moves the tuning of the one touched
//! longest ago, MUTE silences a voice and brings it back. HOLD off: a key or a
//! MUTE button sounds a voice as long as it is down (or the pedal, CC 64).
//!
//! MIDI as on the L6max: from MIDI IN and from the port Mixer Control.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::state;
use super::{ATTACK, DRIFT, DRIVE, FILTER, GLIDE, LFO, MOD_12, MOD_34, NOTE_HIGH, NOTE_LOW, ON, Octo, PEAK, RELEASE, REPEATS, SHAPE, SOUNDS, SOURCE, SWEEP, TIME, VOICES, WIDTH, last};
use crate::rust::prelude::*;

// A key: note, velocity << 8, and:
const DOWN: u32 = 1 << 16;
const OPEN: u32 = 1 << 17;
/// It came from the page.
const PAGE: u32 = 1 << 18;

/// Channel setting + 1, 0 = the first one, 8; 0 none, 1-16, 17 all.
const FIRST_CHANNEL: u32 = 8;
pub const ALL: u32 = 17;
const CENTRE: u32 = 0x2000;
const CC_LEVELS: u32 = 20;
const CC_NOTES: u32 = 24;
const CC_PEDAL: u32 = 64;
/// CC 102-117.
const CC_SOUND: u32 = 102;
const CONTROLS: [usize; 16] = [
    MOD_12, MOD_34, SOURCE, SHAPE, FILTER, PEAK, SWEEP, LFO, ATTACK, RELEASE, GLIDE, DRIFT, TIME, REPEATS, DRIVE, WIDTH,
];

pub struct Keys {
    /// 1 = HOLD is off.
    free: AtomicU32,
    /// With HOLD, a bit for each silent voice.
    silent: AtomicU32,
    /// Without, the voices held from MUTE and, from bit 4, from the page.
    held: AtomicU32,
    /// The voices ORBITE has open.
    driven: AtomicU32,
    key: [AtomicU32; VOICES],
    touched: [AtomicU32; VOICES],
    turn: AtomicU32,
    channel: AtomicU32,
    pedal: AtomicU32,
    /// Pitch bend + 1, 0 = none.
    bend: AtomicU32,
    /// MIDI IN, byte by byte: the status, the first data byte + 1.
    status: AtomicU32,
    data: AtomicU32,
}

impl Octo {
    pub fn hold(&self) -> bool {
        self.keys.free.load(Relaxed) == 0
    }

    pub fn set_hold(&self, on: bool) {
        self.keys.free.store(u32::from(!on), Release);
        self.let_go(true);
    }

    pub fn channel(&self) -> u32 {
        match self.keys.channel.load(Relaxed) {
            0 => FIRST_CHANNEL,
            to => to - 1,
        }
    }

    pub fn set_channel(&self, channel: u32) {
        self.keys.channel.store(channel.min(ALL) + 1, Relaxed);
        self.let_go(true);
    }

    pub fn all_sound(&self) {
        self.keys.silent.store(0, Relaxed);
    }

    /// Everything the page holds down, or with `all` everything.
    pub fn let_go(&self, all: bool) {
        let k = &self.keys;
        k.held.fetch_and(if all { 0 } else { 0x0f }, Relaxed);
        for key in &k.key {
            if all || key.load(Relaxed) & PAGE != 0 {
                key.fetch_and(!(DOWN | OPEN | PAGE), Relaxed);
            }
        }
        if all {
            k.pedal.store(0, Relaxed);
            k.bend.store(0, Relaxed);
        }
    }

    /// Semitones, two each way.
    pub fn bend(&self) -> f32 {
        match self.keys.bend.load(Relaxed) {
            0 => 0.0,
            to => ((to - 1) as f32 - CENTRE as f32) * (2.0 / CENTRE as f32),
        }
    }

    /// How open voice `n` is.
    pub fn gate(&self, n: usize) -> f32 {
        let k = &self.keys;
        if self.hold() {
            return if k.silent.load(Relaxed) >> n & 1 == 0 { 1.0 } else { 0.0 };
        }
        if (k.held.load(Relaxed) | k.driven.load(Relaxed)) >> n & 0x11 != 0 {
            return 1.0;
        }
        let key = k.key.get(n).map_or(0, |key| key.load(Relaxed));
        if key & OPEN == 0 { 0.0 } else { 0.35 + 0.65 / 127.0 * (key >> 8 & 0x7f) as f32 }
    }

    /// ORBITE opens a voice on a note, in tenths of a semitone, and closes it. The
    /// sound stays as saved: only the note in force moves.
    pub fn drive_to(&self, n: usize, tenths: u32) {
        if let Some(note) = self.notes.get(n) {
            note.store(tenths.clamp(NOTE_LOW, NOTE_HIGH), Relaxed);
            self.drive(n, true);
        }
    }
    pub fn drive(&self, n: usize, open: bool) {
        if open {
            self.keys.driven.fetch_or(1 << n, Relaxed);
        } else {
            self.keys.driven.fetch_and(!(1 << n), Relaxed);
        }
    }

    /// Voice `n` is playing a key.
    pub fn key_held(&self, n: usize) -> bool {
        !self.hold() && self.keys.key.get(n).is_some_and(|k| k.load(Relaxed) & OPEN != 0)
    }

    /// A bit for each voice that is open and has a level.
    pub fn sounding(&self) -> u32 {
        (0..VOICES).filter(|n| self.gate(*n) != 0.0 && self.value(*n) != 0).fold(0, |bits, n| bits | 1 << n)
    }

    /// The button of voice `n`, on the mixer or on the page.
    pub fn voice(&self, n: usize, down: bool, page: bool) {
        if n >= VOICES {
            return;
        }
        if self.hold() {
            if down {
                self.keys.silent.fetch_xor(1 << n, Relaxed);
            }
            return;
        }
        let bit = 1 << (n + if page { 4 } else { 0 });
        if down {
            self.keys.held.fetch_or(bit, Relaxed);
        } else {
            self.keys.held.fetch_and(!bit, Relaxed);
        }
    }

    /// A key; velocity 0 lets it go.
    pub fn key(&self, note: u32, velocity: u32, page: bool) {
        let k = &self.keys;
        if velocity == 0 {
            let pedal = k.pedal.load(Relaxed) != 0;
            for key in &k.key {
                let was = key.load(Relaxed);
                if was & DOWN != 0 && was & 0x7f == note {
                    key.store(if pedal { was & !(DOWN | PAGE) } else { was & !(DOWN | OPEN | PAGE) }, Relaxed);
                }
            }
            return;
        }
        // Voices turned down to zero take no keys. The same note again, then the
        // closed ones, then those let go, the oldest first.
        let turn = k.turn.fetch_add(1, Relaxed) + 1;
        let class = |n: usize| {
            let key = k.key[n].load(Relaxed);
            let class = if key & (DOWN | OPEN) != 0 && key & 0x7f == note {
                0
            } else if key & OPEN == 0 {
                1
            } else if key & DOWN == 0 {
                2
            } else {
                3
            };
            class << 28 | k.touched[n].load(Relaxed) & 0x0fff_ffff
        };
        let Some(n) = (0..VOICES).filter(|n| self.value(*n) != 0).min_by_key(|n| class(*n)) else { return };
        // Out of the range: the nearest octave inside.
        let mut tenths = note * 10;
        while tenths < NOTE_LOW {
            tenths += 120;
        }
        while tenths > NOTE_HIGH {
            tenths -= 120;
        }
        self.set(SOUNDS + n, tenths);
        k.key[n].store(note | velocity << 8 | DOWN | OPEN | if page { PAGE } else { 0 }, Relaxed);
        k.touched[n].store(turn, Relaxed);
        k.silent.fetch_and(!(1 << n), Relaxed);
        self.stale();
    }

    fn pedal(&self, on: bool) {
        self.keys.pedal.store(u32::from(on), Relaxed);
        if !on {
            for key in &self.keys.key {
                if key.load(Relaxed) & DOWN == 0 {
                    key.fetch_and(!OPEN, Relaxed);
                }
            }
        }
    }

    fn control(&self, a: u32, b: u32) -> bool {
        if (CC_LEVELS..CC_LEVELS + VOICES as u32).contains(&a) {
            self.set((a - CC_LEVELS) as usize, (b * 100 + 63) / 127);
        } else if (CC_NOTES..CC_NOTES + VOICES as u32).contains(&a) {
            self.set(SOUNDS + (a - CC_NOTES) as usize, NOTE_LOW + (b * (NOTE_HIGH - NOTE_LOW) + 63) / 127);
        } else if let Some(index) = a.checked_sub(CC_SOUND).and_then(|at| CONTROLS.get(at as usize)) {
            self.set(*index, (b * last(*index) + 63) / 127);
        } else {
            return false;
        }
        self.stale();
        true
    }

    /// One whole channel message. True if it was for OCTO alone.
    fn message(&self, status: u32, a: u32, b: u32) -> bool {
        let wanted = self.channel();
        if self.on.load(Acquire) != ON || wanted == 0 || !(0x80..0xf0).contains(&status) {
            return false;
        }
        let exact = wanted == (status & 0x0f) + 1;
        if !exact && wanted != ALL {
            return false;
        }
        match status & 0xf0 {
            0x90 if b != 0 => self.key(a, b, false),
            0x80 | 0x90 => self.key(a, 0, false),
            0xe0 => self.keys.bend.store((a | b << 7) + 1, Relaxed),
            0xb0 if a == CC_PEDAL => self.pedal(b >= 64),
            0xb0 if a == 120 || a == 123 => {
                self.let_go(true);
                return false;
            }
            0xb0 if exact && a == 0 => self.bank_select(b),
            0xc0 if exact => self.program_change(a),
            // The other controls only on a channel of its own: with "all" they
            // may well be the mixer's.
            0xb0 if exact => return self.control(a, b),
            _ => return false,
        }
        true
    }

    /// A byte of MIDI IN.
    fn byte(&self, byte: u32) {
        let k = &self.keys;
        if byte >= 0xf8 {
            return;
        }
        if byte >= 0x80 {
            k.status.store(if byte < 0xf0 { byte } else { 0 }, Relaxed);
            k.data.store(0, Relaxed);
            return;
        }
        let status = k.status.load(Relaxed);
        if status == 0 {
            return;
        }
        if status & 0xe0 == 0xc0 {
            self.message(status, byte, 0);
            return;
        }
        match k.data.swap(0, Relaxed) {
            0 => k.data.store(byte + 1, Relaxed),
            first => {
                self.message(status, first - 1, byte);
            }
        }
    }
}

/// The mixer's own MIDI control (the port Mixer Control): what is OCTO's goes no
/// further, so its keys do not start the pads.
#[function_entry_hook(midi_in)]
pub unsafe fn octo_midi_in(message: *const u8) {
    if let Some(st) = state() {
        let byte = |n: usize| u32::from(unsafe { message.add(4 + n).read() });
        if st.octo.message(byte(0), byte(1) & 0x7f, byte(2) & 0x7f) {
            return hook_done();
        }
    }
    hook_continue(message)
}

/// MIDI IN on its way to the computer, there or not: cable 0.
#[function_entry_hook(usb_midi_endpoint_send)]
pub unsafe fn octo_din(cable: u32, data: *const u8, length: u32) {
    if let (0, Some(st)) = (cable, state()) {
        if st.octo.on.load(Acquire) == ON {
            for n in 0..length.min(256) as usize {
                st.octo.byte(u32::from(unsafe { data.add(n).read() }));
            }
        }
    }
    hook_continue(cable, data, length)
}
