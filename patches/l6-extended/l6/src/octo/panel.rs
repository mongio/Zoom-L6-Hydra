//! OCTO on the mixer's own controls. While it is on and the encoders are its,
//! the buttons PAN, EFX, AUX 1 and AUX 2 are its four pages: six encoders each,
//! their rings, and MUTE 1-4 for the voices. LEVEL and the EQ stay the mixer's;
//! LEVEL held gives the encoders to the mixer and back.
//!
//! What the stock code wants on rings and lamps meanwhile is kept, and put
//! back when they are the mixer's again.
//!
//! The filters' page, FREQ while they are on, goes through here too.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::{State, filter, now, orbite, state};
use super::{DRIFT, DRIVE, ATTACK, FILTER, GLIDE, LFO, MOD_12, MOD_34, NOTE_HIGH, NOTE_LOW, ON, Octo, PEAK, RELEASE, REPEATS, SHAPE, SOUNDS, SOURCE, SWEEP, TIME, VOICES, WIDTH, last};
use crate::rust::prelude::*;

pub const ENCODERS: usize = 6;
/// PAN, EFX, AUX 1, AUX 2.
const PAGES: [[usize; ENCODERS]; 4] = [
    [0, 1, 2, 3, FILTER, PEAK],
    [SOUNDS, SOUNDS + 1, SOUNDS + 2, SOUNDS + 3, GLIDE, DRIFT],
    [MOD_12, MOD_34, SOURCE, SHAPE, SWEEP, LFO],
    [ATTACK, RELEASE, TIME, REPEATS, DRIVE, WIDTH],
];
/// The view of each page's button; the button's key is this and 12.
const VIEWS: [u8; 4] = [7, 6, 4, 5];
const VIEW_LEVEL: u32 = 8;
const KEY_VIEW: u32 = 12;
const HOLD_MS: u32 = 800;
const SHOW_MS: u32 = 1200;
/// Added to the number of a ring or lamp that is drawn from here.
const MINE: u32 = 0x100;
const KNOWN: u32 = 1 << 31;

pub struct Panel {
    /// The encoders are the mixer's even on OCTO's buttons.
    given: AtomicU32,
    /// 0 = the mixer has them now, n = page n - 1.
    active: AtomicU32,
    /// Values moved elsewhere: the rings are to be drawn again.
    stale: AtomicU32,
    ring: [AtomicU32; ENCODERS],
    lamp: [AtomicU32; ENCODERS],
    lit: AtomicU32,
    /// The value an encoder moved last, and how many times one did.
    pub hot: AtomicU32,
    pub turns: AtomicU32,
    // LEVEL's hold.
    polled_at: AtomicU32,
    since: AtomicU32,
    done: AtomicU32,
    shown_until: AtomicU32,
}

fn page_of(view: u8) -> Option<usize> {
    VIEWS.iter().position(|v| *v == view)
}

fn view() -> u8 {
    unsafe { panel_view.read() }
}

/// Who has the encoders now, if not the mixer.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Octo(usize),
    Filter,
    Orbite(usize),
    Lfo(usize),
}

impl Owner {
    fn number(self) -> u32 {
        match self {
            Self::Octo(page) => page as u32 + 1,
            Self::Filter => 5,
            Self::Orbite(page) => page as u32 + 6,
            Self::Lfo(page) => page as u32 + 14,
        }
    }
    /// Mute buttons that are its.
    fn mutes(number: u32) -> usize {
        match number {
            0 => 0,
            1..=4 => VOICES,
            5 => filter::CHANNELS,
            _ => orbite::ORBITS,
        }
    }
}

fn owner(st: &State) -> Option<Owner> {
    if let Some(page) = st.orbite.page() {
        return Some(Owner::Orbite(page));
    }
    if let Some(page) = st.lfo.page() {
        return Some(Owner::Lfo(page));
    }
    match st.octo.page() {
        Some(page) => Some(Owner::Octo(page)),
        None => (st.filter.on() && view() == filter::VIEW).then_some(Owner::Filter),
    }
}

fn draw(ring: usize, pattern: u32, row: u32) {
    unsafe { panel_ring_row(ring as u32 | MINE, pattern, row) };
}
fn light(lamp: usize, on: u32) {
    unsafe { panel_mute_light(lamp as u32 | MINE, on) };
}

impl Octo {
    pub fn mine(&self) -> bool {
        self.panel.given.load(Relaxed) == 0
    }
    pub fn set_mine(&self, mine: bool) {
        self.panel.given.store(u32::from(!mine), Release);
    }
    /// The encoders are the mixer's now.
    pub fn encoders_free(&self) -> bool {
        self.panel.active.load(Relaxed) == 0
    }
    pub fn stale(&self) {
        self.panel.stale.store(1, Release);
    }

    /// The page of the lit button, if the encoders are OCTO's there.
    pub fn page(&self) -> Option<usize> {
        if self.on.load(Acquire) == ON && self.mine() { page_of(view()) } else { None }
    }

    /// Ring row 0-44 of a value.
    fn row(&self, index: usize) -> u32 {
        let (value, top) = if index >= SOUNDS {
            (self.note(index - SOUNDS).saturating_sub(NOTE_LOW), NOTE_HIGH - NOTE_LOW)
        } else {
            (self.value(index), last(index))
        };
        (value.min(top) * 44 + top / 2) / top
    }

    fn turned(&self, page: usize, encoder: usize, delta: i32) {
        let Some(&index) = PAGES.get(page).and_then(|p| p.get(encoder)) else { return };
        let slide = |value: u32, by: i32| (value as i32).saturating_add(by.clamp(-300, 300)).max(0) as u32;
        let to = if index >= SOUNDS {
            // Slow turns move a tenth of a semitone, fast ones more.
            let fast = !(-1..=1).contains(&delta);
            slide(self.note(index - SOUNDS), if fast { delta.saturating_mul(3) } else { delta })
        } else if index == SOURCE {
            slide(self.value(index), delta.signum())
        } else {
            slide(self.value(index), delta.saturating_mul(2))
        };
        self.set(index, to);
        self.panel.hot.store(index as u32, Relaxed);
        self.panel.turns.fetch_add(1, Release);
        draw(encoder, 0, self.row(index));
    }

    /// Task: LEVEL held gives the encoders and takes them back.
    fn level_held(&self) {
        let p = &self.panel;
        let time = now();
        let until = p.shown_until.load(Relaxed);
        if until != 0 {
            let left = until.wrapping_sub(time) as i32;
            let on = left > 0 && left / 150 % 2 == 0;
            let lit = u32::from(view());
            if left <= 0 {
                p.shown_until.store(0, Relaxed);
            }
            // OCTO's four buttons blink, or LEVEL alone.
            for each in VIEWS.into_iter().map(u32::from).chain([VIEW_LEVEL]) {
                let blinks = (each == VIEW_LEVEL) != self.mine();
                let light = if left <= 0 { each == lit } else if blinks { on } else { false };
                unsafe { panel_select_light(each, u32::from(light)) };
            }
        }
        if self.on.load(Acquire) != ON || time.wrapping_sub(p.polled_at.load(Relaxed)) < 20 {
            return;
        }
        p.polled_at.store(time, Relaxed);
        if unsafe { panel_key(KEY_VIEW + VIEW_LEVEL) } != 1 {
            p.since.store(0, Relaxed);
            p.done.store(0, Relaxed);
            return;
        }
        let since = p.since.load(Relaxed);
        if since == 0 {
            p.since.store(time.max(1), Relaxed);
        } else if p.done.load(Relaxed) == 0 && time.wrapping_sub(since) >= HOLD_MS {
            p.done.store(1, Relaxed);
            self.set_mine(!self.mine());
            p.shown_until.store((time + SHOW_MS) | 1, Relaxed);
        }
    }

    /// From the page: as if the button of one of the four were pressed.
    pub fn press_page(&self, page: usize) {
        if let Some(view) = VIEWS.get(page) {
            let key = KEY_VIEW + u32::from(*view);
            unsafe {
                ui_event(orbite::PLAIN, 0, key, 0, 0);
                ui_event(orbite::PLAIN, 1, key, 0, 0);
            }
        }
    }
}

/// Task: encoders, rings and lamps to who should have them now.
pub unsafe fn step() {
    let Some(st) = state() else { return };
    let (o, p) = (&st.octo, &st.octo.panel);
    o.level_held();
    let owner = owner(st);
    let to = owner.map_or(0, Owner::number);
    let from = p.active.swap(to, AcqRel);
    let stale = p.stale.swap(0, AcqRel) != 0;
    if from != to || stale && to != 0 {
        for ring in 0..ENCODERS {
            match owner {
                Some(Owner::Octo(page)) => {
                    if let Some(indexes) = PAGES.get(page) {
                        draw(ring, 0, o.row(indexes[ring]));
                    }
                }
                // It draws them itself.
                Some(Owner::Orbite(_) | Owner::Lfo(_)) => {}
                Some(Owner::Filter) => draw(ring, 1, st.filter.row(ring)),
                None => {
                    let stock = p.ring[ring].load(Relaxed);
                    if stock & KNOWN != 0 {
                        draw(ring, stock >> 16 & 0xff, stock & 0xffff);
                    }
                }
            }
        }
    }
    let ours = match owner {
        Some(Owner::Octo(_)) => o.sounding(),
        Some(Owner::Filter) => st.filter.lights(),
        Some(Owner::Orbite(_)) => st.orbite.lamps(),
        Some(Owner::Lfo(_)) => st.lfo.lamps(),
        None => 0,
    };
    let was = p.lit.swap(ours, AcqRel);
    let (before, after) = (Owner::mutes(from), Owner::mutes(to));
    for (lamp, stock) in p.lamp.iter().enumerate() {
        if lamp < after {
            if from != to || (was ^ ours) >> lamp & 1 != 0 {
                light(lamp, ours >> lamp & 1);
            }
        } else if lamp < before {
            light(lamp, stock.load(Relaxed) & 1);
        }
    }
}

/// A turned encoder: channel, view, 0 = by `delta`.
#[function_entry_hook(panel_encoder)]
pub unsafe fn octo_encoder(channel: u32, view: u32, absolute: u32, delta: i32, value: u32) {
    if let Some(st) = state() {
        if absolute == 0 && (channel as usize) < ENCODERS {
            let encoder = channel as usize;
            match owner(st) {
                Some(Owner::Octo(page)) if delta != 0 => st.octo.turned(page, encoder, delta),
                Some(Owner::Lfo(page)) if delta != 0 => st.lfo.turned(page, encoder, delta),
                Some(Owner::Orbite(page)) if delta != 0 => st.orbite.turned(page, encoder, delta),
                Some(Owner::Filter) if delta != 0 => {
                    st.filter.turn(encoder, delta);
                    draw(encoder, 1, st.filter.row(encoder));
                }
                Some(_) => {}
                None => return hook_continue(channel, view, absolute, delta, value),
            }
            return hook_done();
        }
    }
    hook_continue(channel, view, absolute, delta, value)
}

/// A MUTE button. With its page's button held it is still the send's.
#[function_entry_hook(panel_mute_button)]
pub unsafe fn octo_mute(channel: u32, from: u32, value: u32, down: u32) {
    if let Some(st) = state() {
        let n = channel as usize;
        let owner = owner(st);
        if from == 0 && n < Owner::mutes(owner.map_or(0, Owner::number)) {
            match owner {
                Some(Owner::Lfo(_)) if down == 1 => st.lfo.mute_button(n),
                Some(Owner::Orbite(_)) => st.orbite.mute_button(n, down == 1),
                Some(Owner::Filter) if down == 1 => st.filter.mute_button(n),
                Some(Owner::Octo(_)) => st.octo.voice(n, down == 1, false),
                _ => {}
            }
            return hook_done();
        }
    }
    hook_continue(channel, from, value, down)
}

#[function_entry_hook(panel_ring_row)]
pub unsafe fn octo_ring(ring: u32, pattern: u32, row: u32) {
    if ring & MINE != 0 {
        return hook_continue(ring & 0xff, pattern, row);
    }
    if let Some(st) = state() {
        st.lfo.ring_drawn(ring as usize);
    }
    if let Some(p) = state().map(|st| &st.octo.panel) {
        if let Some(stock) = p.ring.get(ring as usize) {
            stock.store(KNOWN | (pattern & 0xff) << 16 | row & 0xffff, Relaxed);
            if p.active.load(Acquire) != 0 {
                return hook_done();
            }
        }
    }
    hook_continue(ring, pattern, row)
}

#[function_entry_hook(panel_mute_light)]
pub unsafe fn octo_lamp(lamp: u32, on: u32) {
    if lamp & MINE != 0 {
        return hook_continue(lamp & 0xff, on);
    }
    if let Some(p) = state().map(|st| &st.octo.panel) {
        if let Some(stock) = p.lamp.get(lamp as usize) {
            stock.store(on & 1, Relaxed);
            if (lamp as usize) < Owner::mutes(p.active.load(Acquire)) {
                return hook_done();
            }
        }
    }
    hook_continue(lamp, on)
}
