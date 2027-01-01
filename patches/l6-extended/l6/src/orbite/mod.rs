//! ORBITE on the L6: six turns, one for each encoder (engine.rs is the idea).
//!
//! LOW held opens it: PAN, EFX, AUX 1, AUX 2, HIGH, MID and LOW are its pages,
//! the rings are the turns themselves. MUTE stops a turn being heard, held it
//! keeps it still. TAP brings all to the top, PLAY/STOP and the scenes' buttons
//! are its own. LEVEL gives everything back to the mixer, and it goes on.
//!
//! Its notes are played by OCTO if it is on, else by a voice of its own
//! (voice.rs), heard in channel 6 together with what comes in there. AUX 1
//! pressed again is the voice's page.
//!
//! The turns run with the audio. What they do to a channel is done there, on the
//! mixer's input planes; notes for MIDI OUT and pads wait for the task.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::*};

use super::octo::{self, math};
use super::pads::PADS;
use super::wire::Out;
use super::{filter, now, pads, state, table};
use crate::rust::prelude::*;

#[path = "engine.rs"]
mod engine;
#[path = "voice.rs"]
mod voice;
pub use voice::KNOBS;
use voice::{LIGHT, TAIL, Voices};
use engine::{Burst, DOES, GATE, HITS, LENGTH, LIMITS, NOTE, ON, Orbit, PAD, PULL, SCALES, SPEED, SWEEP, THROW, Turns, VALUE, VALUES, pitch, seconds};

pub const ORBITS: usize = 6;
pub const SKIES: usize = 3;
const FRAMES: usize = 64;
const BLOCK: f32 = FRAMES as f32 / 48_000.0;

/// PAN, EFX, AUX 1, AUX 2, HIGH, MID, LOW: their views, and the value of each.
const VIEWS: [u8; 7] = [7, 6, 4, 5, 0, 2, 3];
const PAGES: [usize; 7] = [SPEED, DOES, VALUE, LENGTH, HITS, engine::LUCK, PULL];
const VIEW_LEVEL: u8 = 8;
/// The voice's page, over the one of AUX 1.
const VOICE: usize = PAGES.len();
const VIEW_VOICE: u8 = 4;
const BLINK_MS: u32 = 250;
/// Of the three skies: glass, wood, a bowed gong.
const FIRST_VOICE: [[u32; KNOBS]; SKIES] = [[52, 10, 64, 64, 110, 12], [8, 4, 56, 70, 90, 0], [118, 120, 84, 50, 127, 40]];
const KEY_VIEW: u32 = 12;
const KEY_LOW: u32 = 15;
const KEY_PAN: u32 = 19;
const KEY_SCENES: u32 = 27;
const KEY_PLAY: u32 = 32;
const HOLD_MS: u32 = 700;
/// A MUTE down longer than this is a hand on the reel.
const HAND_MS: u32 = 300;
const FLASH_MS: u32 = 70;
/// Of the panel's lights: 9 a ring, two bytes each, 16 the brightest.
const LIGHTS: usize = 0x8051_639c + 2 * 48;
/// A `ui_event` of ours, which is not to be looked at here.
pub const PLAIN: u32 = 0x100;

/// OCTO and MIDI OUT, a bit each.
const TO_OCTO: u32 = 1;
const TO_MIDI: u32 = 2;
/// Scale, where the notes go, MIDI channel (0 = one for each turn), tonic.
pub const WAYS: usize = 4;
const FIRST_WAYS: [u32; WAYS] = [0, TO_OCTO | TO_MIDI, 1, 9];
const WAY_LIMITS: [(u32, u32); WAYS] = [(0, SCALES.len() as u32 - 1), (0, 3), (0, 16), (0, 11)];

/// Its values, then where it starts, in hundredths of a turn.
const FIRST: [[(Orbit, u32); ORBITS]; SKIES] = [
    [
        ([25, 0, 10, 70, 1, 0, 0, 1], 86),
        ([20, 0, 26, 62, 2, 0, 0, 1], 40),
        ([28, 0, 42, 48, 1, 20, 0, 1], 55),
        ([22, 1, 0, 40, 3, 10, 0, 1], 10),
        ([15, 2, 70, 78, 1, 0, 0, 1], 80),
        ([12, 4, 80, 66, 1, 0, 0, 1], 30),
    ],
    [
        ([40, 0, 6, 40, 1, 0, 35, 1], 10),
        ([39, 0, 16, 36, 1, 0, 35, 1], 30),
        ([39, 0, 30, 30, 1, 0, 35, 1], 50),
        ([40, 0, 46, 30, 1, 0, 35, 1], 70),
        ([40, 1, 32, 25, 2, 30, 25, 1], 90),
        ([38, 0, 58, 60, 1, 0, 35, 1], 60),
    ],
    [
        ([8, 2, 90, 95, 2, 0, -30, 1], 90),
        ([-14, 3, 80, 85, 3, 30, -30, 1], 20),
        ([18, 0, 2, 100, 1, 0, -40, 1], 60),
        ([53, 1, 96, 12, 1, 85, 0, 1], 40),
        ([5, 2, 90, 100, 3, 0, -30, 1], 70),
        ([34, 0, 60, 20, 5, 70, 0, 1], 10),
    ],
];

/// A note that sounds: its voice of OCTO + 1, its MIDI note + 1, seconds left.
#[derive(Clone, Copy)]
struct Sounding {
    voice: u32,
    midi: u32,
    left: f32,
}

/// The audio's alone. Zeros are its start.
struct Audio {
    turns: Turns<ORBITS>,
    bursts: [Burst; ORBITS],
    /// How closed the gate of a channel is, 0 = as without.
    shut: [f32; ORBITS],
    sounding: [Sounding; ORBITS],
    sky: u32,
    was: [i32; ORBITS],
    /// Nothing to do and nothing left to hear.
    idle: bool,
}

/// The audio's alone, before the mixer.
struct Sound {
    voices: Voices<ORBITS>,
    out: [[f32; FRAMES]; 2],
}

const QUEUE: usize = 32;

/// Starts as zeros; `wake` puts the first values.
pub struct Orbite {
    awake: AtomicU32,
    playing: AtomicU32,
    open: AtomicU32,
    sky: AtomicU32,
    values: [[[AtomicI32; VALUES]; ORBITS]; SKIES],
    ways: [AtomicU32; WAYS],
    /// A hand on the mixer, on the page: a bit for each turn.
    held: AtomicU32,
    held_there: AtomicU32,
    heard: AtomicU32,
    together: AtomicU32,
    /// Moved by hand, in 1/8192 of a turn.
    moved: [AtomicI32; ORBITS],
    /// Where each is, 14 bits; when it last passed a mark.
    at: [AtomicU32; ORBITS],
    passed: [AtomicU32; ORBITS],
    /// Notes and pads for the task: kind, turn, number.
    queue: [AtomicU32; QUEUE],
    put: AtomicU32,
    taken: AtomicU32,
    /// The channels it acts on: closed, swept (place + 1), thrown.
    pub sweeps: [AtomicU32; ORBITS],
    throw_ready: AtomicU32,
    thrown: UnsafeCell<[f32; FRAMES]>,
    audio: UnsafeCell<Audio>,
    /// The voice: its values in each sky, what the LFOs add, notes on their way
    /// (pitch, length, 1 over all), turns to be hushed.
    voice: [[AtomicU32; KNOBS]; SKIES],
    voice_moves: [AtomicI32; KNOBS],
    struck: [AtomicU32; ORBITS],
    damped: AtomicU32,
    sounds: AtomicU32,
    voices: UnsafeCell<Sound>,
    /// AUX 1 is the voice's page; the button's light.
    voice_page: AtomicU32,
    lit: AtomicU32,
    // The task's.
    pad_until: [AtomicU32; PADS],
    asked: AtomicU32,
    polled: AtomicU32,
    since: AtomicU32,
    missed: AtomicU32,
    done: AtomicU32,
    /// When a MUTE went down, 0 = up; its number + 1.
    down: [AtomicU32; ORBITS],
    slow: [AtomicI32; ORBITS],
    hot: AtomicU32,
    turned: AtomicU32,
}

const OFF: u32 = 0;
const NOTE_ON: u32 = 1;
const PAD_ON: u32 = 2;

fn view() -> u8 {
    unsafe { panel_view.read() }
}

impl Orbite {
    pub fn wake(&self) {
        if self.awake.load(Acquire) != 0 {
            return;
        }
        for (values, first) in self.values.iter().zip(&FIRST) {
            for (values, (first, _)) in values.iter().zip(first) {
                for (to, from) in values.iter().zip(first) {
                    to.store(*from, Relaxed);
                }
            }
        }
        for (values, first) in self.voice.iter().zip(&FIRST_VOICE) {
            for (to, from) in values.iter().zip(first) {
                to.store(*from, Relaxed);
            }
        }
        for (to, from) in self.ways.iter().zip(FIRST_WAYS) {
            to.store(from, Relaxed);
        }
        let audio = unsafe { &mut *self.audio.get() };
        audio.sky = u32::MAX;
        self.awake.store(1, Release);
    }

    fn sky(&self) -> usize {
        (self.sky.load(Relaxed) as usize).min(SKIES - 1)
    }

    fn value(&self, orbit: usize, index: usize) -> i32 {
        self.values.get(self.sky()).and_then(|s| s.get(orbit)).and_then(|o| o.get(index)).map_or(0, |v| v.load(Relaxed))
    }

    fn now_all(&self) -> [Orbit; ORBITS] {
        core::array::from_fn(|n| core::array::from_fn(|index| self.value(n, index)))
    }

    fn keep(&self, sky: usize, orbit: usize, index: usize, to: i32) {
        let (Some(cell), Some((low, high))) =
            (self.values.get(sky).and_then(|s| s.get(orbit)).and_then(|o| o.get(index)), LIMITS.get(index))
        else {
            return;
        };
        cell.store(to.clamp(*low, *high), Relaxed);
    }

    pub fn set(&self, orbit: usize, index: usize, to: i32) {
        self.keep(self.sky(), orbit, index, to);
        table::changed();
    }

    /// As the page writes it.
    pub fn set_plain(&self, orbit: usize, index: usize, to: i32) {
        self.set(orbit, index, to - if matches!(index, SPEED | PULL) { 64 } else { 0 });
    }

    fn way(&self, n: usize) -> u32 {
        self.ways.get(n).map_or(0, |w| w.load(Relaxed))
    }

    fn keep_way(&self, n: usize, to: u32) {
        if let (Some(way), Some((low, high))) = (self.ways.get(n), WAY_LIMITS.get(n)) {
            way.store(to.clamp(*low, *high), Relaxed);
        }
    }

    pub fn set_way(&self, n: usize, to: u32) {
        self.keep_way(n, to);
        table::changed();
    }

    fn knob(&self, index: usize) -> u32 {
        self.voice.get(self.sky()).and_then(|v| v.get(index)).map_or(0, |v| v.load(Relaxed))
    }

    /// With what the LFOs add.
    fn knob_now(&self, index: usize) -> u32 {
        let by = self.voice_moves.get(index).map_or(0, |m| m.load(Relaxed));
        (self.knob(index) as i32 + by).clamp(0, 127) as u32
    }

    pub fn set_voice(&self, index: usize, to: u32) {
        if let Some(cell) = self.voice.get(self.sky()).and_then(|v| v.get(index)) {
            cell.store(to.min(127), Relaxed);
            table::changed();
        }
    }

    /// From the LFOs, every step.
    pub fn set_moves(&self, moves: &[f32; KNOBS]) {
        for (cell, by) in self.voice_moves.iter().zip(moves) {
            cell.store(*by as i32, Relaxed);
        }
    }

    pub fn go_sky(&self, sky: usize) {
        if sky < SKIES && sky != self.sky() {
            self.sky.store(sky as u32, Release);
            table::changed();
        }
    }

    pub fn playing(&self) -> bool {
        self.playing.load(Acquire) != 0
    }

    pub fn play(&self, on: bool) {
        self.asked.store(0, Relaxed);
        self.playing.store(u32::from(on), Release);
    }

    pub fn all_together(&self) {
        self.together.store(1, Release);
    }

    /// From the page: a finger on a turn, and how far it goes with it.
    pub fn hand(&self, orbit: usize, down: bool) {
        if orbit < ORBITS {
            if down {
                self.held_there.fetch_or(1 << orbit, Relaxed);
            } else {
                self.held_there.fetch_and(!(1 << orbit), Relaxed);
            }
            self.heard.store(now().max(1), Relaxed);
        }
    }

    pub fn shift(&self, orbit: usize, by: i32) {
        if let Some(moved) = self.moved.get(orbit) {
            moved.fetch_add(by, Relaxed);
            self.heard.store(now().max(1), Relaxed);
        }
    }

    // ------------------------------------------------------------------- audio

    /// Over the words of channel 6, before the stock block. False if silent.
    pub unsafe fn sing(&self, words: [*mut i32; 2], level: u32) -> bool {
        if self.awake.load(Acquire) == 0 {
            return false;
        }
        let sound = unsafe { &mut *self.voices.get() };
        let voices = &mut sound.voices;
        let damped = self.damped.swap(0, AcqRel);
        for n in 0..ORBITS {
            if damped >> n & 1 != 0 {
                voices.damp(n);
            }
            let struck = self.struck.get(n).map_or(0, |s| s.swap(0, AcqRel));
            if struck != 0 {
                voices.strike(n, struck & 0x7ff, seconds((struck >> 11 & 0x7f) as i32), 1.0);
            }
        }
        // When the processor is full: fewer resonators, then none.
        let parts = match level {
            0 => 12,
            1 => 6,
            2 => 4,
            _ => {
                voices.stop();
                0
            }
        };
        let knobs = core::array::from_fn(|n| self.knob_now(n) as f32 * (1.0 / 127.0));
        let held = self.held.load(Relaxed) | self.held_there.load(Relaxed);
        let [left, right] = &mut sound.out;
        let sounds = voices.render(&knobs, held, parts, left, right);
        if sounds {
            for (words, sound) in words.into_iter().zip(&sound.out) {
                for (i, x) in sound.iter().enumerate() {
                    unsafe {
                        let word = words.add(i);
                        word.write(word.read().saturating_add((x * 2_147_483_648.0) as i32));
                    }
                }
            }
        }
        self.sounds.store(u32::from(sounds), Relaxed);
        sounds
    }

    /// OCTO has the notes now.
    pub unsafe fn hush(&self) {
        if self.sounds.swap(0, Relaxed) != 0 {
            unsafe { (*self.voices.get()).voices.stop() };
        }
    }

    /// A note for the voice.
    fn strike(&self, orbit: usize, a: &Orbit, tenths: u32) {
        if let Some(cell) = self.struck.get(orbit) {
            cell.store(tenths & 0x7ff | (a[LENGTH] as u32 & 0x7f) << 11 | 1 << 31, Release);
        }
    }

    fn push(&self, kind: u32, orbit: usize, number: u32) {
        let put = self.put.load(Relaxed);
        if put.wrapping_sub(self.taken.load(Acquire)) >= QUEUE as u32 {
            return;
        }
        if let Some(cell) = self.queue.get(put as usize % QUEUE) {
            cell.store(kind << 16 | (orbit as u32) << 8 | number & 0xff, Relaxed);
            self.put.store(put.wrapping_add(1), Release);
        }
    }

    fn end_note(&self, octo: &octo::Octo, orbit: usize, note: &mut Sounding) {
        if note.voice != 0 {
            octo.drive(note.voice as usize - 1, false);
        }
        if note.midi != 0 {
            self.push(OFF, orbit, note.midi - 1);
        }
        *note = Sounding { voice: 0, midi: 0, left: 0.0 };
    }

    fn fire(&self, octo: &octo::Octo, audio: &mut Audio, orbit: usize, a: &Orbit, value: i32) {
        if let Some(passed) = self.passed.get(orbit) {
            passed.store(now().max(1), Relaxed);
        }
        let length = seconds(a[LENGTH]);
        match a[DOES] as u32 {
            NOTE => {
                let tenths = pitch(self.way(0), self.way(3), value);
                let to = self.way(1);
                let Some(mut mine) = audio.sounding.get(orbit).copied() else { return };
                self.end_note(octo, orbit, &mut mine);
                if to & TO_OCTO != 0 && octo.is_on() {
                    // The voice of its number if free, another one, the one that
                    // has the least to go.
                    let left = |voice: usize| {
                        audio.sounding.iter().filter(|s| s.voice == voice as u32 + 1 && s.left > 0.0).fold(0.0, |l: f32, s| l.max(s.left))
                    };
                    let mut best = None;
                    for n in 0..octo::VOICES {
                        let voice = (orbit + n) % octo::VOICES;
                        if octo.has(voice) && best.is_none_or(|(_, least)| left(voice) < least) {
                            best = Some((voice, left(voice)));
                        }
                    }
                    if let Some((voice, _)) = best {
                        for other in audio.sounding.iter_mut().filter(|s| s.voice == voice as u32 + 1) {
                            other.voice = 0;
                        }
                        octo.drive_to(voice, tenths);
                        mine.voice = voice as u32 + 1;
                    }
                }
                if to & TO_OCTO != 0 && !octo.is_on() {
                    self.strike(orbit, a, tenths);
                }
                if to & TO_MIDI != 0 {
                    let note = (tenths + 5) / 10;
                    self.push(NOTE_ON, orbit, note);
                    mine.midi = note + 1;
                }
                mine.left = length;
                if let Some(to) = audio.sounding.get_mut(orbit) {
                    *to = mine;
                }
            }
            PAD => self.push(PAD_ON, orbit, value as u32 >> 5),
            _ => {
                if let Some(burst) = audio.bursts.get_mut(orbit) {
                    burst.start(length, value as f32 * (1.0 / 127.0));
                }
            }
        }
    }

    /// Before the filters: the turns go on.
    pub unsafe fn block(&self, octo: &octo::Octo) {
        if self.awake.load(Acquire) == 0 {
            return;
        }
        let audio = unsafe { &mut *self.audio.get() };
        let playing = self.playing();
        if audio.idle && !playing && self.open.load(Relaxed) == 0 && self.heard.load(Relaxed) == 0 {
            return;
        }
        audio.idle = false;
        let orbits = self.now_all();
        let sky = self.sky() as u32;
        if audio.sky != sky {
            // Another sky starts from its own places.
            if let Some(first) = FIRST.get(sky as usize) {
                for (at, (_, start)) in audio.turns.at.iter_mut().zip(first) {
                    *at = *start as f32 * 0.01;
                }
            }
            audio.sky = sky;
        }
        let mut hits = [(0usize, 0i32); 4 * ORBITS];
        let mut count = 0;
        let mut fire = |n: usize, value: i32| {
            if let Some(hit) = hits.get_mut(count) {
                *hit = (n, value);
                count += 1;
            }
        };
        for (n, moved) in self.moved.iter().enumerate() {
            let by = moved.swap(0, Relaxed);
            if by != 0 {
                audio.turns.shift(&orbits, n, by.clamp(-8000, 8000) as f32 * (1.0 / 8192.0), &mut fire);
            }
        }
        if self.together.swap(0, AcqRel) != 0 {
            if playing {
                audio.turns.together(&orbits, &mut fire);
            } else {
                audio.turns.at = [0.0; ORBITS];
            }
        }
        if playing {
            audio.turns.go(&orbits, self.held.load(Relaxed) | self.held_there.load(Relaxed), BLOCK, &mut fire);
        }
        for (n, value) in hits.into_iter().take(count) {
            if let Some(a) = orbits.get(n) {
                self.fire(octo, audio, n, a, value);
            }
        }
        for (at, to) in audio.turns.at.iter().zip(&self.at) {
            to.store((at * 16_384.0) as u32 & 0x3fff, Relaxed);
        }
        // Notes to their end; a turn put out or that does something else is hushed.
        for (n, a) in orbits.iter().enumerate() {
            let (Some(note), Some(was), Some(burst)) = (audio.sounding.get_mut(n), audio.was.get_mut(n), audio.bursts.get_mut(n)) else { continue };
            let does = if a[ON] != 0 { a[DOES] } else { -1 };
            let hushed = *was != does;
            *was = does;
            if hushed {
                burst.stop();
                self.damped.fetch_or(1 << n, Release);
            }
            if note.left > 0.0 {
                note.left -= BLOCK;
                if note.left <= 0.0 || hushed {
                    self.end_note(octo, n, note);
                }
            }
            // The filter of a swept channel: from its place down to nothing.
            let place = if playing && does == SWEEP as i32 { 1 + (burst.rest() * a[VALUE] as f32 * 0.5) as u32 } else { 0 };
            if let Some(sweep) = self.sweeps.get(n) {
                sweep.store(place, Relaxed);
            }
        }
    }

    /// After the filters: gates and throws, on the channels' planes.
    pub unsafe fn channels(&self) {
        if self.awake.load(Acquire) == 0 {
            return;
        }
        let audio = unsafe { &mut *self.audio.get() };
        if audio.idle {
            return;
        }
        let playing = self.playing();
        let mut busy = playing || audio.sounding.iter().any(|s| s.left > 0.0);
        let thrown = unsafe { &mut *self.thrown.get() };
        let mut any = false;
        for n in 0..ORBITS {
            let (Some(burst), Some(shut), Some(does)) = (audio.bursts.get_mut(n), audio.shut.get_mut(n), audio.was.get(n)) else { continue };
            let gate = playing && *does == GATE as i32;
            let (was, to) = burst.go(BLOCK);
            let shut_was = *shut;
            *shut = if gate { (shut_was + 0.04).min(1.0) } else { (shut_was - 0.04).max(0.0) };
            busy |= *shut > 0.0 || to > 0.0;
            let sides: &[usize] = match n {
                0 => &[0],
                1 => &[1],
                2 => &[2, 3],
                3 => &[4, 5],
                4 => &[6, 7],
                _ => &[8, 9],
            };
            let planes = filter::PLANES as *mut [f32; FRAMES];
            if shut_was > 0.0 || *shut > 0.0 {
                let from = 1.0 - shut_was * (1.0 - if gate { was } else { 0.0 });
                let end = 1.0 - *shut * (1.0 - if gate { to } else { 0.0 });
                let step = (end - from) * (1.0 / FRAMES as f32);
                for side in sides {
                    let mut gain = from;
                    for sample in unsafe { &mut *planes.add(*side) } {
                        gain += step;
                        *sample *= gain;
                    }
                }
            }
            if *does == THROW as i32 && (was > 0.0 || to > 0.0) {
                if !any {
                    *thrown = [0.0; FRAMES];
                    any = true;
                }
                // Mono bus: half of left plus right.
                let share = if sides.len() == 1 { 1.0 } else { 0.5 };
                let step = (to - was) * share * (1.0 / FRAMES as f32);
                for side in sides {
                    let mut gain = was * share;
                    for (sample, to) in unsafe { &*planes.add(*side) }.iter().zip(thrown.iter_mut()) {
                        gain += step;
                        *to += *sample * gain;
                    }
                }
            }
        }
        if any {
            self.throw_ready.store(1, Release);
        }
        audio.idle = !busy;
    }

    /// Into the mixer's EFX bus, right before the effect takes it.
    pub unsafe fn into_effect(&self) {
        const BUS: usize = 0x2001_0a48 + 0x29b8;
        if self.throw_ready.swap(0, AcqRel) != 0 {
            let bus = unsafe { &mut *(BUS as *mut [f32; FRAMES]) };
            for (to, from) in bus.iter_mut().zip(unsafe { &*self.thrown.get() }) {
                *to += *from;
            }
        }
    }

    // -------------------------------------------------------------------- task

    /// Every 10 ms.
    pub unsafe fn step(&self) {
        self.wake();
        let Some(st) = state() else { return };
        let time = now();
        unsafe {
            self.keys(time);
            self.play_queue(time);
        }
        if self.held_there.load(Relaxed) != 0 && time.wrapping_sub(self.heard.load(Relaxed)) > 1500 {
            self.held_there.store(0, Relaxed);
        }
        if self.heard.load(Relaxed) != 0 && time.wrapping_sub(self.heard.load(Relaxed)) > 3000 {
            self.heard.store(0, Relaxed);
        }
        // OCTO's voices wait for the notes; its own voice has channel 6 ready from
        // when the page opens.
        if self.playing() && self.asked.swap(1, Relaxed) == 0 && st.octo.is_on() && self.way(1) & TO_OCTO != 0 {
            st.octo.set_hold(false);
        }
        let wanted = self.playing() || self.open.load(Relaxed) != 0 || self.sounds.load(Relaxed) != 0;
        unsafe { st.octo.lend(wanted && self.way(1) & TO_OCTO != 0) };
        self.blink(time);
        if self.open.load(Relaxed) != 0 && self.page().is_some() {
            self.draw(time);
        }
    }

    unsafe fn play_queue(&self, time: u32) {
        let channel = |orbit: u32| match self.way(2) {
            0 => orbit,
            to => to - 1,
        };
        let mut pads_on = 0u32;
        let mut lengths = [0u32; PADS];
        loop {
            let taken = self.taken.load(Relaxed);
            if taken == self.put.load(Acquire) {
                break;
            }
            let what = self.queue.get(taken as usize % QUEUE).map_or(0, |q| q.load(Relaxed));
            self.taken.store(taken.wrapping_add(1), Release);
            let (kind, orbit, number) = (what >> 16, what >> 8 & 0xff, what & 0xff);
            match kind {
                PAD_ON => {
                    let pad = (number as usize).min(PADS - 1);
                    pads_on |= 1 << pad;
                    lengths[pad] = (seconds(self.value(orbit as usize, LENGTH)) * 1000.0) as u32;
                }
                _ => {
                    let status = if kind == NOTE_ON { 0x90 } else { 0x80 };
                    let bytes = [(status | channel(orbit) & 15) as u8, number as u8 & 0x7f, if kind == NOTE_ON { 100 } else { 64 }];
                    unsafe { din_send(bytes.as_ptr(), 3, 1 | PLAIN) };
                }
            }
        }
        let Some(st) = state() else { return };
        for (pad, until) in self.pad_until.iter().enumerate() {
            if pads_on >> pad & 1 != 0 {
                until.store((time + lengths[pad]).max(1), Relaxed);
                unsafe { sound_pad_play(pad as u32) };
            } else {
                let end = until.load(Relaxed);
                if end != 0 && time.wrapping_sub(end) as i32 >= 0 {
                    until.store(0, Relaxed);
                    if pads::running(pad) {
                        unsafe { st.pads.stop(pad as u32) };
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------- panel

    /// The page of the lit button, if it is open.
    pub fn page(&self) -> Option<usize> {
        if self.open.load(Acquire) == 0 {
            return None;
        }
        let here = view();
        if here == VIEW_VOICE && self.voice_page.load(Relaxed) != 0 { Some(VOICE) } else { VIEWS.iter().position(|v| *v == here) }
    }

    pub fn open(&self, on: bool) {
        if on && self.open.load(Relaxed) == 0 {
            self.voice_page.store(0, Relaxed);
            self.open.store(1, Release);
            self.press(KEY_PAN);
        } else if !on {
            self.open.store(0, Release);
            self.held.store(0, Relaxed);
        }
    }

    /// From the page: as if the button of one of the pages were pressed.
    pub fn press_page(&self, page: usize) {
        let view = if page == VOICE + 1 { Some(&VIEW_VOICE) } else { VIEWS.get(page) };
        if let Some(view) = view {
            self.voice_page.store(u32::from(page == VOICE + 1), Relaxed);
            self.open.store(1, Release);
            self.press(KEY_VIEW + u32::from(*view));
        }
    }

    /// From the page: back to the mixer, at LEVEL.
    pub fn leave(&self) {
        if self.open.load(Relaxed) != 0 {
            self.open(false);
            self.press(KEY_VIEW + u32::from(VIEW_LEVEL));
        }
    }

    fn press(&self, key: u32) {
        unsafe {
            ui_event(PLAIN, 0, key, 0, 0);
            ui_event(PLAIN, 1, key, 0, 0);
        }
    }

    unsafe fn keys(&self, time: u32) {
        if self.open.load(Relaxed) != 0 && view() == VIEW_LEVEL {
            self.open(false);
        }
        for (n, down) in self.down.iter().enumerate() {
            let since = down.load(Relaxed);
            if since != 0 && time.wrapping_sub(since) >= HAND_MS {
                self.held.fetch_or(1 << n, Relaxed);
            }
        }
        // LOW held, asked as FREQ is for the filters.
        if time < 4000 || time.wrapping_sub(self.polled.load(Relaxed)) < 20 {
            return;
        }
        self.polled.store(time, Relaxed);
        if unsafe { panel_key(KEY_LOW) } != 1 {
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
            self.open(true);
        }
    }

    /// A key of the panel. True if it is not the mixer's now.
    fn key(&self, down: bool, key: u32) -> bool {
        if self.page().is_none() {
            return false;
        }
        if down && (KEY_VIEW..=KEY_VIEW + u32::from(VIEW_LEVEL)).contains(&key) {
            // AUX 1 again: how the notes sound, and back.
            let again = key == KEY_VIEW + u32::from(VIEW_VOICE) && view() == VIEW_VOICE;
            self.voice_page.store(u32::from(again && self.voice_page.load(Relaxed) == 0), Relaxed);
        }
        match key {
            KEY_PLAY => {
                if down {
                    self.play(!self.playing());
                }
            }
            KEY_SCENES..=29 => {
                if down {
                    self.go_sky((key - KEY_SCENES) as usize);
                }
            }
            _ => return false,
        }
        true
    }

    pub fn mute_button(&self, orbit: usize, down: bool) {
        let Some(cell) = self.down.get(orbit) else { return };
        if down {
            cell.store(now().max(1), Relaxed);
            return;
        }
        let since = cell.swap(0, Relaxed);
        if self.held.fetch_and(!(1 << orbit), Relaxed) >> orbit & 1 == 0 && since != 0 {
            self.set(orbit, ON, 1 - self.value(orbit, ON));
        }
    }

    pub fn turned(&self, page: usize, orbit: usize, delta: i32) {
        if page == VOICE {
            let was = self.knob(orbit) as i32;
            let fast = !(-1..=1).contains(&delta);
            let to = (was + if fast { delta.clamp(-40, 40) * 2 } else { delta }).clamp(0, 127);
            let middle = matches!(orbit, TAIL | LIGHT) && (was - 64) * (to - 64) < 0;
            self.set_voice(orbit, if middle { 64 } else { to as u32 });
            self.hot.store(orbit as u32, Relaxed);
            self.turned.fetch_add(1, Relaxed);
            return;
        }
        let Some(&index) = PAGES.get(page) else { return };
        let was = self.value(orbit, index);
        let to = if matches!(index, DOES | HITS) {
            // A few clicks each, or they run away.
            let Some(slow) = self.slow.get(orbit) else { return };
            let sum = slow.load(Relaxed) + delta.signum();
            let whole = sum / 3;
            slow.store(sum - 3 * whole, Relaxed);
            was + whole
        } else {
            let fast = !(-1..=1).contains(&delta);
            was + if fast { delta.clamp(-40, 40) * 2 } else { delta }
        };
        // It stops in the middle, whichever way it comes.
        let to = if matches!(index, SPEED | PULL) && was * to < 0 { 0 } else { to };
        self.set(orbit, index, to);
        self.hot.store(orbit as u32, Relaxed);
        self.turned.fetch_add(1, Relaxed);
    }

    /// The mutes' lights: the turns that are on, dark a moment at each mark.
    pub fn lamps(&self) -> u32 {
        let time = now();
        (0..ORBITS).fold(0, |bits, n| {
            let passed = self.passed.get(n).map_or(0, |p| p.load(Relaxed));
            let lit = self.value(n, ON) != 0 && (passed == 0 || time.wrapping_sub(passed) > FLASH_MS);
            bits | u32::from(lit) << n
        })
    }

    /// AUX 1 blinks on the voice's page.
    fn blink(&self, time: u32) {
        let here = self.page() == Some(VOICE);
        let want = if here { 2 + time / BLINK_MS % 2 + 4 * (1 + time / 100 % 8) } else { 0 };
        let was = self.lit.swap(want, Relaxed);
        if want != was {
            let lit = if want != 0 { want & 1 != 0 } else { view() == VIEW_VOICE };
            unsafe { panel_select_light(u32::from(VIEW_VOICE), u32::from(lit)) };
        }
    }

    /// The rings: on the first page the turns themselves, elsewhere the values.
    fn draw(&self, _time: u32) {
        let Some(page) = self.page() else { return };
        for n in 0..ORBITS {
            let mut lights = [0u8; 9];
            let mut lit = |at: i32, level: u8| {
                if let Some(light) = usize::try_from(at).ok().and_then(|at| lights.get_mut(at)) {
                    *light = level;
                }
            };
            let index = PAGES.get(page).copied().unwrap_or(VALUES);
            let value = self.value(n, index);
            match index {
                // The voice's, as the LFOs move them.
                VALUES => {
                    let value = self.knob_now(n) as i32;
                    if matches!(n, TAIL | LIGHT) {
                        let far = ((value - 64) * 4 + 31 * (value - 64).signum()) / 63;
                        (far.min(0)..=far.max(0)).for_each(|at| lit(4 + at, 16));
                    } else {
                        (0..=(value * 8 + 63) / 127).for_each(|at| lit(at, 16));
                    }
                }
                SPEED => {
                    // The top is the light in the middle.
                    let place = |at: u32| ((at + 0x2000 & 0x3fff) * 8 + 0x2000 >> 14) as i32;
                    let hits = self.value(n, HITS).max(1) as u32;
                    if self.value(n, ON) != 0 {
                        (0..hits).for_each(|h| lit(place(h * 0x4000 / hits), 1));
                        lit(place(self.at.get(n).map_or(0, |a| a.load(Relaxed))), 16);
                    }
                }
                DOES => lit(value * 2, 16),
                HITS => (0..value).for_each(|at| lit(at, 16)),
                PULL => {
                    let far = (value * 4 + 25 * value.signum()) / 50;
                    (far.min(0)..=far.max(0)).for_each(|at| lit(4 + at, 16));
                }
                _ => {
                    let top = LIMITS.get(index).map_or(127, |l| l.1);
                    (0..=(value * 8 + top / 2) / top).for_each(|at| lit(at, 16));
                }
            }
            for (at, light) in lights.iter().enumerate() {
                unsafe { ((LIGHTS + 2 * (9 * n + at)) as *mut u8).write_volatile(*light) };
            }
        }
    }

    // ------------------------------------------------------------- card, editor

    pub fn read(&self, sky: usize, orbit: usize, values: impl Iterator<Item = Option<u32>>) {
        self.wake();
        for (index, value) in values.take(VALUES).enumerate() {
            if let Some(value) = value {
                self.keep(sky, orbit, index, value as i32 - 100);
            }
        }
    }

    /// The values and 100, so none is below zero.
    pub fn kept(&self, sky: usize, orbit: usize) -> impl Iterator<Item = u32> + '_ {
        let orbit = self.values.get(sky).and_then(|s| s.get(orbit));
        orbit.into_iter().flatten().map(|v| (v.load(Relaxed) + 100) as u32)
    }

    pub fn read_voice(&self, sky: usize, values: impl Iterator<Item = Option<u32>>) {
        self.wake();
        let Some(voice) = self.voice.get(sky) else { return };
        for (to, value) in voice.iter().zip(values) {
            if let Some(value) = value {
                to.store(value.min(127), Relaxed);
            }
        }
    }

    pub fn kept_voice(&self, sky: usize) -> impl Iterator<Item = u32> + '_ {
        self.voice.get(sky).into_iter().flatten().map(|v| v.load(Relaxed))
    }

    pub fn read_ways(&self, values: impl Iterator<Item = Option<u32>>) {
        self.wake();
        for (n, value) in values.take(WAYS + 1).enumerate() {
            match value {
                Some(value) if n < WAYS => self.keep_way(n, value),
                Some(value) => self.sky.store(value.min(SKIES as u32 - 1), Relaxed),
                None => {}
            }
        }
    }

    pub fn kept_ways(&self) -> impl Iterator<Item = u32> + '_ {
        self.ways.iter().map(|w| w.load(Relaxed)).chain([self.sky() as u32])
    }

    pub fn awake(&self) -> bool {
        self.awake.load(Acquire) != 0
    }

    pub fn report(&self, out: Out, octo: &octo::Octo) -> Out {
        let mut out = out
            .plain(u32::from(self.playing()))
            .plain(self.open.load(Relaxed) * match self.page() {
                Some(VOICE) => 9,
                page => 1 + page.unwrap_or(7) as u32,
            })
            .plain(self.sky() as u32);
        for n in 0..WAYS {
            out = out.plain(self.way(n));
        }
        out = out
            .plain(self.held.load(Relaxed) | self.held_there.load(Relaxed))
            .plain(self.hot.load(Relaxed))
            .plain(self.turned.load(Relaxed))
            .plain(octo.power())
            .wide(octo.total());
        for at in &self.at {
            out = out.wide(at.load(Relaxed));
        }
        for n in 0..ORBITS {
            for index in 0..VALUES {
                out = out.plain((self.value(n, index) + if matches!(index, SPEED | PULL) { 64 } else { 0 }) as u32);
            }
        }
        // The voice: its values, then as they are with the LFOs.
        for n in 0..KNOBS {
            out = out.plain(self.knob(n));
        }
        for n in 0..KNOBS {
            out = out.plain(self.knob_now(n));
        }
        out
    }
}

/// Every key of the panel, on its way to the main task.
#[function_entry_hook(ui_event)]
pub unsafe fn orbite_key(kind: u32, up: u32, key: u32, more: u32, last: u32) {
    if kind & PLAIN == 0 && kind == 0 {
        if let Some(st) = state() {
            st.lfo.key(up == 0, key);
            if st.orbite.key(up == 0, key) {
                return hook_done();
            }
        }
    }
    hook_continue(kind & 0xff, up, key, more, last)
}
