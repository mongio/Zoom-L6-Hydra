//! OCTO in channel 6: the drone synth of the L6max Extended, four light voices
//! in place of the channel's two inputs, before gain, recording and mixer.
//!
//! The audio task calls the block through a pointer in RAM. While OCTO is on the
//! pointer is ours: OCTO writes the converter's words of channel 6, then the
//! stock block runs as ever. Off, the pointer is the stock one and nothing of
//! this runs. Off at every power-on.
//!
//! Its delay stands in the last part of the SDRAM, past everything the stock
//! firmware uses; thade's probes found it still on a real L6 while recording,
//! playing, with every effect and in File Transfer Mode.
//!
//! panel.rs gives it the encoders and MUTE 1-4, keys.rs its keys.
//!
//! When the processor is not enough OCTO gives way: no delay, half the voices,
//! off. Full means that the audio block takes too long, or that the least
//! urgent task has not run for a while.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering::*};

use super::efx::linea;
use super::wire::Out;
use super::{now, state};
use crate::rust::prelude::*;

#[path = "bank.rs"]
pub mod bank;
#[path = "engine.rs"]
mod engine;
#[path = "factory.rs"]
mod factory;
#[path = "guard.rs"]
mod guard;
#[path = "keys.rs"]
mod keys;
#[path = "math.rs"]
pub mod math;
#[path = "panel.rs"]
pub mod panel;

pub use engine::VOICES;
use engine::{Engine, FRAMES, LINE, Parameters};
use guard::Guard;

const BLOCK_POINTER: *mut u32 = 0x2001_5e10 as *mut u32;
const STOCK_BLOCK: u32 = 0x2022_a799;
/// Converter words, i32, 64 a lane: left and right of channel 6.
const LANES: [u32; 2] = [0x2001_0248, 0x2001_0348];
const DELAY_AT: u32 = 0x81f8_0000;
const DELAY_BYTES: usize = 4 * LINE;

const DEMCR: *mut u32 = 0xe000_edfc as *mut u32;
const DWT_CTRL: *mut u32 = 0xe000_1000 as *mut u32;
const DWT_CYCCNT: *mut u32 = 0xe000_1004 as *mut u32;
const DWT_LAR: *mut u32 = 0xe000_1fb0 as *mut u32;

/// The least urgent task not seen for this long, in ms: the processor is full.
const STARVED: u32 = 400;

// The sound: 0-100 each, in the order of the L6max's presets.
const SOUNDS: usize = 20;
const MOD_12: usize = 4;
const MOD_34: usize = 5;
const SHAPE: usize = 6;
const FILTER: usize = 7;
const LFO: usize = 8;
const DRIVE: usize = 9;
const TIME: usize = 10;
const REPEATS: usize = 11;
const ATTACK: usize = 12;
const RELEASE: usize = 13;
const PEAK: usize = 14;
const SWEEP: usize = 15;
/// 0-2, not a share.
const SOURCE: usize = 16;
const DRIFT: usize = 17;
const WIDTH: usize = 18;
const GLIDE: usize = 19;
/// Tenths of a semitone.
const NOTE_LOW: u32 = 240;
const NOTE_HIGH: u32 = 960;

/// Values of `Octo::on`.
const OFF: u32 = 0;
const ON: u32 = 1;
/// Off by itself: the processor was full.
const GAVE_UP: u32 = 2;

/// Owned by the audio task while the pointer is ours. Zeros are its start.
struct Audio {
    engine: Engine,
    out: [[f32; FRAMES]; 2],
    /// 0 = the input, 1 = OCTO.
    mix: f32,
    guard: Guard,
    blocks: u32,
    counted_from: u32,
    last_start: u32,
}

/// Starts as zeros.
pub struct Octo {
    on: AtomicU32,
    /// ORBITE's voice plays through here when OCTO is off.
    lent: AtomicU32,
    /// The pointer is ours.
    placed: AtomicU32,
    /// The block has nothing more to play.
    quiet: AtomicU32,
    /// The delay's memory: 0 to be cleaned, 1 clean, 2 in use.
    delay: AtomicU32,
    /// The sound is not the preset any more.
    changed: AtomicU32,
    keys: keys::Keys,
    bank: bank::Bank,
    panel: panel::Panel,
    sound: [AtomicU32; SOUNDS],
    notes: [AtomicU32; VOICES],
    meter: AtomicU32,
    /// When the least urgent task last ran.
    alive: AtomicU32,
    /// Per mille: all the processor; the audio block, its worst; OCTO alone.
    total: AtomicU32,
    load: AtomicU32,
    worst: AtomicU32,
    own: AtomicU32,
    level: AtomicU32,
    /// Cycles from a block to the next; 2 once it was measured.
    period: AtomicU32,
    timed: AtomicU32,
    audio: UnsafeCell<Audio>,
}

fn cycles() -> u32 {
    unsafe { DWT_CYCCNT.read_volatile() }
}

fn last(index: usize) -> u32 {
    if index == SOURCE { 2 } else { 100 }
}

impl Octo {
    fn value(&self, index: usize) -> u32 {
        self.sound.get(index).map_or(0, |v| v.load(Relaxed))
    }
    fn percent(&self, index: usize) -> f32 {
        self.value(index).min(100) as f32 * 0.01
    }
    fn note(&self, n: usize) -> u32 {
        self.notes.get(n).map_or(NOTE_LOW, |v| v.load(Relaxed))
    }

    /// The sound in its stored order, then the notes.
    pub fn set(&self, index: usize, to: u32) {
        self.changed.store(1, Relaxed);
        match index.checked_sub(SOUNDS) {
            Some(n) => {
                if let Some(cell) = self.notes.get(n) {
                    cell.store(to.clamp(NOTE_LOW, NOTE_HIGH), Relaxed);
                }
            }
            None => {
                if let Some(cell) = self.sound.get(index) {
                    cell.store(to.min(last(index)), Relaxed);
                }
            }
        }
    }

    /// A preset is in the hands, or the hands' sound in a preset.
    fn loaded(&self) {
        self.loaded_as_is();
        self.all_sound();
        self.stale();
    }
    fn loaded_as_is(&self) {
        self.changed.store(0, Relaxed);
    }
    /// The sound is on, or was changed by hand.
    fn played(&self) -> bool {
        self.changed.load(Relaxed) != 0
    }

    fn parameters(&self, level: u32) -> Parameters {
        // Squares and cubes: more room where the ear wants it.
        let cube = |index: usize, top: f32| {
            let x = self.percent(index);
            x * x * x * top
        };
        let mut p = Parameters {
            rate: 48_000.0,
            note: [0.0; VOICES],
            level: [0.0; VOICES],
            modulation: [self.percent(MOD_12), self.percent(MOD_34)],
            source: self.value(SOURCE),
            shape: self.percent(SHAPE),
            cutoff: 1.0 + 8.2 * self.percent(FILTER),
            resonance: self.percent(PEAK),
            sweep: 4.0 * self.percent(SWEEP),
            lfo_hz: 0.02 + 8.0 * self.percent(LFO) * self.percent(LFO),
            drive: self.percent(DRIVE),
            delay_s: 0.02 + 1.2 * self.percent(TIME) * self.percent(TIME),
            delay: self.percent(REPEATS),
            attack_s: 0.003 + cube(ATTACK, 6.0),
            release_s: 0.02 + cube(RELEASE, 8.0),
            drift: self.percent(DRIFT) * self.percent(DRIFT),
            width: self.percent(WIDTH),
            glide_s: cube(GLIDE, 2.0),
        };
        let bend = self.bend();
        for (n, (to, open)) in p.note.iter_mut().zip(p.level.iter_mut()).enumerate() {
            *to = self.note(n) as f32 * 0.1 + bend;
            // The protection keeps voices 1 and 2.
            *open = if level >= 2 && n >= 2 { 0.0 } else { self.percent(n) * self.gate(n) };
        }
        p
    }

    /// Audio: a block over the words of channel 6. False when nothing plays.
    unsafe fn synth(&self, audio: &mut Audio, on: bool, level: u32) -> bool {
        if !on && audio.mix == 0.0 {
            return false;
        }
        // A delay turned down leaves its memory to the task, which cleans it.
        let wanted = level == 0 && self.value(REPEATS) != 0;
        if wanted {
            let _ = self.delay.compare_exchange(1, 2, AcqRel, Acquire);
        } else {
            let _ = self.delay.compare_exchange(2, 0, AcqRel, Acquire);
        }
        let delay = wanted && self.delay.load(Acquire) == 2;
        let lines = delay.then(|| unsafe { &mut *(DELAY_AT as *mut [i16; 2 * LINE]) });
        let [left, right] = &mut audio.out;
        audio.engine.render(&self.parameters(level), lines, left, right);
        // In over 20 ms, out over 20 ms.
        let from = audio.mix;
        let to = if on { (from + 0.0625).min(1.0) } else { (from - 0.0625).max(0.0) };
        let step = (to - from) * (1.0 / FRAMES as f32);
        for (words, sound) in LANES.iter().zip(&audio.out) {
            let words = *words as *mut i32;
            let mut mix = from;
            for (i, x) in sound.iter().enumerate() {
                mix += step;
                unsafe {
                    let word = words.add(i);
                    let input = if to == 1.0 && step == 0.0 { 0.0 } else { word.read() as f32 * (1.0 - mix) };
                    word.write((input + x * mix * 2_147_483_648.0) as i32);
                }
            }
        }
        audio.mix = to;
        true
    }

    /// Audio, after the block: how long it took, and what must give way.
    fn measure(&self, audio: &mut Audio, start: u32, middle: u32, end: u32, sounds: bool) {
        audio.blocks += 1;
        if audio.blocks >= 256 {
            let period = start.wrapping_sub(audio.counted_from) / 256;
            // The first count starts from nowhere.
            if self.timed.load(Relaxed) != 0 {
                let best = self.period.load(Relaxed);
                if best == 0 || period < best {
                    self.period.store(period, Relaxed);
                }
                self.timed.store(2, Relaxed);
            } else {
                self.timed.store(1, Relaxed);
            }
            audio.counted_from = start;
            audio.blocks = 0;
        }
        let gap = start.wrapping_sub(audio.last_start);
        audio.last_start = start;
        let period = self.period.load(Relaxed) / 100;
        if period < 1000 {
            return;
        }
        let share = |cycles: u32| cycles.min(20_000_000) * 10 / period;
        let load = share(end.wrapping_sub(start));
        // A block that came late: the ones before it lasted too long. (A longer
        // silence is the audio stopping.)
        let late = gap > period * 150 && gap < period * 1000;
        let starved = sounds && now().wrapping_sub(self.alive.load(Relaxed)) > STARVED;
        let felt = if late || starved { load.max(1000) } else { load };
        let own = share(middle.wrapping_sub(start));
        let _ = audio.guard.step(guard::Block {
            load: felt,
            own: if sounds { own.max(1) } else { 0 },
            effect: false,
            paused: false,
            changed: false,
        });
        self.level.store(audio.guard.level, Relaxed);
        self.load.store(audio.guard.average(), Relaxed);
        let old = self.own.load(Relaxed);
        self.own.store((old * 15 + own * 16 + 8) / 16, Relaxed);
        self.worst.fetch_max(load, Relaxed);
    }

    /// Task: on or off, as the editor asks.
    pub unsafe fn turn(&self, on: bool) {
        if !on {
            self.on.store(OFF, Release);
            return;
        }
        self.wake();
        if !unsafe { self.prepare() } {
            return;
        }
        self.set_mine(true);
        self.let_go(true);
        self.worst.store(0, Relaxed);
        self.alive.store(now(), Relaxed);
        self.quiet.store(0, Release);
        self.on.store(ON, Release);
    }

    /// Task: ORBITE's voice wants channel 6, or not any more.
    pub unsafe fn lend(&self, wanted: bool) {
        if !wanted {
            self.lent.store(0, Release);
        } else if self.lent.load(Relaxed) == 0 && unsafe { self.prepare() } {
            self.alive.store(now(), Relaxed);
            self.quiet.store(0, Release);
            self.lent.store(1, Release);
        }
    }

    /// The meter runs and the block starts from nothing.
    unsafe fn prepare(&self) -> bool {
        if self.meter.load(Relaxed) == 0 {
            unsafe {
                DEMCR.write_volatile(DEMCR.read_volatile() | 1 << 24);
                DWT_LAR.write_volatile(0xc5ac_ce55);
                DWT_CTRL.write_volatile(DWT_CTRL.read_volatile() | 1);
                if spawn_task(meter, c"L6Meter", 256, core::ptr::null_mut(), 1).is_err() {
                    return false;
                }
            }
            self.meter.store(1, Relaxed);
        }
        if self.placed.load(Acquire) == 0 {
            // Nobody else has it: from the start, but for the measures.
            let audio = self.audio.get();
            unsafe { core::ptr::write_bytes(audio as *mut u8, 0, core::mem::size_of::<Audio>()) };
            self.timed.store(0, Relaxed);
            self.level.store(0, Relaxed);
        }
        true
    }

    /// Task, every 10 ms.
    pub unsafe fn step(&self) {
        unsafe {
            self.bank_step();
            panel::step();
        }
        let on = self.on.load(Acquire) == ON;
        if on && self.level.load(Relaxed) >= guard::OFF {
            self.on.store(GAVE_UP, Release);
        }
        let lent = self.lent.load(Acquire) != 0;
        if !on && !lent && self.placed.load(Relaxed) == 0 {
            return;
        }
        if self.delay.load(Acquire) == 0 {
            unsafe { core::ptr::write_bytes(DELAY_AT as *mut u8, 0, DELAY_BYTES) };
            let _ = self.delay.compare_exchange(0, 1, AcqRel, Acquire);
        }
        let now_there = unsafe { BLOCK_POINTER.read_volatile() };
        let ours = octo_block as *const () as usize as u32 | 1;
        if on || lent {
            // Also when the stock audio was set up again.
            if now_there == STOCK_BLOCK {
                self.placed.store(1, Release);
                unsafe { BLOCK_POINTER.write_volatile(ours) };
            }
        } else if self.quiet.load(Acquire) != 0 || now_there != ours {
            if now_there == ours {
                unsafe { BLOCK_POINTER.write_volatile(STOCK_BLOCK) };
            }
            // The one before was heard to the end by the next step.
            self.placed.store(0, Release);
            let _ = self.delay.compare_exchange(2, 0, AcqRel, Acquire);
            self.total.store(0, Relaxed);
        }
    }

    pub fn is_on(&self) -> bool {
        self.on.load(Acquire) == ON
    }
    /// 0 off, 1 on, 2 off by itself; and per mille of processor.
    pub fn power(&self) -> u32 {
        self.on.load(Relaxed)
    }
    pub fn total(&self) -> u32 {
        self.total.load(Relaxed)
    }
    /// The voice has a level.
    pub fn has(&self, voice: usize) -> bool {
        self.value(voice) != 0
    }

    pub fn report(&self, out: Out) -> Out {
        let mut out = out
            .plain(self.on.load(Relaxed))
            .plain(self.level.load(Relaxed))
            .wide(self.total.load(Relaxed))
            .wide(self.load.load(Relaxed))
            .wide(self.worst.load(Relaxed))
            .wide(self.own.load(Relaxed) / 16)
            .plain(self.bank.current.load(Relaxed));
        for index in 0..SOUNDS {
            out = out.plain(self.value(index));
        }
        for n in 0..VOICES {
            out = out.wide(self.note(n));
        }
        out = out
            .plain(u32::from(self.mine()) | u32::from(self.hold()) << 1 | self.changed.load(Relaxed) << 2)
            .plain(self.page().map_or(0, |page| page as u32 + 1))
            .plain(self.sounding())
            .plain(self.panel.hot.load(Relaxed))
            .plain(self.panel.turns.load(Relaxed))
            .plain(self.bank_here())
            .plain(self.bank.current.load(Relaxed) >> 8)
            .plain(self.channel())
            .plain(self.bank.serial.load(Relaxed));
        for letter in self.name() {
            out = out.plain(u32::from(letter));
        }
        out
    }
}

/// The audio block, in place of the stock one.
unsafe extern "C" fn octo_block() {
    let stock: unsafe extern "C" fn() = unsafe { core::mem::transmute(STOCK_BLOCK as usize) };
    let Some(st) = state() else { return unsafe { stock() } };
    let o = &st.octo;
    let audio = unsafe { &mut *o.audio.get() };
    let start = cycles();
    let level = audio.guard.level;
    // Not before the blocks were timed: nothing would protect the mixer.
    let on = o.on.load(Acquire) == ON && o.timed.load(Relaxed) == 2 && level < guard::OFF;
    let mut sounds = unsafe { o.synth(audio, on, level) };
    if o.on.load(Acquire) == ON {
        unsafe { st.orbite.hush() };
    } else if o.timed.load(Relaxed) == 2 {
        sounds |= unsafe { st.orbite.sing(LANES.map(|l| l as *mut i32), level) };
    }
    let middle = cycles();
    unsafe { stock() };
    let end = cycles();
    o.measure(audio, start, middle, end, sounds);
    if !sounds && o.on.load(Acquire) != ON && o.lent.load(Acquire) == 0 {
        o.quiet.store(1, Release);
    }
}

/// The least urgent task: that it runs says there is time left; how much of
/// it, once in a while, how full the processor is.
unsafe extern "C" fn meter(_: *mut u8) {
    /// Cycles between two looks when nobody came in between.
    const ALONE: u32 = 150;
    const EVERY: u32 = 50;
    let mut turns = 0u32;
    loop {
        unsafe { task_delay(10) };
        let Some(st) = state() else { continue };
        let o = &st.octo;
        let time = now();
        o.alive.store(time, Relaxed);
        turns = turns.wrapping_add(1);
        if o.placed.load(Relaxed) == 0 || !turns.is_multiple_of(EVERY) {
            continue;
        }
        let first = cycles();
        let (mut before, mut free) = (first, 0u32);
        while now().wrapping_sub(time) < 40 {
            for _ in 0..64 {
                let here = cycles();
                let way = here.wrapping_sub(before);
                before = here;
                if way < ALONE {
                    free += way;
                }
            }
        }
        let all = before.wrapping_sub(first) / 1000;
        o.alive.store(now(), Relaxed);
        if all != 0 {
            o.total.store(1000u32.saturating_sub(free / all), Relaxed);
        }
    }
}
