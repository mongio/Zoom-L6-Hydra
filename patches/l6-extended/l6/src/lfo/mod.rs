//! Six LFOs, one for each encoder, from the two of the L6max Extended.
//!
//! LFO 1 starts on channel 1 and so on; the editor sends them elsewhere. Each
//! moves pan, level, sends, filter or EQ of a channel, turns it around the four
//! speakers of MASTER and stereo AUX, or moves MASTER or a parameter of TIMELAG
//! or SCIA, or how ORBITE's voice sounds.
//!
//! HIGH held opens their page on the mixer: the encoders are the depth, HIGH
//! again and they are the speed, MUTE puts an LFO in and out. They go with the
//! scenes.
//!
//! An LFO moves around the value set on the channel and never writes it: a task
//! computes the gains every 16 ms with the stock laws and posts them as the
//! stock ramps. Level and sends only go down from it, and at 0 they stay there.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering::*};

use super::aux_stereo::{self as aux, B, BALANCE_LAW, CHANNELS, LANES, PAN_LAW, REC_AUX, REC_PAN, SEND_LAW, c_f32, c_u8, get, lanes, position, stereo, table as law_at};
use super::octo::math;
use super::pads::SCENES;
use super::wire::Out;
use super::{CONFIG, now, orbite, state, table};
use crate::rust::prelude::*;
use crate::rust::sync::spawn_task;

#[path = "engine.rs"]
mod engine;
use engine::{Runner, SHAPES, SYNCS, at_speaker};

pub const COUNT: usize = 6;
/// Scenes A-C, then the LFOs as they are.
pub const SETS: usize = SCENES + 1;
pub const NOW: usize = SCENES;
const STEP_MS: u32 = 16;
const STEP_TICKS: u32 = STEP_MS;

// Destinations on a channel.
const PAN: u32 = 0;
const LEVEL: u32 = 1;
const AUX1: u32 = 2;
/// In stereo the position in the AUX.
const AUX2: u32 = 3;
const EFX: u32 = 4;
const FILTER: u32 = 5;
const AROUND: u32 = 6;
const EQ_FREQ: u32 = 7;
const EQ_MID: u32 = 8;
const EQ_HIGH: u32 = 9;
const EQ_LOW: u32 = 10;
/// The first ones move a value.
const MOVED: usize = 5;
/// Channels 0-5, then:
const MASTER: u32 = 6;
const TIMELAG: u32 = 7;
const SCIA: u32 = 8;
const VOICE: u32 = 9;

/// The values of one, in the order of messages and card, with their most.
const CHANNEL: usize = 0;
const DEST: usize = 1;
const SHAPE: usize = 2;
const SPEED: usize = 3;
const SYNC: usize = 4;
const DEPTH: usize = 5;
const IN: usize = 6;
pub const VALUES: usize = 7;
const MOST: [u32; VALUES] = [VOICE, 10, SHAPES - 1, 127, SYNCS.len() as u32 - 1, 100, 1];
const BITS: [u32; VALUES] = [4, 4, 3, 7, 4, 7, 1];
/// Over the packed values: there is one.
const KEPT: u32 = 1 << 30;

type Lfo = [u32; VALUES];

fn pack(lfo: &Lfo) -> u32 {
    let (mut word, mut at) = (KEPT, 0);
    for (value, bits) in lfo.iter().zip(BITS) {
        word |= value << at;
        at += bits;
    }
    word
}

fn unpack(word: u32) -> Option<Lfo> {
    if word & KEPT == 0 {
        return None;
    }
    let mut at = 0;
    let mut lfo = [0; VALUES];
    for (value, bits) in lfo.iter_mut().zip(BITS) {
        *value = word >> at & ((1 << bits) - 1);
        at += bits;
    }
    Some(lfo)
}

fn first(n: usize) -> Lfo {
    [n as u32, PAN, 0, 50 + 3 * n as u32, 0, 60, 0]
}

/// How many destinations a channel has.
fn goals(channel: u32) -> u32 {
    match channel {
        MASTER => 2,
        TIMELAG | SCIA => 8,
        VOICE => orbite::KNOBS as u32,
        _ => EQ_LOW + 1,
    }
}

// HIGH, MID, LOW.
const BANDS: usize = 3;
/// Audio blocks in a step.
const EQ_BLOCKS: u32 = 12;
const LEVELS: usize = 0x8032_de9a;
const REC_EFX: usize = 0x09;
const LEVEL_LAW: usize = 0x8008_c948;
const EQ_GAIN_LAW: usize = 0x8008_bf48;
const EQ_HIGH_LAW: usize = 0x8008_c148;
const EQ_LOW_LAW: usize = 0x8008_c348;
const EQ_FREQ_LAW: usize = 0x8008_c548;
const EQ_Q_LAW: usize = 0x8008_c748;
/// From a value to a ring's row: from the left, from the middle.
const LEVEL_ROWS: usize = 0x800a_2a38;
const PAN_ROWS: usize = 0x800a_29b8;
const RING_REST_MS: u32 = 700;
/// The sums of MASTER, left and right.
const MASTER_PLANES: [usize; 2] = [B + 0x33b8, B + 0x34b8];

const KEY: u32 = 12;
const VIEW: u8 = 0;
const HOLD_MS: u32 = 700;
const BLINK_MS: u32 = 400;
const CLOCK_LOST_MS: u32 = 500;
const LIGHTS: usize = 0x8051_639c + 2 * 48;
/// Over a ring's number: drawn from here.
const MINE: u32 = 0x100;
const UNDRAWN: u32 = u32::MAX;

#[repr(C)]
pub struct Lfos {
    awake: AtomicU32,
    /// The task is there.
    running: AtomicU32,
    sets: [[AtomicU32; COUNT]; SETS],
    /// Wave and phase, 7 bits each.
    seen: [AtomicU32; COUNT],
    /// Rows of each lane's gains that are moved here, bit 5 = EFX.
    owned: [AtomicU32; LANES],
    /// The filters' knobs, `f32` bits.
    filters: [AtomicU32; CHANNELS],
    eq_to: [[[AtomicU32; 5]; BANDS]; LANES],
    eq_left: [[AtomicU32; BANDS]; LANES],
    /// MASTER, left and right less 1, `f32` bits; where the audio is.
    master: [AtomicU32; 2],
    master_now: UnsafeCell<[f32; 2]>,
    ring_at: [AtomicU32; CHANNELS],

    // The tempo: a MIDI clock while there is one, or TAP.
    clocks: AtomicU32,
    clock_at: AtomicU32,
    clock_period: AtomicU32,
    clock_start: AtomicU32,
    clock_source: AtomicU32,
    /// ms of a quarter, 0 = 500; a beat; the first tap of a row, how many.
    beat: AtomicU32,
    beat_at: AtomicU32,
    tap_from: AtomicU32,
    taps: AtomicU32,

    /// 0 closed, 1 depths, 2 speeds.
    page: AtomicU32,
    polled: AtomicU32,
    since: AtomicU32,
    missed: AtomicU32,
    done: AtomicU32,
    lit: AtomicU32,
}

fn limit(x: f32) -> f32 {
    x.max(0.0).min(127.0)
}

/// A stock law read between its entries.
fn law(base: usize, x: f32) -> f32 {
    let x = limit(x);
    let i = x as usize;
    let a = law_at(base, i);
    a + (law_at(base, i + 1) - a) * (x - i as f32)
}

/// A value moved by `offset`; None keeps the stock gain.
fn moved(base: usize, offset: f32) -> Option<f32> {
    (offset != 0.0 && base > 0).then(|| limit(base as f32 + offset))
}

unsafe fn ramp(target: usize, state: usize, value: f32) {
    unsafe { mixer_gain_ramp(target as *mut f32, STEP_MS, state as *mut u8, value) };
}

fn post(bus: usize, lane: usize) -> bool {
    c_u8(0x114 + 0x50 * bus + 8 * lane) != 0
}

fn level_of(lane: usize) -> usize {
    (unsafe { ((LEVELS + lane) as *const u8).read_volatile() } as i8).clamp(0, 127) as usize
}

/// The rows of a lane that change with a destination.
fn rows_of(lane: usize, dest: u32) -> u32 {
    let both = stereo();
    match dest {
        PAN => 1,
        LEVEL => {
            let one = post(0, lane);
            let two = if both { one } else { post(1, lane) };
            1 | u32::from(one) << 1 | u32::from(two) << 2 | 1 << 5
        }
        AUX1 => 1 << 1 | if both { 1 << 2 } else { 0 },
        AUX2 => 1 << 2 | if both { 1 << 1 } else { 0 },
        AROUND => 1 | if both { 1 << 1 | 1 << 2 } else { 0 },
        _ => 1 << 5,
    }
}

/// Left and right at pan `p`, as the stock pan does for the lane.
fn pan_factors(lane: usize, p: f32) -> (f32, f32) {
    let p = limit(p);
    if lane < 2 {
        (law(PAN_LAW, p), law(PAN_LAW, 127.0 - p))
    } else if lane.is_multiple_of(2) {
        (law(BALANCE_LAW, p), 0.0)
    } else {
        (0.0, law(BALANCE_LAW, 127.0 - p))
    }
}

/// A channel on its way around: where, and how far from its own pan.
type Turn = (f32, f32);

/// `own` where the channel's pan puts it; the pair of speakers.
fn turned(turn: Option<Turn>, lane: usize, own: (f32, f32), pair: (f32, f32)) -> (f32, f32) {
    let Some((place, depth)) = turn else { return own };
    // The right of a stereo channel is one speaker on.
    let place = place + if lane >= 2 && lane % 2 == 1 { 1.0 } else { 0.0 };
    let side = |speaker: f32, own: f32| own + (at_speaker(place, speaker) - own) * depth;
    (side(pair.0, own.0), side(pair.1, own.1))
}

unsafe fn move_lane(lane: usize, offsets: &[f32; MOVED], turn: Option<Turn>, rows: u32) {
    let record = if lane < 2 { lane } else { lane & !1 };
    let level = moved(level_of(record), offsets[LEVEL as usize]).map_or(c_f32(0x98 + 4 * lane), |v| law(LEVEL_LAW, 127.0 - v))
        * c_f32(0x70 + 4 * lane);
    if rows & 1 != 0 {
        let offset = offsets[PAN as usize];
        let own = if offset == 0.0 {
            (c_f32(0xc0 + 8 * lane), c_f32(0xc4 + 8 * lane))
        } else {
            pan_factors(lane, get(record, REC_PAN) as f32 + offset)
        };
        let (left, right) = turned(turn, lane, own, (0.0, 1.0));
        unsafe {
            ramp(B + 0x5e34 + 4 * lane, B + 0x5ed4 + 12 * lane, level * left);
            ramp(B + 0x5e5c + 4 * lane, B + 0x5f4c + 12 * lane, level * right);
        }
    }
    if rows & (1 << 1 | 1 << 2) != 0 {
        let send = |bus: usize, dest: u32| {
            let gain = moved(get(record, REC_AUX + bus), offsets[dest as usize])
                .map_or(c_f32(0x110 + 0x50 * bus + 8 * lane), |v| law(SEND_LAW, 127.0 - v));
            if post(bus, lane) { gain * level } else { gain }
        };
        let (one, two) = if stereo() {
            let gain = send(0, AUX1);
            let own = pan_factors(lane, position(lane) as f32 + offsets[AUX2 as usize]);
            let (left, right) = turned(turn, lane, own, (3.0, 2.0));
            (gain * left, gain * right)
        } else {
            (send(0, AUX1), send(1, AUX2))
        };
        unsafe {
            if rows & 1 << 1 != 0 {
                ramp(B + 0x5e84 + 4 * lane, B + 0x5fc4 + 12 * lane, one);
            }
            if rows & 1 << 2 != 0 {
                ramp(B + 0x5eac + 4 * lane, B + 0x603c + 12 * lane, two);
            }
        }
    }
    if rows & 1 << 5 != 0 {
        let gain = moved(get(record, REC_EFX), offsets[EFX as usize]).map_or(c_f32(0x1b0 + 4 * lane), |v| law(SEND_LAW, 127.0 - v));
        unsafe { ramp(B + 0x60f4 + 8 * lane, B + 0x6144 + 12 * lane, gain * level) };
    }
}

fn eq_band(dest: u32) -> Option<usize> {
    match dest {
        EQ_FREQ | EQ_MID => Some(1),
        EQ_HIGH => Some(0),
        EQ_LOW => Some(2),
        _ => None,
    }
}

/// The gain of each band, the frequency of MID.
type EqOffsets = [f32; BANDS + 1];

/// What one step does to everything.
struct Moves {
    offsets: [[f32; MOVED]; CHANNELS],
    turns: [Option<Turn>; CHANNELS],
    rows: [u32; LANES],
    eq: [EqOffsets; CHANNELS],
    bands: [u32; CHANNELS],
    filters: [f32; CHANNELS],
    level: f32,
    pan: f32,
    effects: [[i32; 8]; 2],
    voice: [f32; orbite::KNOBS],
    /// What the encoders are on now.
    shown: Option<u32>,
    rings: [Option<f32>; CHANNELS],
}

impl Lfos {
    pub fn wake(&self) {
        if self.awake.load(Acquire) == 0 {
            for (n, to) in self.sets[NOW].iter().enumerate() {
                to.store(pack(&first(n)), Relaxed);
            }
            self.awake.store(1, Release);
        }
    }

    pub fn get(&self, set: usize, n: usize) -> Option<Lfo> {
        self.sets.get(set)?.get(n).and_then(|w| unpack(w.load(Relaxed)))
    }

    /// Kept within what makes sense.
    fn keep(&self, set: usize, n: usize, mut lfo: Lfo) {
        for (value, most) in lfo.iter_mut().zip(MOST) {
            *value = (*value).min(most);
        }
        if lfo[DEST] >= goals(lfo[CHANNEL]) {
            lfo[DEST] = 0;
        }
        if let Some(to) = self.sets.get(set).and_then(|s| s.get(n)) {
            to.store(pack(&lfo), Relaxed);
        }
        if set == NOW && lfo[IN] != 0 {
            self.start();
        }
    }

    pub fn set(&self, set: usize, n: usize, index: usize, to: u32) {
        let mut lfo = self.get(set, n).unwrap_or(first(n));
        let Some(value) = lfo.get_mut(index) else { return };
        let was = core::mem::replace(value, to);
        // Another kind of channel has other destinations.
        if index == CHANNEL && goals(was) != goals(to) {
            lfo[DEST] = if to >= TIMELAG { 2 } else { 0 };
        }
        self.keep(set, n, lfo);
        table::changed();
    }

    pub fn copy(&self, from: usize, to: usize) {
        for n in 0..COUNT {
            if let Some(lfo) = self.get(from, n) {
                self.keep(to, n, lfo);
            }
        }
        table::changed();
    }

    pub fn recall(&self, scene: usize) {
        if scene < SCENES {
            self.copy(scene, NOW);
        }
    }
    pub fn remember(&self, scene: usize) {
        if scene < SCENES {
            self.copy(NOW, scene);
        }
    }

    pub fn filter_offset(&self, channel: usize) -> f32 {
        self.filters.get(channel).map_or(0.0, |f| f32::from_bits(f.load(Relaxed)))
    }

    /// The gain of a lane's row is moved here.
    pub fn owns(&self, lane: usize, row: u32) -> bool {
        row < 5 && self.owned.get(lane).is_some_and(|rows| rows.load(Acquire) >> row & 1 != 0)
    }

    pub fn ring_drawn(&self, ring: usize) {
        if let Some(at) = self.ring_at.get(ring) {
            at.store(now(), Relaxed);
        }
    }

    // ------------------------------------------------------------------- tempo

    /// A realtime byte: 1 from MIDI IN, 2 from the computer. The first to come
    /// counts until it stops.
    pub fn realtime(&self, byte: u8, source: u32) {
        if !matches!(byte, 0xf8 | 0xfa) {
            return;
        }
        let at = now();
        let since = at.wrapping_sub(self.clock_at.load(Relaxed));
        if self.clock_source.load(Relaxed) != source {
            if self.clock_source.load(Relaxed) != 0 && since < CLOCK_LOST_MS {
                return;
            }
            self.clock_source.store(source, Relaxed);
        }
        if byte == 0xfa {
            self.clock_start.store(1, Relaxed);
            return;
        }
        let period = if since < CLOCK_LOST_MS {
            let old = f32::from_bits(self.clock_period.load(Relaxed));
            if old == 0.0 { since as f32 } else { old + 0.1 * (since as f32 - old) }
        } else {
            0.0
        };
        self.clock_period.store(period.to_bits(), Relaxed);
        if self.clock_start.swap(0, Relaxed) != 0 {
            self.clocks.store(0, Relaxed);
        } else {
            self.clocks.fetch_add(1, Relaxed);
        }
        self.clock_at.store(at, Release);
    }

    pub fn tapped(&self) {
        let time = now();
        let last = self.beat_at.load(Relaxed);
        let taps = self.taps.load(Relaxed);
        if taps == 0 || time.wrapping_sub(last) > 3000 {
            self.tap_from.store(time, Relaxed);
            self.taps.store(1, Relaxed);
        } else {
            self.beat.store((time.wrapping_sub(self.tap_from.load(Relaxed)) / taps).clamp(200, 6000), Relaxed);
            self.taps.store(taps + 1, Relaxed);
            table::changed();
        }
        self.beat_at.store(time, Relaxed);
    }

    pub fn beat(&self) -> u32 {
        match self.beat.load(Relaxed) {
            0 => 500,
            ms => ms,
        }
    }
    pub fn keep_beat(&self, ms: u32) {
        self.beat.store(ms.clamp(200, 6000), Relaxed);
    }
    pub fn set_beat(&self, ms: u32) {
        self.keep_beat(ms);
        self.taps.store(0, Relaxed);
        table::changed();
    }

    fn clock(&self) -> Option<f32> {
        let period = f32::from_bits(self.clock_period.load(Relaxed));
        (now().wrapping_sub(self.clock_at.load(Acquire)) < CLOCK_LOST_MS && period > 0.0).then_some(period)
    }

    fn synced(&self, clocks: u32) -> Option<f32> {
        if clocks == 0 {
            return None;
        }
        let phase = if let Some(period) = self.clock() {
            let since = now().wrapping_sub(self.clock_at.load(Relaxed)) as f32;
            ((self.clocks.load(Relaxed) % clocks) as f32 + (since / period).min(1.0)) / clocks as f32
        } else {
            let length = self.beat() * clocks / 24;
            now().wrapping_sub(self.beat_at.load(Relaxed)) as f32 % length as f32 / length as f32
        };
        Some(if phase >= 1.0 { phase - 1.0 } else { phase })
    }

    // -------------------------------------------------------------------- task

    fn start(&self) {
        if self.running.swap(1, AcqRel) == 0 && unsafe { spawn_task(task, c"L6Lfo", 768, core::ptr::null_mut(), 6) }.is_err() {
            self.running.store(0, Release);
        }
    }

    fn sum(&self, runners: &mut [Runner; COUNT], ms: u32) -> Moves {
        let mut m = Moves {
            offsets: [[0.0; MOVED]; CHANNELS],
            turns: [None; CHANNELS],
            rows: [0; LANES],
            eq: [[0.0; BANDS + 1]; CHANNELS],
            bands: [0; CHANNELS],
            filters: [0.0; CHANNELS],
            level: 1.0,
            pan: 0.0,
            effects: [[0; 8]; 2],
            voice: [0.0; orbite::KNOBS],
            shown: match unsafe { panel_view.read() } {
                0 => Some(EQ_HIGH),
                // With the filters on FREQ's rings are theirs.
                1 => state().filter(|st| !st.filter.on()).map(|_| EQ_FREQ),
                2 => Some(EQ_MID),
                3 => Some(EQ_LOW),
                4 => Some(AUX1),
                5 => Some(AUX2),
                6 => Some(EFX),
                7 => Some(PAN),
                8 => Some(LEVEL),
                _ => None,
            },
            rings: [None; CHANNELS],
        };
        for (n, runner) in runners.iter_mut().enumerate() {
            let Some(lfo) = self.get(NOW, n) else { continue };
            let synced = SYNCS.get(lfo[SYNC] as usize).and_then(|clocks| self.synced(*clocks));
            let (value, place) = runner.step(lfo[SHAPE], lfo[SPEED], synced, ms as f32 * 0.001);
            if let Some(seen) = self.seen.get(n) {
                seen.store(((value + 1.0) * 63.5) as u32 | ((runner.phase * 127.0) as u32) << 8, Relaxed);
            }
            if lfo[IN] == 0 || lfo[DEPTH] == 0 {
                continue;
            }
            let depth = lfo[DEPTH] as f32 * 0.01;
            // All of it moves the value by half of its range, up and down.
            let offset = 64.0 * value * depth;
            let dest = lfo[DEST];
            match lfo[CHANNEL] {
                MASTER if dest == LEVEL => {
                    let g = 1.0 - depth * 0.5 * (1.0 - value);
                    m.level *= g * g;
                }
                MASTER => m.pan += offset,
                effect @ (TIMELAG | SCIA) => {
                    if let Some(to) = m.effects.get_mut((effect - TIMELAG) as usize).and_then(|e| e.get_mut(dest as usize)) {
                        *to += (500.0 * value * depth) as i32;
                    }
                }
                VOICE => {
                    if let Some(to) = m.voice.get_mut(dest as usize) {
                        *to += offset;
                    }
                }
                channel => {
                    // A level or a send only goes down from where it is set, all
                    // the way at full depth: never louder than one asked for.
                    let down = matches!(dest, LEVEL | AUX1 | EFX) || dest == AUX2 && !stereo();
                    let offset = if down { 63.5 * depth * (value - 1.0) } else { offset };
                    let c = (channel as usize).min(CHANNELS - 1);
                    if dest == FILTER {
                        m.filters[c] += offset;
                        continue;
                    }
                    if m.shown == Some(dest) {
                        m.rings[c] = Some(m.rings[c].unwrap_or(0.0) + offset);
                    }
                    if let Some(band) = eq_band(dest) {
                        m.bands[c] |= 1 << band;
                        m.eq[c][if dest == EQ_FREQ { BANDS } else { band }] += offset;
                        continue;
                    }
                    if dest == AROUND {
                        if !stereo() {
                            continue;
                        }
                        m.turns[c] = Some((place, depth));
                    } else if let Some(to) = m.offsets[c].get_mut(dest as usize) {
                        *to += offset;
                    }
                    let (lane, other) = lanes(c);
                    for l in [Some(lane), other].into_iter().flatten() {
                        m.rows[l] |= rows_of(l, dest);
                    }
                }
            }
        }
        m
    }

    /// One band around the values set on the channel.
    unsafe fn move_eq(&self, lane: usize, band: usize, offsets: &EqOffsets) {
        let record = if lane < 2 { lane } else { lane & !1 };
        let field = |f: usize| get(record, f) as f32;
        let gain = limit(field(2 + 2 * band) + offsets[band]);
        let db = law(EQ_GAIN_LAW, gain);
        let (kind, hz, q) = match band {
            0 => (8, law(EQ_HIGH_LAW, gain), 0.0),
            1 => (10, law(EQ_FREQ_LAW, limit(field(5) + offsets[BANDS])), law(EQ_Q_LAW, gain)),
            _ => (9, law(EQ_LOW_LAW, gain), 0.0),
        };
        let mut out = [0.0f32; 5];
        unsafe { dsp_eq_design(out.as_mut_ptr(), kind, hz, db, 0.0, q) };
        if band != 1 {
            out[2] = out[3];
        }
        let (to, left) = (&self.eq_to[lane][band], &self.eq_left[lane][band]);
        left.store(0, Release);
        for (to, value) in to.iter().zip(out) {
            to.store(value.to_bits(), Relaxed);
        }
        left.store(EQ_BLOCKS, Release);
    }

    /// The rings of the page the encoders are on follow what moves.
    fn follow(&self, m: &Moves, drawn: &mut [u32; CHANNELS]) {
        let time = now();
        let free = self.page.load(Relaxed) == 0 && state().is_some_and(|st| st.octo.encoders_free());
        for c in 0..CHANNELS {
            let rest = time.wrapping_sub(self.ring_at[c].load(Relaxed)) < RING_REST_MS;
            if rest || !free {
                drawn[c] = UNDRAWN;
                continue;
            }
            let offset = match m.rings[c] {
                Some(offset) => offset,
                // It left: once more, on the value.
                None if drawn[c] != UNDRAWN => 0.0,
                None => continue,
            };
            let (lane, _) = lanes(c);
            let Some((middle, base)) = (match m.shown {
                Some(PAN) => Some((true, get(lane, REC_PAN))),
                Some(LEVEL) => Some((false, level_of(lane))),
                Some(AUX1) => Some((false, get(lane, REC_AUX))),
                Some(AUX2) => Some((stereo(), get(lane, REC_AUX + 1))),
                Some(EFX) => Some((false, get(lane, REC_EFX))),
                Some(EQ_HIGH) => Some((true, get(lane, 2))),
                Some(EQ_MID) => Some((true, get(lane, 4))),
                Some(EQ_FREQ) => Some((false, get(lane, 5))),
                Some(EQ_LOW) => Some((true, get(lane, 6))),
                _ => None,
            }) else {
                continue;
            };
            if base == 0 && !middle {
                continue;
            }
            let value = limit(base as f32 + offset) as usize;
            let row = u32::from(unsafe { ((if middle { PAN_ROWS } else { LEVEL_ROWS } + value) as *const u8).read() });
            if drawn[c] != row {
                unsafe { panel_ring_row(c as u32 | MINE, u32::from(middle), row) };
                drawn[c] = row;
            }
            if m.rings[c].is_none() {
                drawn[c] = UNDRAWN;
            }
        }
    }

    // ------------------------------------------------------------------- audio

    /// Before the output stage: EQ one step nearer, MASTER's sums moved.
    pub unsafe fn audio(&self) {
        if self.running.load(Relaxed) == 0 {
            return;
        }
        for lane in 0..LANES {
            for band in 0..BANDS {
                let left = self.eq_left[lane][band].load(Acquire);
                if left == 0 {
                    continue;
                }
                let (live, count) = match band {
                    0 => (B + 0x5ac8 + 24 * lane, 3),
                    1 => (B + 0x5bb8 + 40 * lane, 5),
                    _ => (B + 0x5d48 + 24 * lane, 3),
                };
                for (n, to) in self.eq_to[lane][band].iter().enumerate().take(count) {
                    let to = f32::from_bits(to.load(Relaxed));
                    unsafe {
                        let at = (live as *mut f32).add(n);
                        let now = at.read();
                        at.write(if left == 1 { to } else { now + (to - now) / left as f32 });
                    }
                }
                self.eq_left[lane][band].store(left - 1, Release);
            }
        }
        let now = unsafe { &mut *self.master_now.get() };
        for ((plane, to), now) in MASTER_PLANES.into_iter().zip(&self.master).zip(now) {
            let to = f32::from_bits(to.load(Relaxed));
            let from = *now;
            if to == 0.0 && from == 0.0 {
                continue;
            }
            // A quarter of the way each block, in a straight line.
            let away = to - from;
            let next = if away < 1.0e-4 && away > -1.0e-4 { to } else { from + 0.25 * away };
            *now = next;
            let step = (next - from) * (1.0 / 64.0);
            let mut gain = 1.0 + from;
            for sample in unsafe { &mut *(plane as *mut [f32; 64]) } {
                gain += step;
                *sample *= gain;
            }
        }
    }

    // ------------------------------------------------------------------- panel

    /// 0 depths, 1 speeds.
    pub fn page(&self) -> Option<usize> {
        let page = self.page.load(Acquire) as usize;
        if unsafe { panel_view.read() } == VIEW { page.checked_sub(1) } else { None }
    }

    /// From the editor.
    pub fn open(&self, page: u32) {
        if page != 0 && unsafe { panel_view.read() } != VIEW {
            unsafe {
                ui_event(super::orbite::PLAIN, 0, KEY, 0, 0);
                ui_event(super::orbite::PLAIN, 1, KEY, 0, 0);
            }
        }
        // Time for the mixer to get there.
        self.since.store(0, Relaxed);
        self.polled.store(now() + 300, Relaxed);
        self.page.store(page.min(2), Release);
    }

    /// HIGH let go: the other page.
    pub fn key(&self, down: bool, key: u32) {
        if key == KEY && !down && self.done.load(Relaxed) == 0 {
            if let Some(page) = self.page() {
                self.page.store(2 - page as u32, Release);
            }
        }
    }

    pub fn turned(&self, page: usize, n: usize, delta: i32) {
        let index = if page == 0 { DEPTH } else { SPEED };
        let Some(lfo) = self.get(NOW, n) else { return };
        let fast = !(-1..=1).contains(&delta);
        let to = lfo[index] as i32 + if fast { delta.clamp(-40, 40) * 2 } else { delta };
        self.set(NOW, n, index, to.clamp(0, MOST[index] as i32) as u32);
        if index == SPEED && lfo[SYNC] != 0 {
            // Turned by hand it goes its own way.
            self.set(NOW, n, SYNC, 0);
        }
    }

    pub fn mute_button(&self, n: usize) {
        if let Some(lfo) = self.get(NOW, n) {
            self.set(NOW, n, IN, 1 - lfo[IN]);
        }
    }

    pub fn lamps(&self) -> u32 {
        (0..COUNT).fold(0, |bits, n| bits | self.get(NOW, n).map_or(0, |l| l[IN]) << n)
    }

    /// Task, every 10 ms: HIGH held, its light, the rings of the page.
    pub unsafe fn step(&self) {
        self.wake();
        let time = now();
        let waiting = (self.polled.load(Relaxed).wrapping_sub(time) as i32) > 0;
        if self.page.load(Relaxed) != 0 && !waiting && unsafe { panel_view.read() } != VIEW {
            self.page.store(0, Release);
        }
        self.held(time, waiting);
        let want = if self.page.load(Relaxed) != 0 { 2 + time / BLINK_MS % 2 + 4 * (1 + time / 100 % 8) } else { 0 };
        let was = self.lit.swap(want, Relaxed);
        if want != was {
            let lit = if want != 0 { want & 1 != 0 } else { unsafe { panel_view.read() == VIEW } };
            unsafe { panel_select_light(u32::from(VIEW), u32::from(lit)) };
        }
        let Some(page) = self.page() else { return };
        for n in 0..COUNT {
            let Some(lfo) = self.get(NOW, n) else { continue };
            let dim = if lfo[IN] != 0 { 16 } else { 1 };
            let seen = self.seen[n].load(Relaxed) & 127;
            let place = if lfo[IN] != 0 { (seen * 8 + 63) / 127 } else { 4 };
            let full = (lfo[DEPTH] * 9).div_ceil(100);
            for at in 0..9u32 {
                let level = if page == 0 { at < full } else { at == place };
                unsafe { ((LIGHTS + 2 * (9 * n + at as usize)) as *mut u8).write_volatile(if level { dim } else { 0 }) };
            }
        }
    }

    fn held(&self, time: u32, waiting: bool) {
        if time < 4000 || waiting || time.wrapping_sub(self.polled.load(Relaxed)) < 20 {
            return;
        }
        self.polled.store(time, Relaxed);
        if unsafe { panel_key(KEY) } != 1 {
            if self.missed.fetch_add(1, Relaxed) != 0 {
                self.since.store(0, Relaxed);
                self.done.store(0, Relaxed);
            }
            return;
        }
        self.missed.store(0, Relaxed);
        let since = self.since.load(Relaxed);
        if since == 0 {
            self.since.store(time, Relaxed);
        } else if self.done.load(Relaxed) == 0 && time.wrapping_sub(since) >= HOLD_MS {
            self.done.store(1, Relaxed);
            // With ORBITE open HIGH is one of its pages.
            if state().is_some_and(|st| st.orbite.page().is_none()) {
                let open = self.page.load(Relaxed) != 0;
                self.page.store(u32::from(!open), Release);
            }
        }
    }

    // ------------------------------------------------------------- card, editor

    /// The values of a set one after the other; nothing if it was never kept.
    pub fn kept(&self, set: usize) -> Option<impl Iterator<Item = u32> + '_> {
        self.get(set, 0)?;
        Some((0..COUNT).flat_map(move |n| self.get(set, n).unwrap_or(first(n))))
    }

    pub fn read(&self, set: usize, mut values: impl Iterator<Item = Option<u32>>) {
        self.wake();
        for n in 0..COUNT {
            let mut lfo = first(n);
            for value in lfo.iter_mut() {
                match values.next() {
                    Some(Some(read)) => *value = read,
                    _ => return,
                }
            }
            self.keep(set, n, lfo);
        }
    }

    pub fn report(&self, out: Out, set: usize) -> Out {
        let set = set.min(NOW);
        let (source, beat) = match self.clock() {
            Some(period) => (self.clock_source.load(Relaxed), (period * 24.0 + 0.5) as u32),
            None => (0, self.beat()),
        };
        let mut out = out.plain(set as u32).plain(u32::from(self.get(set, 0).is_some())).plain(source).wide(beat).plain(self.page.load(Relaxed));
        for n in 0..COUNT {
            for value in self.get(set, n).unwrap_or(first(n)) {
                out = out.plain(value);
            }
            let seen = self.seen[n].load(Relaxed);
            out = out.plain(seen).plain(seen >> 8);
        }
        out
    }
}

unsafe extern "C" fn task(_: *mut u8) {
    let mut runners: [Runner; COUNT] = core::array::from_fn(|n| Runner::new(0x1234_5679u32.wrapping_mul(2 * n as u32 + 1)));
    let mut last = now();
    // EQ needs one more step to come back.
    let (mut before, mut older) = ([0u32; CHANNELS], [0u32; CHANNELS]);
    let mut drawn = [UNDRAWN; CHANNELS];
    loop {
        unsafe { task_delay(STEP_TICKS) };
        let Some(st) = state() else { continue };
        let lfos = &st.lfo;
        let time = now();
        let ms = time.wrapping_sub(last).min(200);
        last = time;
        let m = lfos.sum(&mut runners, ms);
        for (to, offset) in lfos.filters.iter().zip(m.filters) {
            to.store(offset.to_bits(), Relaxed);
        }
        let mut released = false;
        for (rows, want) in lfos.owned.iter().zip(m.rows) {
            released |= rows.swap(want, AcqRel) & !want != 0;
        }
        if released {
            unsafe { mixer_recompute_gains(1) };
        }
        for (lane, rows) in m.rows.into_iter().enumerate() {
            if rows != 0 {
                let c = if lane < 2 { lane } else { lane / 2 + 1 };
                unsafe { move_lane(lane, &m.offsets[c], m.turns[c], rows) };
            }
        }
        for c in 0..CHANNELS {
            let bands = m.bands[c] | before[c] | older[c];
            let (lane, other) = lanes(c);
            for l in [Some(lane), other].into_iter().flatten() {
                for band in (0..BANDS).filter(|band| bands >> band & 1 != 0) {
                    unsafe { lfos.move_eq(l, band, &m.eq[c]) };
                }
            }
        }
        older = before;
        before = m.bands;
        let (mut left, mut right) = (m.level, m.level);
        if m.pan != 0.0 {
            left *= law(BALANCE_LAW, 64.0 + m.pan);
            right *= law(BALANCE_LAW, 63.0 - m.pan);
        }
        lfos.master[0].store((left - 1.0).to_bits(), Relaxed);
        lfos.master[1].store((right - 1.0).to_bits(), Relaxed);
        st.efx.set_moves(&m.effects);
        st.orbite.set_moves(&m.voice);
        lfos.follow(&m, &mut drawn);
    }
}

/// A byte read from a serial port: 1 is MIDI IN.
#[function_entry_hook(uart_read)]
pub unsafe fn lfo_uart(to: *mut u8, port: u32, length: u32, count: *mut u32) {
    let done = hook_continue(to, port, length, count);
    if port == 1 && length == 1 && unsafe { count.read() } == 1 {
        let byte = unsafe { to.read() };
        if byte >= 0xf8 {
            if let Some(st) = state() {
                st.lfo.realtime(byte, 1);
            }
        }
    }
    done
}
