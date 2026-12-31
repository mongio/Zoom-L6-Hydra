//! ORBITE: turns of tape of different lengths. A point goes round on each; when
//! it passes one of its marks something happens. The turns can draw each other
//! until they fall together, or keep away from each other.
//!
//! Nothing of a mixer is here: `N` turns, six on the L6, eight on the L6max.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use super::math::exp2;

/// What a turn does at its marks.
pub const NOTE: u32 = 0;
pub const PAD: u32 = 1;
pub const GATE: u32 = 2;
pub const SWEEP: u32 = 3;
pub const THROW: u32 = 4;

/// The values of a turn, in their stored order, and their limits.
pub const SPEED: usize = 0;
pub const DOES: usize = 1;
pub const VALUE: usize = 2;
pub const LENGTH: usize = 3;
pub const HITS: usize = 4;
pub const LUCK: usize = 5;
pub const PULL: usize = 6;
pub const ON: usize = 7;
pub const VALUES: usize = 8;
pub const LIMITS: [(i32, i32); VALUES] = [(-63, 63), (0, 4), (0, 127), (0, 127), (1, 9), (0, 100), (-50, 50), (0, 1)];

pub type Orbit = [i32; VALUES];

/// Turns a second: at 0 still, at 1 one in a minute, at 63 four.
pub fn turns(speed: i32) -> f32 {
    if speed == 0 {
        return 0.0;
    }
    let way = (speed.abs() - 63) as f32 * (7.9 / 62.0);
    let hz = 4.0 * exp2(way);
    if speed < 0 { -hz } else { hz }
}

/// Seconds: 50 ms to 25 s.
pub fn seconds(length: i32) -> f32 {
    0.05 * exp2(length as f32 * (9.0 / 127.0))
}

/// sin(2 pi x), for x within one turn either way; good to 0.1 %.
fn sine(x: f32) -> f32 {
    let x = if x > 0.5 { x - 1.0 } else if x < -0.5 { x + 1.0 } else { x };
    let size = |x: f32| if x < 0.0 { -x } else { x };
    let y = x * (8.0 - 16.0 * size(x));
    y * (0.775 + 0.225 * size(y))
}

/// Within a turn. What is left is exact, so no mark is passed twice or never.
fn wrap(x: f32) -> f32 {
    let y = x - x as i32 as f32;
    if y >= 0.0 { y } else { (y + 1.0).min(0.999_999_94) }
}

/// The whole part, downwards.
fn floor(x: f32) -> i32 {
    let whole = x as i32;
    if x < whole as f32 { whole - 1 } else { whole }
}

/// Zeros are a good start: all at the top.
pub struct Turns<const N: usize> {
    pub at: [f32; N],
    seed: u32,
}

impl<const N: usize> Turns<N> {
    fn chance(&mut self) -> f32 {
        let mut x = if self.seed == 0 { 0x9e37_79b9 } else { self.seed };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// `seconds` further, but for those `held`. Each mark passed by a turn that is
    /// on calls `fire` with its number and the value, chance included.
    pub fn go(&mut self, orbits: &[Orbit; N], held: u32, seconds: f32, fire: &mut impl FnMut(usize, i32)) {
        let mut way = [0.0f32; N];
        for (n, (way, a)) in way.iter_mut().zip(orbits).enumerate() {
            let own = turns(a[SPEED]);
            *way = own;
            if a[PULL] == 0 || a[ON] == 0 {
                continue;
            }
            let (mut sum, mut others) = (0.0, 0.0);
            for (m, b) in orbits.iter().enumerate() {
                if m != n && b[ON] != 0 {
                    sum += sine(self.at[m] - self.at[n]);
                    others += 1.0;
                }
            }
            if others > 0.0 {
                let own = if own < 0.0 { -own } else { own };
                *way += a[PULL] as f32 * (1.1 / 50.0) * own.max(0.06) * sum / others;
            }
        }
        for (n, way) in way.into_iter().enumerate() {
            if held >> n & 1 == 0 {
                self.shift(orbits, n, way * seconds, fire);
            }
        }
    }

    /// Turn `n` by a part of it, either way.
    pub fn shift(&mut self, orbits: &[Orbit; N], n: usize, by: f32, fire: &mut impl FnMut(usize, i32)) {
        let (Some(a), Some(from)) = (orbits.get(n), self.at.get(n).copied()) else { return };
        let to = from + by;
        let cell = |x: f32| floor(x * a[HITS].max(1) as f32);
        if a[ON] != 0 && cell(from) != cell(to) {
            let luck = a[LUCK] as f32;
            if self.chance() * 140.0 >= luck {
                let mut value = a[VALUE];
                if self.chance() * 100.0 < luck {
                    value += ((self.chance() - 0.5) * luck * 0.5) as i32;
                }
                fire(n, value.clamp(0, 127));
            }
        }
        if let Some(at) = self.at.get_mut(n) {
            *at = wrap(to);
        }
    }

    /// All at the top, at once.
    pub fn together(&mut self, orbits: &[Orbit; N], fire: &mut impl FnMut(usize, i32)) {
        for (n, (at, a)) in self.at.iter_mut().zip(orbits).enumerate() {
            *at = 0.0;
            // Backwards it passes the top with the next step.
            if a[ON] != 0 && a[SPEED] >= 0 {
                fire(n, a[VALUE]);
            }
        }
    }
}

/// What a mark leaves behind: up at once, held for a part of its length, down.
#[derive(Clone, Copy)]
pub struct Burst {
    left: f32,
    length: f32,
    peak: f32,
    pub env: f32,
}

impl Burst {
    pub fn start(&mut self, length: f32, peak: f32) {
        (self.left, self.length, self.peak) = (length, length, peak);
    }
    pub fn stop(&mut self) {
        (self.left, self.length) = (0.0, 0.3);
    }
    /// How much of the length is left, 1 to 0.
    pub fn rest(&self) -> f32 {
        if self.length > 0.0 { (self.left / self.length).max(0.0) } else { 0.0 }
    }
    /// The envelope before and after `seconds`.
    pub fn go(&mut self, seconds: f32) -> (f32, f32) {
        let was = self.env;
        self.left = (self.left - seconds).max(0.0);
        let up = self.left > 0.55 * self.length;
        let (to, time) = if up { (self.peak, (self.length * 0.08).min(0.4) + 0.004) } else { (0.0, self.length * 0.2 + 0.004) };
        self.env += (to - self.env) * (seconds / (time + seconds));
        if !up && self.env < 1.0e-4 {
            self.env = 0.0;
        }
        (was, self.env)
    }
}

/// Degrees in tenths of a semitone, and after how many the scale begins again.
pub struct Scale(&'static [u8], u32);
const fn octave(degrees: &'static [u8]) -> Scale {
    Scale(degrees, 120)
}
const fn steps<const M: usize>(by: u8) -> [u8; M] {
    let mut out = [0; M];
    let mut n = 0;
    while n < M {
        out[n] = by * n as u8;
        n += 1;
    }
    out
}
const QUARTERS: [u8; 24] = steps(5);
const TENTHS: [u8; 120] = steps(1);
const HARMONICS: usize = 28;
/// The order is the page's.
pub const SCALES: [Scale; 30] = [
    octave(&[0, 30, 50, 70, 100]),
    octave(&[0, 20, 40, 70, 90]),
    octave(&[0, 20, 30, 70, 80]),
    octave(&[0, 10, 50, 70, 100]),
    octave(&[0, 10, 50, 60, 100]),
    octave(&[0, 20, 40, 50, 70, 90, 110]),
    octave(&[0, 20, 30, 50, 70, 90, 100]),
    octave(&[0, 10, 30, 50, 70, 80, 100]),
    octave(&[0, 20, 40, 60, 70, 90, 110]),
    octave(&[0, 20, 40, 50, 70, 90, 100]),
    octave(&[0, 20, 30, 50, 70, 80, 100]),
    octave(&[0, 10, 30, 50, 60, 80, 100]),
    octave(&[0, 30, 50, 60, 70, 100]),
    octave(&[0, 20, 30, 50, 70, 80, 110]),
    octave(&[0, 10, 40, 50, 70, 80, 100]),
    octave(&[0, 20, 30, 60, 70, 80, 110]),
    octave(&[0, 10, 40, 60, 80, 100, 110]),
    octave(&[0, 20, 40, 60, 90, 100]),
    octave(&[0, 10, 40, 60, 70, 100]),
    octave(&[0, 10, 30, 40, 60, 70, 90, 100]),
    octave(&[0, 20, 40, 60, 80, 100]),
    octave(&[0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110]),
    octave(&[0, 24, 48, 72, 96]),
    octave(&[0, 12, 27, 54, 67, 79, 95]),
    octave(&[0, 20, 35, 50, 70, 90, 105]),
    octave(&[0, 15, 30, 50, 70, 80, 100]),
    octave(&QUARTERS),
    Scale(&[0, 15, 29, 44, 59, 73, 88, 102, 117, 132, 146, 161, 176], 190),
    octave(&[]),
    octave(&TENTHS),
];
/// Partials 1-32, tenths of a semitone over the first.
const PARTIALS: [u16; 32] = [
    0, 120, 190, 240, 279, 310, 337, 360, 380, 399, 415, 430, 444, 457, 469, 480, 490, 500, 510, 519, 527, 535, 543, 550,
    557, 564, 571, 577, 583, 589, 595, 600,
];

/// Tenths of a semitone, five octaves up from the tonic (0-11, 0 = DO1 at 24).
pub fn pitch(scale: u32, tonic: u32, value: i32) -> u32 {
    let value = value.clamp(0, 127) as u32;
    let root = 240 + 10 * tonic.min(11);
    if scale as usize == HARMONICS {
        return root + PARTIALS.get(((value * 31 + 63) / 127) as usize).map_or(0, |p| u32::from(*p));
    }
    let Some(Scale(degrees, period)) = SCALES.get(scale as usize) else { return root };
    let count = degrees.len() as u32;
    if count == 0 {
        return root;
    }
    let degree = (value * 600 * count + 127 * period / 2) / (127 * period);
    root + period * (degree / count) + degrees.get((degree % count) as usize).map_or(0, |d| u32::from(*d))
}
