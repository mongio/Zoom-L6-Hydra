//! OCTO's presets: sixteen banks of thirty-two, in the L6max Extended's files, so
//! that they can go from a mixer to the other. A bank is `OCTO.BIN`, `OCTO02.BIN`
//! ... `OCTO16.BIN` in the card's root, with a copy `.BAK` written first; the
//! bank and the preset last used, HOLD and the MIDI channel are in `OCTO.SET`.
//!
//! Only the L6Extended task touches the card: not before OCTO is asked for, and
//! never while the recorder plays or records.
//!
//! Author: Mario (mongio), GPL-3.0-or-later.

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering::*};

use super::super::wire::Out;
use super::super::{card, now, recording};
use super::factory::{FACTORY, SECOND};
use super::{Octo, SOUNDS, VOICES};
use crate::rust::file::File;
use crate::rust::prelude::*;

pub const COUNT: usize = 32;
pub const BANKS: usize = 16;
/// Name 2, sound 5, notes 2, 1 used.
const WORDS: usize = 10;
const NAME: usize = 8;
const HEADER: usize = 8;
const SIZE: usize = HEADER + COUNT * WORDS;
const MAGIC: u32 = u32::from_le_bytes(*b"OCTO");
const VERSION: u32 = 1;
const SETTINGS: u32 = 0x101;
const LETTERS: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-+.";

// What became of it.
pub const DONE: u32 = 0;
pub const NO_CARD: u32 = 1;
pub const BUSY: u32 = 2;
pub const FAILED: u32 = 3;
pub const BAD: u32 = 4;

type Preset = [u32; WORDS];

pub struct Bank {
    /// The task's: the bank, and a file on its way.
    table: UnsafeCell<[Preset; COUNT]>,
    buffer: UnsafeCell<[u32; SIZE]>,
    /// The name of the sound under the hands.
    name: [AtomicU32; NAME / 4],
    bank: AtomicU32,
    /// Bank << 8 and place of the preset last loaded or saved.
    pub current: AtomicU32,
    /// Somebody asked for OCTO; its presets were looked for; the card in the slot
    /// was looked at.
    wanted: AtomicU32,
    started: AtomicU32,
    seen: AtomicU32,
    /// The settings are not those on the card since this tick (0 = they are).
    moved: AtomicU32,
    /// From MIDI: bank + 1 of the Program Changes to come; bank << 8 and place + 1.
    select: AtomicU32,
    program: AtomicU32,
    /// Changes with the bank.
    pub serial: AtomicU32,
}

fn checksum(words: &[u32]) -> u32 {
    words.iter().fold(0x811c_9dc5, |sum, w| (sum ^ w).wrapping_mul(0x0100_0193).rotate_left(5))
}

/// The recorder is still.
fn still() -> bool {
    !recording() && unsafe { rec_mode.read() } & 0xff == 0
}

fn path(bank: usize, kind: &[u8; 4]) -> [u16; 16] {
    let number = bank as u8 + 1;
    let digits = [b'0' + number / 10, b'0' + number % 10];
    let digits: &[u8] = if bank == 0 { &[] } else { &digits };
    let mut out = [0; 16];
    for (to, from) in out.iter_mut().take(15).zip(b"A:\\OCTO".iter().chain(digits).chain(kind)) {
        *to = u16::from(*from);
    }
    out
}

fn letters(words: &[u32]) -> [u8; NAME] {
    let mut out = [b' '; NAME];
    for (to, from) in out.iter_mut().zip(words.iter().take(NAME / 4).flat_map(|w| w.to_le_bytes())) {
        *to = if LETTERS.contains(&from) { from } else { b' ' };
    }
    out
}

fn name_words(name: &[u8]) -> [u32; NAME / 4] {
    let mut bytes = [b' '; NAME];
    for (to, from) in bytes.iter_mut().zip(name) {
        let from = from.to_ascii_uppercase();
        *to = if LETTERS.contains(&from) { from } else { b' ' };
    }
    let [a, b, c, d, e, f, g, h] = bytes;
    [u32::from_le_bytes([a, b, c, d]), u32::from_le_bytes([e, f, g, h])]
}

impl Octo {
    #[allow(clippy::mut_from_ref)]
    fn table(&self) -> &mut [Preset; COUNT] {
        unsafe { &mut *self.bank.table.get() }
    }
    #[allow(clippy::mut_from_ref)]
    fn buffer(&self) -> &mut [u32; SIZE] {
        unsafe { &mut *self.bank.buffer.get() }
    }

    /// Somebody looks at OCTO: its presets are wanted.
    pub fn wake(&self) {
        if self.bank.wanted.swap(1, Relaxed) == 0 {
            // A sound under the hands whatever the card has.
            self.fill(0);
            let _ = self.load(0);
        }
    }

    /// HOLD, the channel or the preset are not those on the card.
    pub fn mark(&self) {
        self.bank.moved.store(now().max(1), Release);
    }

    pub fn name(&self) -> [u8; NAME] {
        letters(&[self.bank.name[0].load(Relaxed), self.bank.name[1].load(Relaxed)])
    }

    pub fn bank_here(&self) -> u32 {
        self.bank.bank.load(Relaxed)
    }

    /// The bank the firmware brings: eight sounds in the first, twenty in the
    /// second.
    fn fill(&self, bank: usize) {
        let table = self.table();
        *table = [[0; WORDS]; COUNT];
        match bank {
            0 => {
                for (to, (name, sound, notes)) in table.iter_mut().zip(&FACTORY) {
                    *to = pack(name_words(name), |i| u32::from(sound[i % SOUNDS]), |i| u32::from(notes[i % VOICES]));
                }
            }
            1 => {
                for (to, from) in table.iter_mut().zip(&SECOND) {
                    to[..WORDS - 1].copy_from_slice(from);
                    to[WORDS - 1] = 1;
                }
            }
            _ => {}
        }
        self.bank.bank.store(bank as u32, Relaxed);
        self.bank.serial.fetch_add(1, Release);
    }

    /// Preset `n` of the bank here into the hands. An empty one changes nothing.
    pub fn load(&self, n: usize) -> bool {
        let Some(preset) = self.table().get(n).filter(|p| p[WORDS - 1] == 1) else { return false };
        for index in 0..SOUNDS {
            self.set(index, preset[2 + index / 4] >> (8 * (index % 4)) & 0xff);
        }
        // A key held down keeps its note.
        for index in (0..VOICES).filter(|n| !self.key_held(*n)) {
            self.set(SOUNDS + index, preset[2 + SOUNDS / 4 + index / 2] >> (16 * (index % 2)) & 0xffff);
        }
        for (to, from) in self.bank.name.iter().zip(preset) {
            to.store(*from, Relaxed);
        }
        self.bank.current.store(self.bank_here() << 8 | n as u32, Relaxed);
        self.loaded();
        self.mark();
        true
    }

    /// The sound under the hands in place `n`, and at once on the card.
    pub unsafe fn save(&self, n: usize, name: &[u8]) -> u32 {
        if n >= COUNT {
            return BAD;
        }
        let words = name_words(name);
        let result = unsafe { self.place(n, pack(words, |i| self.value(i), |i| self.note(i))) };
        if result == DONE {
            for (to, from) in self.bank.name.iter().zip(words) {
                to.store(from, Relaxed);
            }
            self.bank.current.store(self.bank_here() << 8 | n as u32, Relaxed);
            self.loaded_as_is();
            self.mark();
        }
        result
    }

    pub unsafe fn empty(&self, n: usize) -> u32 {
        if n >= COUNT { BAD } else { unsafe { self.place(n, [0; WORDS]) } }
    }

    /// A preset in the bank and on the card, or neither.
    unsafe fn place(&self, n: usize, preset: Preset) -> u32 {
        if !card() {
            return NO_CARD;
        }
        if !still() {
            return BUSY;
        }
        if self.bank.seen.load(Relaxed) == 0 {
            // A card just put in: its own presets come first.
            unsafe { self.look() };
        }
        let table = self.table();
        let was = core::mem::replace(&mut table[n], preset);
        if !unsafe { self.write() } {
            self.table()[n] = was;
            return FAILED;
        }
        self.bank.serial.fetch_add(1, Release);
        DONE
    }

    pub unsafe fn go(&self, bank: usize) -> u32 {
        if bank >= BANKS {
            return BAD;
        }
        if recording() {
            return BUSY;
        }
        if !(card() && unsafe { self.read(bank) }) {
            self.fill(bank);
        }
        self.mark();
        DONE
    }

    // ---------------------------------------------------------------- the card

    unsafe fn read_file(&self, path: &[u16; 16], size: usize, version: u32) -> bool {
        let Ok(mut file) = (unsafe { File::open_read(path.as_ptr()) }) else { return false };
        let buffer = self.buffer();
        let bytes = unsafe { core::slice::from_raw_parts_mut(buffer.as_mut_ptr() as *mut u8, 4 * size) };
        let length = unsafe { file.read(bytes) };
        let _ = unsafe { file.close() };
        length == Ok(4 * size) && buffer[0] == MAGIC && buffer[1] == version && buffer[2] == checksum(&buffer[3..size])
    }

    unsafe fn write_file(&self, path: &[u16; 16], size: usize) -> bool {
        let buffer = self.buffer();
        buffer[2] = checksum(&buffer[3..size]);
        let Ok(mut file) = (unsafe { File::create(path.as_ptr()) }) else { return false };
        let bytes = unsafe { core::slice::from_raw_parts(buffer.as_ptr() as *const u8, 4 * size) };
        let written = unsafe { file.write_all(bytes) };
        let closed = unsafe { file.close() };
        written.is_ok() && closed.is_ok()
    }

    /// A bank from its file or from the copy.
    unsafe fn read(&self, bank: usize) -> bool {
        let found = [b".BIN", b".BAK"].iter().any(|kind| unsafe { self.read_file(&path(bank, kind), SIZE, VERSION) });
        if found {
            let (_, places) = self.buffer().split_at(HEADER);
            for (to, from) in self.table().iter_mut().zip(places.chunks_exact(WORDS)) {
                to.copy_from_slice(from);
            }
            self.bank.bank.store(bank as u32, Relaxed);
            self.bank.serial.fetch_add(1, Release);
        }
        found
    }

    fn header(&self, version: u32, current: u32) {
        let buffer = self.buffer();
        buffer[..HEADER].copy_from_slice(&[MAGIC, version, 0, current, u32::from(self.hold()), self.channel(), 0, 0]);
    }

    /// The bank on the card. One of the two files is whole whatever happens to
    /// the power.
    unsafe fn write(&self) -> bool {
        self.header(VERSION, self.bank.current.load(Relaxed) & 0xff);
        let (_, places) = self.buffer().split_at_mut(HEADER);
        for (to, from) in places.chunks_exact_mut(WORDS).zip(self.table().iter()) {
            to.copy_from_slice(from);
        }
        let bank = self.bank_here() as usize;
        unsafe { self.write_file(&path(bank, b".BAK"), SIZE) && self.write_file(&path(bank, b".BIN"), SIZE) }
    }

    /// The card's presets, and the first time the sound it was left with.
    unsafe fn look(&self) {
        let b = &self.bank;
        b.seen.store(1, Relaxed);
        if b.started.swap(1, Relaxed) != 0 {
            // Another card, or back from the computer.
            let _ = unsafe { self.read(self.bank_here() as usize) };
            return;
        }
        let settings = unsafe { self.read_file(&path(0, b".SET"), HEADER, SETTINGS) };
        let kept = *self.buffer();
        let bank = if settings { (kept[3] >> 8) as usize % BANKS } else { 0 };
        let found = unsafe { self.read(bank) };
        let from = if settings { Some(&kept) } else if found { Some(&*self.buffer()) } else { None };
        let last = from.map(|words| (words[3] & 0xff) as usize % COUNT);
        if let Some(words) = from {
            self.set_hold(words[4] != 0);
            self.set_channel(words[5]);
        }
        if !found {
            self.fill(bank);
        }
        // Not over a sound already played.
        if let (Some(last), false) = (last, self.played()) {
            let _ = self.load(last);
        }
        b.moved.store(0, Relaxed);
    }

    /// Task, every 10 ms.
    pub unsafe fn bank_step(&self) {
        let b = &self.bank;
        if b.wanted.load(Relaxed) == 0 {
            return;
        }
        if !card() {
            b.seen.store(0, Relaxed);
        } else if b.seen.load(Relaxed) == 0 && still() {
            unsafe { self.look() };
        }
        let program = b.program.swap(0, AcqRel);
        if program != 0 {
            let (bank, n) = (program >> 8, (program & 0xff) as usize - 1);
            if bank == self.bank_here() || unsafe { self.go(bank as usize) } == DONE {
                let _ = self.load(n);
            }
        }
        let moved = b.moved.load(Acquire);
        if moved != 0 && now().wrapping_sub(moved) >= 5000 && b.seen.load(Relaxed) != 0 && still() {
            b.moved.store(0, Release);
            self.header(SETTINGS, b.current.load(Relaxed));
            let _ = unsafe { self.write_file(&path(0, b".SET"), HEADER) };
        }
    }

    // ---------------------------------------------------------------- others

    /// From MIDI, CC 0: the bank of the Program Changes to come.
    pub fn bank_select(&self, bank: u32) {
        if bank < BANKS as u32 {
            self.bank.select.store(bank + 1, Release);
        }
    }
    pub fn program_change(&self, n: u32) {
        let bank = match self.bank.select.load(Acquire) {
            0 => self.bank_here(),
            to => to - 1,
        };
        if n < COUNT as u32 {
            self.bank.program.store(bank << 8 | n + 1, Release);
        }
    }

    /// Half of the bank's names; a zero for an empty place.
    pub fn names(&self, half: usize, out: Out) -> Out {
        let mut out = out.plain(half as u32).plain(self.bank_here());
        for preset in self.table().iter().skip(half * COUNT / 2).take(COUNT / 2) {
            let used = preset[WORDS - 1] == 1;
            for letter in letters(preset) {
                out = out.plain(if used { u32::from(letter) } else { 0 });
            }
        }
        out
    }
}

fn pack(name: [u32; NAME / 4], sound: impl Fn(usize) -> u32, notes: impl Fn(usize) -> u32) -> Preset {
    let mut out = [0; WORDS];
    out[..NAME / 4].copy_from_slice(&name);
    for index in 0..SOUNDS {
        out[2 + index / 4] |= (sound(index) & 0xff) << (8 * (index % 4));
    }
    for index in 0..VOICES {
        out[2 + SOUNDS / 4 + index / 2] |= (notes(index) & 0xffff) << (16 * (index % 2));
    }
    out[WORDS - 1] = 1;
    out
}
