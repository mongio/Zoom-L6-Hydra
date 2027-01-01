//! The waves of the LFOs, from the L6max Extended: nothing of a mixer is here.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::exp2;

pub const SHAPES: u32 = 6;
pub const RANDOM: u32 = 5;
/// Lengths in MIDI clocks, 24 a quarter; 0 = its own speed.
pub const SYNCS: [u32; 14] = [0, 4, 6, 8, 12, 18, 16, 24, 36, 48, 96, 192, 384, 768];

/// 0.02 to 10 Hz over 0-127.
pub fn hertz(speed: u32) -> f32 {
    0.02 * exp2(speed.min(127) as f32 * (8.965_784 / 127.0))
}

fn size(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// -1 to 1 at `phase` 0-1. Sine and triangle start at 0 and go up.
pub fn wave(shape: u32, phase: f32, random: f32) -> f32 {
    match shape {
        0 => {
            let x = 2.0 * phase - 1.0;
            let y = -4.0 * x * (1.0 - size(x));
            -y * (0.775 + 0.225 * size(y))
        }
        1 => {
            if phase < 0.25 {
                4.0 * phase
            } else if phase < 0.75 {
                2.0 - 4.0 * phase
            } else {
                4.0 * phase - 4.0
            }
        }
        2 => 2.0 * phase - 1.0,
        3 => 1.0 - 2.0 * phase,
        4 => if phase < 0.5 { 1.0 } else { -1.0 },
        _ => random,
    }
}

/// Zeros are its start.
#[derive(Clone, Copy)]
pub struct Runner {
    pub phase: f32,
    random: f32,
    seed: u32,
    speaker: u32,
}

/// Speakers around: front left, front right, rear right, rear left.
pub const AROUND: u32 = 4;

impl Runner {
    pub const fn new(seed: u32) -> Self {
        Self { phase: 0.0, random: 0.0, seed, speaker: 0 }
    }

    fn next(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed >> 8
    }

    /// The wave now, and the place around the speakers. `synced`: the phase a
    /// clock gives.
    pub fn step(&mut self, shape: u32, speed: u32, synced: Option<f32>, seconds: f32) -> (f32, f32) {
        let phase = synced.unwrap_or_else(|| {
            let p = self.phase + hertz(speed) * seconds;
            if p >= 1.0 { (p - 1.0).min(0.999) } else { p }
        });
        if phase < self.phase {
            self.random = self.next() as f32 * (1.0 / 8_388_608.0) - 1.0;
        }
        let all = AROUND as f32;
        let jump = (phase * all) as u32;
        if jump != (self.phase * all) as u32 {
            // Another speaker, never the same one twice.
            self.speaker = (self.speaker + 1 + self.next() % (AROUND - 1)) % AROUND;
        }
        self.phase = phase;
        let value = wave(shape, phase, self.random);
        let place = match shape {
            // There and back.
            0 | 1 => 0.5 * all * (value + 1.0),
            2 => all * phase,
            3 => all * (1.0 - phase),
            4 => jump as f32,
            _ => self.speaker as f32,
        };
        (value, place)
    }
}

/// How much of a sound at `place` goes to `speaker`: constant power between
/// neighbours, nothing further away.
pub fn at_speaker(place: f32, speaker: f32) -> f32 {
    let all = AROUND as f32;
    let mut away = place - speaker;
    while away > 0.5 * all {
        away -= all;
    }
    while away < -0.5 * all {
        away += all;
    }
    let near = 1.0 - size(away);
    if near <= 0.0 {
        return 0.0;
    }
    let y = near * (2.0 - near);
    y * (0.775 + 0.225 * y)
}
