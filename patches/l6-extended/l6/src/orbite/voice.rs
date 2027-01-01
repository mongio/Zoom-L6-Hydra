//! The voice of ORBITE: one struck, blown or bowed thing for each turn.
//!
//! Modal: a voice is twelve resonators, each a point that goes round and shrinks.
//! What it is made of says how high, how loud and how long each is; how it is
//! touched says how it starts. The turn's length is its tail. From the idea of
//! the L6max's ORBITE, with six controls for six encoders.
//!
//! Nothing of a mixer is here.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::{exp2, root};

pub const KNOBS: usize = 6;
/// Wood, glass, bell, gong, and all there is between.
pub const MATTER: usize = 0;
/// Hammer, felt, breath, bow.
pub const TOUCH: usize = 1;
/// How much longer or shorter than the turn says; 64 = as it says.
pub const TAIL: usize = 2;
/// Dark to bright; 64 = as it is.
pub const LIGHT: usize = 3;
/// From six bare resonators to all there is: twins that beat, contact, air.
pub const DETAIL: usize = 4;
pub const WEAR: usize = 5;

const FRAMES: usize = 64;
const RATE: f32 = 48_000.0;
const BLOCK: f32 = FRAMES as f32 / RATE;
const PARTS: usize = 12;
const LOUD: f32 = 0.30;

/// Octaves over the note, loudness, part of the tail; how slowly it opens.
struct Matter {
    high: [f32; PARTS],
    gain: [f32; PARTS],
    ring: [f32; PARTS],
    bloom: f32,
}

/// The bare six first, then their company.
const ORDER: [usize; PARTS] = [0, 2, 4, 6, 8, 10, 1, 3, 5, 7, 9, 11];

#[rustfmt::skip]
const MATTERS: [Matter; 4] = [
    // legno
    Matter {
        high: [0.0000, 0.5945, 1.9928, 2.2016, 2.7866, 3.0875, 3.3646, 3.7004, 4.0444, 4.2479, 4.4594, 4.8580],
        gain: [0.9356, 0.0561, 0.3555, 0.0561, 0.0561, 0.0468, 0.1497, 0.0468, 0.0374, 0.0187, 0.0187, 0.0094],
        ring: [0.5000, 0.1200, 0.1500, 0.0700, 0.0600, 0.0500, 0.0600, 0.0300, 0.0300, 0.0200, 0.0200, 0.0150],
        bloom: 0.0,
    },
    // vetro
    Matter {
        high: [0.0000, 0.0058, 1.2141, 1.2203, 2.0875, 2.0942, 2.7290, 2.7377, 3.2296, 3.2357, 3.6554, 4.0179],
        gain: [0.6244, 0.3122, 0.3122, 0.1561, 0.2185, 0.1124, 0.1374, 0.0749, 0.0874, 0.0499, 0.0499, 0.0312],
        ring: [1.0000, 0.9500, 0.7000, 0.7000, 0.5000, 0.5000, 0.3500, 0.3500, 0.2500, 0.2500, 0.1800, 0.1200],
        bloom: 0.0,
    },
    // campana
    Matter {
        high: [-1.0000, 0.0000, 0.0043, 0.2510, 0.5907, 1.0000, 1.0050, 1.3300, 1.4168, 1.5898, 2.0600, 2.4410],
        gain: [0.2311, 0.3594, 0.1797, 0.3081, 0.1284, 0.4108, 0.2054, 0.1027, 0.0924, 0.1540, 0.1130, 0.0719],
        ring: [1.3000, 1.0000, 1.0000, 0.7500, 0.5000, 0.5000, 0.5000, 0.3000, 0.2800, 0.3000, 0.1800, 0.1200],
        bloom: 0.0,
    },
    // gong
    Matter {
        high: [-0.9714, 0.0000, 0.0101, 0.5160, 0.5753, 0.9782, 1.1440, 1.4114, 1.6645, 1.9561, 2.2388, 2.5607],
        gain: [0.2591, 0.3886, 0.2591, 0.2159, 0.1943, 0.2159, 0.1727, 0.1943, 0.1511, 0.1511, 0.1295, 0.1080],
        ring: [1.4000, 1.1000, 1.0000, 0.8000, 0.8000, 0.7000, 0.6000, 0.5500, 0.5000, 0.4500, 0.4000, 0.3500],
        bloom: 1.0,
    },
];

/// sin and cos of `x`, 0 to 2.2.
fn circle(x: f32) -> (f32, f32) {
    let h = 0.5 * x;
    let q = h * h;
    let s = h * (1.0 - q * (1.0 / 6.0 - q * (1.0 / 120.0 - q * (1.0 / 5040.0 - q * (1.0 / 362_880.0)))));
    let c = 1.0 - q * (0.5 - q * (1.0 / 24.0 - q * (1.0 / 720.0 - q * (1.0 / 40_320.0 - q * (1.0 / 3_628_800.0)))));
    let (sin, cos) = (2.0 * s * c, 1.0 - 2.0 * s * s);
    // Long rings are many turns: exactly of size 1.
    let even = 1.5 - 0.5 * (sin * sin + cos * cos);
    (sin * even, cos * even)
}

/// A slow wave, `x` in turns from 0: minus a sine, nearly.
fn wave(x: f32) -> f32 {
    let x = x - x as i32 as f32 - 0.5;
    let size = if x < 0.0 { -x } else { x };
    x * (8.0 - 16.0 * size)
}

/// It bends, and never goes past 1.
#[inline(always)]
fn soft(x: f32) -> f32 {
    let x = x.max(-3.0).min(3.0);
    let q = x * x;
    x * (27.0 + q) / (27.0 + 9.0 * q)
}

#[derive(Clone, Copy)]
struct Strike {
    /// MIDI note, with cents.
    note: f32,
    seconds: f32,
    force: f32,
}

#[derive(Clone, Copy)]
struct Voice {
    alive: bool,
    /// Waits a block, while what rang before makes room.
    next: Option<Strike>,
    note: f32,
    seconds: f32,
    force: f32,
    /// Seconds of breath or bow left; since the strike.
    left: f32,
    age: f32,
    /// The strike: where in it, how long, in samples; how hard.
    at: f32,
    width: f32,
    hit: f32,
    damped: bool,
    x: [f32; PARTS],
    y: [f32; PARTS],
    air: [f32; 2],
}

/// Zeros are its start.
pub struct Voices<const N: usize> {
    voice: [Voice; N],
    /// The controls on their way, and there is one.
    knobs: [f32; KNOBS],
    set: bool,
    seed: u32,
    time: f32,
    dull: [f32; 2],
}

impl<const N: usize> Voices<N> {
    /// Tenths of a semitone; force 0-1.
    pub fn strike(&mut self, n: usize, tenths: u32, seconds: f32, force: f32) {
        if let Some(v) = self.voice.get_mut(n) {
            v.next = Some(Strike { note: tenths as f32 * 0.1, seconds, force });
            v.alive = true;
        }
    }

    pub fn damp(&mut self, n: usize) {
        if let Some(v) = self.voice.get_mut(n) {
            (v.damped, v.left, v.next) = (true, 0.0, None);
        }
    }

    pub fn stop(&mut self) {
        for v in &mut self.voice {
            (v.alive, v.next, v.left, v.at, v.width) = (false, None, 0.0, 0.0, 0.0);
            (v.x, v.y) = ([0.0; PARTS], [0.0; PARTS]);
        }
    }

    pub fn sounds(&self) -> bool {
        self.voice.iter().any(|v| v.alive)
    }

    fn chance(&mut self) -> f32 {
        let x = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.seed = x;
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// A block. `held`: a hand is on the turn and its sound hangs there. `parts`:
    /// how many resonators a voice may use. False, and nothing written, if silent.
    pub fn render(&mut self, knobs: &[f32; KNOBS], held: u32, parts: usize, left: &mut [f32; FRAMES], right: &mut [f32; FRAMES]) -> bool {
        if !self.sounds() {
            self.set = false;
            return false;
        }
        for (now, to) in self.knobs.iter_mut().zip(knobs) {
            *now += (to - *now) * if self.set { 0.12 } else { 1.0 };
        }
        self.set = true;
        self.time += BLOCK;
        if self.time > 1000.0 {
            self.time = 0.0;
        }
        (*left, *right) = ([0.0; FRAMES], [0.0; FRAMES]);
        for n in 0..N {
            self.voice(n, held >> n & 1 != 0, parts.min(PARTS), left, right);
        }
        // The tape.
        let wear = self.knobs[WEAR];
        let drive = 0.6 + 2.0 * wear;
        let level = LOUD * (1.0 - 0.55 * wear);
        let open = 1.0 - 0.8 * wear * (2.0 - wear) * 0.95;
        let hiss = 0.004 * wear * wear;
        for i in 0..FRAMES {
            let noise = if wear > 0.01 { (self.chance() - 0.5) * hiss } else { 0.0 };
            self.dull[0] += open * (soft(left[i] * drive) + noise - self.dull[0]);
            self.dull[1] += open * (soft(right[i] * drive) - noise - self.dull[1]);
            left[i] = self.dull[0] * level;
            right[i] = self.dull[1] * level;
        }
        true
    }

    fn voice(&mut self, n: usize, held: bool, parts: usize, left: &mut [f32; FRAMES], right: &mut [f32; FRAMES]) {
        let Some(mut v) = self.voice.get(n).copied() else { return };
        if !v.alive {
            return;
        }
        let k = self.knobs;
        // Made of: between two of the four.
        let place = (k[MATTER] * 3.0).max(0.0).min(3.0);
        let first = (place as usize).min(2);
        let (a, b, mix) = (&MATTERS[first], &MATTERS[first + 1], place - first as f32);
        let detail = k[DETAIL];
        let parts = if detail < 0.01 { parts.min(6) } else { parts };
        let between = |a: f32, b: f32| a + (b - a) * mix;
        // Touched by.
        let touch = k[TOUCH] * 3.0;
        let pulse = (2.0 - touch).max(0.0).min(1.0);
        let bow = (touch - 2.0).max(0.0).min(1.0);
        let breath = (1.0 - if touch > 2.0 { touch - 2.0 } else { 2.0 - touch }).max(0.0);

        let mut fade = 1.0;
        let waits = v.next.is_some();
        if let Some(next) = v.next {
            if next.note != v.note && v.seconds > 0.0 && v.age >= 0.0 {
                // A block to leave the old note.
                fade = 0.93;
                v.age = -1.0;
            } else {
                v.next = None;
                let hz = 440.0 * exp2((next.note - 69.0) * (1.0 / 12.0));
                // A hammer is a small part of a wave, felt most of one.
                let soft = touch.min(1.0);
                v.width = (RATE / hz * (0.16 + 0.6 * soft)).max(12.0);
                (v.note, v.seconds, v.at, v.age, v.damped) = (next.note, next.seconds, 0.0, 0.0, false);
                v.force = next.force * (1.0 + 0.2 * detail * (self.chance() - 0.5));
                v.hit = v.force * pulse;
                v.left = if breath + bow > 0.0 { next.seconds * 0.6 } else { 0.0 };
            }
        }
        let striking = v.at < v.width && !(waits && v.age < 0.0);
        let long = k[TAIL] - 0.5;
        let mut tail = (v.seconds * 1.6 * exp2(5.0 * long)).max(0.06);
        if v.damped {
            tail = tail.min(0.4);
        }
        let wear = k[WEAR];
        let phase = self.time + 3.7 * n as f32;
        let wow = wear * wear * (0.45 * wave(phase * 0.53 + 1.0) + 0.1 * wave(phase * 6.1)) * (1.0 / 12.0);
        let settle = between(a.bloom, b.bloom) * detail;
        // A gong comes down a little as it goes.
        let age = v.age.max(0.0);
        let high = (v.note - 69.0) * (1.0 / 12.0) + 8.781_36 + wow + settle * 0.012 / (1.0 + 3.0 * age);
        let tilt = (k[LIGHT] - 0.5) * if k[LIGHT] < 0.5 { 4.0 } else { 1.8 };
        let trim = (1.25 - 0.25 * detail) * (1.0 - 0.5 * long.max(0.0)) * (1.0 - 0.18 * (k[LIGHT] - 0.5).max(0.0) * 2.0);

        let pumping = v.left > 0.0 && !held;
        let speed = if pumping { BLOCK / (v.seconds * 0.2).min(0.18 * bow + 0.35 * breath + 0.02) } else { 0.0 };
        let mut push = [0.0f32; FRAMES];
        if striking {
            // A raised cosine whose sum is 1, a little of it scattered.
            let step = 1.0 / v.width;
            let knock = 0.05 * detail * pulse * (1.0 - 0.7 * touch.min(1.0)) * v.hit;
            for (i, push) in push.iter_mut().enumerate() {
                if v.at >= v.width {
                    break;
                }
                let bump = 0.5 + 0.5 * wave(v.at * step + 0.25);
                *push = 2.0 * bump * step * v.hit;
                let noise = (self.chance() - 0.5) * bump * knock;
                left[i] += noise;
                right[i] += noise;
                v.at += 1.0;
            }
        }
        let mut loudest = 0.0f32;
        let mut part = 0;
        let rates = {
            let base = -9.966 / (RATE * tail);
            move |ring: f32| if held { 1.0 } else { exp2(base / ring) }
        };
        let side = (n as f32 - 0.5 * (N as f32 - 1.0)) * (0.7 / N as f32);
        // Two at a time: half the walks over the buffers.
        while part < parts {
            let pair = [ORDER[part], ORDER[part + 1]];
            let mut c = [0.0f32; 2];
            let mut s = [0.0f32; 2];
            let mut l = [0.0f32; 2];
            let mut r = [0.0f32; 2];
            for (two, p) in pair.into_iter().enumerate() {
                let over = between(a.high[p], b.high[p]);
                let octave = high + over;
                // Nothing over 15 kHz.
                let room = ((13.87 - octave) * 4.0).max(0.0).min(1.0);
                let (sin, cos) = circle(exp2(octave.min(13.9)) * (core::f32::consts::TAU / RATE));
                let size = root(v.x[p] * v.x[p] + v.y[p] * v.y[p]);
                if size < 1.0e-9 {
                    (v.x[p], v.y[p]) = (0.0, 0.0);
                }
                let mut turn = rates(between(a.ring[p], b.ring[p])) * fade;
                if pumping {
                    let flutter = if breath > 0.0 { 1.0 - breath * detail * (0.9 * self.chance() - 0.2) } else { 1.0 };
                    let to = v.force * flutter * (1.15 * breath + 0.75 * bow) * if breath > 0.0 { 1.0 / (1.0 + breath * 0.35 * p as f32) } else { 1.0 };
                    if size < 1.0e-4 {
                        v.x[p] += 2.0e-4;
                    } else if size < to {
                        turn *= 1.0 + ((to - size) * speed / size).min(0.6) * (1.0 / FRAMES as f32);
                    }
                }
                if size > 1.3 {
                    turn *= 0.9995;
                }
                let opens = 1.0 - settle * (1.0 - age / (age + 0.03 * p as f32 + 0.0001));
                let gain = between(a.gain[p], b.gain[p]) * exp2(tilt * over) * room * trim * opens * if p % 2 == 0 { 1.0 } else { detail };
                loudest = loudest.max(size * gain);
                let spread = if p % 2 == 0 { 0.1 + 0.05 * p as f32 } else { -0.1 - 0.05 * p as f32 } * (0.4 + 0.6 * detail) + side;
                (c[two], s[two]) = (cos * turn, sin * turn);
                (l[two], r[two]) = (gain * (1.0 - spread), gain * (1.0 + spread));
            }
            let (mut x0, mut y0, mut x1, mut y1) = (v.x[pair[0]], v.y[pair[0]], v.x[pair[1]], v.y[pair[1]]);
            for ((left, right), push) in left.iter_mut().zip(right.iter_mut()).zip(&push) {
                let (z0, z1) = (x0 * c[0] - y0 * s[0] + push, x1 * c[1] - y1 * s[1] + push);
                y0 = x0 * s[0] + y0 * c[0];
                y1 = x1 * s[1] + y1 * c[1];
                (x0, x1) = (z0, z1);
                *left += y0 * l[0] + y1 * l[1];
                *right += y0 * r[0] + y1 * r[1];
            }
            (v.x[pair[0]], v.y[pair[0]], v.x[pair[1]], v.y[pair[1]]) = (x0, y0, x1, y1);
            part += 2;
        }
        // Those the mixer has no time for are not kept for later.
        for p in ORDER.into_iter().skip(parts) {
            (v.x[p], v.y[p]) = (0.0, 0.0);
        }
        if breath + bow > 0.0 && (v.left > 0.0 && detail > 0.01 || v.air[0] > 1.0e-5 || v.air[0] < -1.0e-5) {
            // Air around the note.
            let level = if v.left > 0.0 { v.force * detail * (0.16 * breath + 0.035 * bow) * (age * 6.0).min(1.0) } else { 0.0 };
            let f = (exp2(high.min(12.0)) * (core::f32::consts::TAU / RATE)).min(0.6);
            for (left, right) in left.iter_mut().zip(right.iter_mut()) {
                let noise = (self.chance() - 0.5) * level;
                v.air[1] += f * v.air[0];
                v.air[0] += f * (noise - v.air[1] - 0.14 * v.air[0]);
                *left += v.air[0];
                *right += v.air[0];
            }
        }
        if !held {
            v.left = (v.left - BLOCK).max(0.0);
            if v.age >= 0.0 {
                v.age += BLOCK;
            }
        }
        if loudest < 2.0e-5 && !striking && v.left <= 0.0 && v.next.is_none() && v.at >= v.width {
            v.alive = false;
            (v.x, v.y, v.air) = ([0.0; PARTS], [0.0; PARTS], [0.0; 2]);
        }
        if let Some(to) = self.voice.get_mut(n) {
            *to = v;
        }
    }
}
