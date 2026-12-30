//! The voices' gates: HOLD, the keys of the page, the MUTE buttons.
//!
//! HOLD on: the four voices sound, a key moves the tuning of the one touched
//! longest ago, MUTE silences a voice and brings it back. HOLD off: a key or a
//! MUTE button sounds a voice as long as it is down.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::{NOTE_HIGH, NOTE_LOW, Octo, SOUNDS, VOICES};

const DOWN: u32 = 1 << 16;

pub struct Keys {
    /// 1 = HOLD is off.
    free: AtomicU32,
    /// With HOLD, a bit for each silent voice.
    silent: AtomicU32,
    /// Without, the voices held from MUTE and, from bit 4, from the page.
    held: AtomicU32,
    /// A voice's key: note and DOWN; and when it was touched.
    key: [AtomicU32; VOICES],
    touched: [AtomicU32; VOICES],
    turn: AtomicU32,
}

impl Octo {
    pub fn hold(&self) -> bool {
        self.keys.free.load(Relaxed) == 0
    }

    pub fn set_hold(&self, on: bool) {
        self.keys.free.store(u32::from(!on), Release);
        self.let_go(true);
    }

    pub fn all_sound(&self) {
        self.keys.silent.store(0, Relaxed);
    }

    /// Everything the page holds down, and with `all` the mixer's too.
    pub fn let_go(&self, all: bool) {
        self.keys.held.fetch_and(if all { 0 } else { 0x0f }, Relaxed);
        for key in &self.keys.key {
            key.fetch_and(!DOWN, Relaxed);
        }
    }

    /// Voice `n` is open.
    pub fn gate(&self, n: usize) -> bool {
        let k = &self.keys;
        if self.hold() {
            return k.silent.load(Relaxed) >> n & 1 == 0;
        }
        k.held.load(Relaxed) >> n & 0x11 != 0 || k.key.get(n).is_some_and(|key| key.load(Relaxed) & DOWN != 0)
    }

    /// A bit for each voice that is open and has a level.
    pub fn sounding(&self) -> u32 {
        (0..VOICES).filter(|n| self.gate(*n) && self.value(*n) != 0).fold(0, |bits, n| bits | 1 << n)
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

    pub fn key(&self, note: u32, down: bool) {
        let k = &self.keys;
        if !down {
            for key in &k.key {
                let _ = key.compare_exchange(note | DOWN, note, Relaxed, Relaxed);
            }
            return;
        }
        // Voices turned down to zero take no keys. The same note again, then the
        // closed ones, the oldest first.
        let turn = k.turn.fetch_add(1, Relaxed) + 1;
        let class = |n: usize| {
            let key = k.key[n].load(Relaxed);
            let class = if key == note | DOWN { 0 } else if key & DOWN == 0 { 1 } else { 2 };
            class << 28 | k.touched[n].load(Relaxed) & 0x0fff_ffff
        };
        let Some(n) = (0..VOICES).filter(|n| self.value(*n) != 0).min_by_key(|n| class(*n)) else { return };
        let mut tenths = note * 10;
        while tenths < NOTE_LOW {
            tenths += 120;
        }
        while tenths > NOTE_HIGH {
            tenths -= 120;
        }
        self.set(SOUNDS + n, tenths);
        k.key[n].store(note | DOWN, Relaxed);
        k.touched[n].store(turn, Relaxed);
        k.silent.fetch_and(!(1 << n), Relaxed);
        self.stale();
    }
}
