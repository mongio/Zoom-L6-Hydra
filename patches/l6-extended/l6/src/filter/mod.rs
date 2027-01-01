//! A filter for each channel, as on a DJ's mixer, from the L6max Extended.
//!
//! FREQ held turns them all on and off, and its light blinks while they are on.
//! Then on FREQ's page the encoders are the filters' knobs and the mute buttons
//! put the filter on a channel or take it away; elsewhere everything is as ever
//! and the filters go on. How much they ring and how the knobs travel are chosen
//! in the editor.
//!
//! Knobs and channels go with the scenes and are kept on the card, in the
//! scenes' table; the switch is off at every power-on and no scene moves it.
//!
//! They work on the mixer's own input planes, in place, before its EQ.
//!
//! Here too: whether what the mixer says of itself goes to MIDI OUT.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering::*};

use super::octo::math;
use super::pads::SCENES;
use super::wire::Out;
use super::{now, state, table};
use crate::rust::prelude::*;

#[path = "engine.rs"]
mod engine;
use engine::{CENTRE, Channel, FRAMES, RINGS, Travel};

pub const CHANNELS: usize = 6;
const MIDDLE: u32 = CENTRE as u32;
/// Over the place 0-127: the channel has its filter.
const USED: u32 = 0x80;
/// FREQ, as the encoders' view and as a key.
pub const VIEW: u8 = 1;
const KEY: u32 = 13;
const HOLD_MS: u32 = 700;
const BLINK_MS: u32 = 400;
/// The mixer's input planes, 64 samples each: channels 1 and 2, then the pairs.
/// Its struct starts 16 bytes earlier, with the sample rate.
pub const PLANES: usize = 0x2001_0a58;

/// Starts as zeros: off, all in the middle.
pub struct Filter {
    on: AtomicU32,
    /// Place and USED, xor the middle.
    knob: [AtomicU32; CHANNELS],
    /// As a scene has them, + 1; 0 = nothing kept.
    scenes: [[AtomicU32; CHANNELS]; SCENES],
    /// Ringing xor 1, travel xor 2, 1 = the mixer's own messages on MIDI OUT.
    way: [AtomicU32; 3],
    /// A channel is still on its way out.
    busy: AtomicU32,
    since: AtomicU32,
    polled: AtomicU32,
    missed: AtomicU32,
    done: AtomicU32,
    lit: AtomicU32,
    /// The audio's own.
    running: UnsafeCell<[Channel; CHANNELS]>,
}

impl Filter {
    pub fn on(&self) -> bool {
        self.on.load(Acquire) != 0
    }

    pub fn turn_on(&self, on: bool) {
        self.on.store(u32::from(on), Release);
    }

    /// Place and USED.
    pub fn knob(&self, channel: usize) -> u32 {
        self.knob.get(channel).map_or(MIDDLE, |k| k.load(Relaxed) ^ MIDDLE)
    }

    fn set(&self, channel: usize, to: u32) {
        if let Some(knob) = self.knob.get(channel) {
            knob.store((to & 0xff) ^ MIDDLE, Relaxed);
            table::changed();
        }
    }

    pub fn put(&self, channel: usize, place: u32, used: bool) {
        self.set(channel, place & 0x7f | if used { USED } else { 0 });
        stale();
    }

    pub fn turn(&self, channel: usize, delta: i32) {
        let knob = self.knob(channel);
        let from = (knob & 0x7f) as i32;
        let fast = !(-1..=1).contains(&delta);
        let to = (from + if fast { delta.clamp(-64, 64) * 2 } else { delta }).clamp(0, 127);
        // It stops in the middle, whichever way it comes.
        let middle = MIDDLE as i32;
        let to = if (from - middle) * (to - middle) < 0 { middle } else { to };
        self.set(channel, knob & USED | to as u32);
    }

    pub fn mute_button(&self, channel: usize) {
        self.set(channel, self.knob(channel) ^ USED);
    }

    /// The encoder's ring, drawn from its middle: 0-40.
    pub fn row(&self, channel: usize) -> u32 {
        let place = self.knob(channel) & 0x7f;
        if place <= MIDDLE { place * 20 / MIDDLE } else { 20 + ((place - MIDDLE) * 20).div_ceil(63) }
    }

    /// The mutes' lights: the channels with the filter.
    pub fn lights(&self) -> u32 {
        (0..CHANNELS).fold(0, |bits, n| bits | u32::from(self.knob(n) & USED != 0) << n)
    }

    pub fn ways(&self) -> [u32; 3] {
        let [ring, travel, out] = &self.way;
        [ring.load(Relaxed) ^ 1, travel.load(Relaxed) ^ 2, out.load(Relaxed)]
    }

    pub fn set_ways(&self, to: [u32; 3]) {
        self.keep_ways(to);
        table::changed();
    }

    fn keep_ways(&self, [ring, travel, out]: [u32; 3]) {
        for (cell, to) in self.way.iter().zip([ring.min(2) ^ 1, travel.min(2) ^ 2, out.min(1)]) {
            cell.store(to, Relaxed);
        }
    }

    // ------------------------------------------------------------ scenes, card

    pub fn remember(&self, scene: usize) {
        if let Some(kept) = self.scenes.get(scene) {
            for (n, to) in kept.iter().enumerate() {
                to.store(1 + self.knob(n), Relaxed);
            }
        }
    }

    pub fn has(&self, scene: usize) -> bool {
        self.scenes.get(scene).is_some_and(|kept| kept[0].load(Relaxed) != 0)
    }

    pub fn recall(&self, scene: usize) {
        if !self.has(scene) {
            return;
        }
        if let Some(kept) = self.scenes.get(scene) {
            for (to, from) in self.knob.iter().zip(kept) {
                to.store((from.load(Relaxed).max(1) - 1 & 0xff) ^ MIDDLE, Relaxed);
            }
            stale();
        }
    }

    /// Those of now or of a scene, for the table.
    pub fn knobs(&self, scene: Option<usize>) -> impl Iterator<Item = u32> + '_ {
        (0..CHANNELS).map(move |n| match scene.and_then(|s| self.scenes.get(s)) {
            Some(kept) => kept[n].load(Relaxed).max(1) - 1,
            None => self.knob(n),
        })
    }

    pub fn read(&self, (scene, now): (usize, bool), values: impl Iterator<Item = Option<u32>>) {
        for (n, value) in values.take(CHANNELS).enumerate() {
            let value = value.unwrap_or(MIDDLE) & 0xff;
            if now {
                self.knob[n].store(value ^ MIDDLE, Relaxed);
            } else if let Some(kept) = self.scenes.get(scene) {
                kept[n].store(1 + value, Relaxed);
            }
        }
    }

    pub fn read_ways(&self, values: impl Iterator<Item = Option<u32>>) {
        let mut ways = self.ways();
        for (to, from) in ways.iter_mut().zip(values) {
            *to = from.unwrap_or(*to);
        }
        self.keep_ways(ways);
    }

    pub fn report(&self, out: Out) -> Out {
        let mut out = out.plain(u32::from(self.on()));
        for way in self.ways() {
            out = out.plain(way);
        }
        for n in 0..CHANNELS {
            let knob = self.knob(n);
            out = out.plain(knob & 0x7f).plain(knob >> 7);
        }
        out
    }

    // ------------------------------------------------------------------- audio

    /// `swept`: the channels ORBITE moves the filter of, place + 1 or 0.
    unsafe fn block(&self, swept: [u32; CHANNELS], offset: impl Fn(usize) -> f32) {
        let on = self.on.load(Relaxed) != 0;
        if !on && swept == [0; CHANNELS] && self.busy.load(Relaxed) == 0 {
            return;
        }
        let running = unsafe { &mut *self.running.get() };
        let planes = PLANES as *mut [f32; FRAMES];
        let [ring, travel, _] = self.ways();
        let ring = RINGS.get(ring as usize).copied().unwrap_or(1.7);
        let travel = [Travel::Even, Travel::Quick, Travel::Snappy].get(travel as usize).copied().unwrap_or(Travel::Even);
        let mut busy = false;
        for (n, channel) in running.iter_mut().enumerate() {
            let knob = self.knob(n);
            let sweep = swept.get(n).copied().unwrap_or(0);
            let wanted = on && knob & USED != 0 || sweep != 0;
            let at = if sweep != 0 { (sweep - 1) as f32 } else { ((knob & 0x7f) as f32 + offset(n)).max(0.0).min(127.0) };
            busy |= if n < 2 {
                let one = unsafe { &mut *planes.add(n) };
                channel.run(wanted, at, ring, travel, 48_000.0, &mut [one])
            } else {
                let (left, right) = unsafe { (&mut *planes.add(2 * n - 2), &mut *planes.add(2 * n - 1)) };
                channel.run(wanted, at, ring, travel, 48_000.0, &mut [left, right])
            };
        }
        self.busy.store(u32::from(busy), Relaxed);
    }

    // -------------------------------------------------------------------- task

    /// Every 10 ms: FREQ held, and its light.
    pub unsafe fn step(&self) {
        let time = now();
        // Asked more often than the panel is scanned, a key never looks down; and
        // the first seconds it is not to be trusted.
        if time >= 4000 && time.wrapping_sub(self.polled.load(Relaxed)) >= 20 {
            self.polled.store(time, Relaxed);
            let since = self.since.load(Relaxed);
            if unsafe { panel_key(KEY) } != 1 {
                // One misread does not end a hold.
                if self.missed.fetch_add(1, Relaxed) != 0 {
                    self.since.store(0, Relaxed);
                    self.done.store(0, Relaxed);
                }
                return self.blink(time);
            }
            self.missed.store(0, Relaxed);
            if since == 0 {
                self.since.store(time, Relaxed);
            } else if self.done.load(Relaxed) == 0 && time.wrapping_sub(since) >= HOLD_MS {
                self.done.store(1, Relaxed);
                self.turn_on(!self.on());
            }
        }
        self.blink(time);
    }

    fn blink(&self, time: u32) {
        let here = unsafe { panel_view.read() } == VIEW;
        // While on the stock code may light it again: said anew ten times a second.
        let want = if self.on() { 2 + time / BLINK_MS % 2 + 4 * (1 + time / 100 % 8) } else { 0 };
        let was = self.lit.swap(want, Relaxed);
        if want != was {
            let lit = if want != 0 { want & 1 != 0 } else { here };
            unsafe { panel_select_light(u32::from(VIEW), u32::from(lit)) };
        }
    }
}

fn stale() {
    if let Some(st) = state() {
        st.octo.stale();
    }
}

/// Pads and inputs are in their planes, the mixer comes next.
#[function_entry_hook(dsp_mixer)]
pub unsafe fn filter_block() {
    if let Some(st) = state() {
        unsafe {
            st.orbite.block(&st.octo);
            st.filter.block(core::array::from_fn(|n| st.orbite.sweeps[n].load(Relaxed)), |n| st.lfo.filter_offset(n));
            st.orbite.channels();
        }
    }
    hook_continue()
}

/// The knobs' Control Change, the pads' notes and the scenes' Program Change: on
/// the MIDI OUT jack they end among the notes of whoever plays the synth there.
/// The computer has them anyway.
#[function_entry_hook(din_send)]
pub unsafe fn filter_din_send(data: *const u8, length: u32, route: u32) {
    if route == 0 && !data.is_null() {
        // From the computer: a clock is for the LFOs too.
        if let Some(st) = state() {
            for n in 0..length.min(256) as usize {
                let byte = unsafe { data.add(n).read() };
                if byte >= 0xf8 {
                    st.lfo.realtime(byte, 2);
                }
            }
        }
    }
    if route == 1 && length <= 3 {
        let kind = unsafe { data.read() } & 0xf0;
        let quiet = state().is_some_and(|st| st.filter.ways()[2] == 0);
        if quiet && matches!(kind, 0x80 | 0x90 | 0xb0 | 0xc0) {
            return hook_done();
        }
    }
    // A bit over the route says it is of the instruments.
    hook_continue(data, length, route & 0xff)
}
