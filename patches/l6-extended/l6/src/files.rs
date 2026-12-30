//! One list of samples for the four pads, as in the L6max Extended.
//!
//! The stock firmware keeps a list per pad folder (SOUND_PAD/PAD1-PAD4), so a
//! pad only sees its own. Here each of the four lists holds the files of the
//! common folder, SOUND_PAD/COMUNE, and of the four pad folders: every pad can
//! take any sample. A list keeps its stock limit, 1000 files in all.
//!
//! The folder of a file is kept in the last letter of its name's room, which no
//! path that fits the stock limit reaches. The stock code goes on using the
//! lists; only what depends on the folder is done here.

use core::sync::atomic::{AtomicU32, Ordering::*};

use super::pads::PADS;
use super::table::{lower, utf16};
use super::{card, recording, state};
use crate::rust::prelude::*;

/// Folders 0-3 are PAD1-PAD4.
pub const COMMON: u8 = 4;
const FOLDERS: u8 = 5;
/// Not known: the pad's own folder first, then anywhere.
pub const ANYWHERE: u8 = 0x7f;

const PLACES: usize = 1000;
const LIST: usize = 0x8_0950;
const NODE: usize = 0x20e;
const FOLDER_PATH: usize = 0x14;
const NAME: usize = 0x2a4;
const FOLDER: usize = NAME + 0x206;
/// Longest path, in UTF-16 units, with its end.
pub const PATH: usize = 0x105;

static ANY: [u16; 1] = [0];
static ROOT: [u16; 13] = utf16(b"A:\\SOUND_PAD");
static COMMON_PATH: [u16; 20] = utf16(b"A:\\SOUND_PAD\\COMUNE");
static PAD_PATHS: [[u16; 18]; PADS] = [
    utf16(b"A:\\SOUND_PAD\\PAD1"),
    utf16(b"A:\\SOUND_PAD\\PAD2"),
    utf16(b"A:\\SOUND_PAD\\PAD3"),
    utf16(b"A:\\SOUND_PAD\\PAD4"),
];

pub struct Files {
    path: core::cell::UnsafeCell<[u16; PATH]>,
    /// Nonzero while the stock restore puts files on the pads.
    restoring: AtomicU32,
    /// How many times the folders were read.
    pub scans: AtomicU32,
    /// A file was added to one list only: read the folders again.
    stale: AtomicU32,
}

fn list(pad: u32) -> *mut u8 {
    (sound_pad_file_lists.address() + LIST * (pad & 3) as usize) as *mut u8
}
fn count(pad: u32) -> usize {
    (unsafe { sound_pad_file_count(pad & 3) }).max(0) as usize
}
fn name_of(pad: u32, place: usize) -> *const u16 {
    unsafe { list(pad).add(NAME + NODE * place) as *const u16 }
}
fn mark(list: *mut u8, place: usize, folder: u8) {
    unsafe { (list.add(FOLDER + NODE * place) as *mut u16).write_volatile(u16::from(folder)) }
}
pub fn folder(pad: u32, place: i32) -> u8 {
    if !(0..PLACES as i32).contains(&place) {
        return ANYWHERE;
    }
    let folder = unsafe { (list(pad).add(FOLDER + NODE * place as usize) as *const u16).read_volatile() };
    if folder < u16::from(FOLDERS) { folder as u8 } else { (pad & 3) as u8 }
}

fn folder_path(folder: u8) -> &'static [u16] {
    match PAD_PATHS.get(usize::from(folder)) {
        Some(path) => path,
        None => &COMMON_PATH,
    }
}

/// Letters up to the end, at most a path's.
pub unsafe fn letters(at: *const u16) -> impl Iterator<Item = u16> + Clone {
    (0..PATH).map_while(move |n| Some(unsafe { at.add(n).read() }).filter(|c| *c != 0))
}

fn is_slash(c: u16) -> bool {
    c == u16::from(b'\\')
}

/// Name in a path: what follows the last slash; None without one.
pub unsafe fn name_in(path: *const u16) -> Option<*const u16> {
    let last = unsafe { letters(path) }.enumerate().filter(|(_, c)| is_slash(*c)).last()?.0;
    Some(unsafe { path.add(last + 1) })
}

/// The folder a path is in.
pub unsafe fn folder_in(path: *const u16) -> u8 {
    let Some(name) = (unsafe { name_in(path) }) else { return ANYWHERE };
    let parent = (name as usize - path as usize) / 2 - 1;
    (0..FOLDERS)
        .find(|folder| {
            let own = folder_path(*folder).iter().copied().take_while(|c| *c != 0).map(lower);
            own.eq(unsafe { letters(path) }.take(parent).map(lower))
        })
        .unwrap_or(ANYWHERE)
}

/// Where a file is: in `folder` if it is there, else any with that name.
pub fn find(pad: u32, wanted: u8, name: impl Iterator<Item = u16> + Clone) -> Option<i32> {
    let mut found = None;
    let mut seen = 0;
    let files = count(pad);
    let name = name.map(lower);
    for place in 0..PLACES {
        if seen >= files {
            break;
        }
        let here = name_of(pad, place);
        if unsafe { here.read() } == 0 {
            continue;
        }
        seen += 1;
        if unsafe { letters(here) }.map(lower).eq(name.clone()) {
            if folder(pad, place as i32) == wanted {
                return Some(place as i32);
            }
            found = found.or(Some(place as i32));
        }
    }
    found
}

#[function_entry_hook(sound_pad_scan_folders)]
pub unsafe fn extended_scan() {
    let done = hook_continue();
    let Some(st) = state() else { return done };
    st.files.scans.fetch_add(1, Relaxed);
    unsafe {
        // Made the first time, to be filled from the computer.
        fs_create_directory(ROOT.as_ptr(), fs_directory_defaults(), 0);
        fs_create_directory(COMMON_PATH.as_ptr(), fs_directory_defaults(), 0);
        let first = list(0);
        for place in 0..PLACES {
            mark(first, place, 0);
        }
        for folder in [COMMON, 1, 2, 3] {
            let before = count(0).min(PLACES);
            file_list_append(first, folder_path(folder).as_ptr(), core::ptr::null(), ANY.as_ptr(), 1);
            for place in before..count(0).min(PLACES) {
                mark(first, place, folder);
            }
        }
        sound_pad_current_list.write(first as u32);
        if count(0) > 1 {
            sound_pad_sort_current_list();
        }
        for pad in 0..PADS as u32 {
            let own = list(pad);
            if pad > 0 {
                core::ptr::copy_nonoverlapping(first, own, LIST);
            }
            for (n, c) in folder_path(pad as u8).iter().enumerate() {
                (own.add(FOLDER_PATH) as *mut u16).add(n).write_volatile(*c);
            }
        }
    }
    done
}

/// REC onto a pad: the new file goes in that pad's list and folder; the others
/// see it when the folders are read again, a moment later.
#[function_entry_hook(sound_pad_list_insert)]
pub unsafe fn extended_insert(pad: u32, path: *const u16, select: u32) -> i32 {
    if let (Some(st), true) = (state(), pad < PADS as u32) {
        let place = unsafe { file_list_free(list(pad)) } as i16;
        if (0..PLACES as i16).contains(&place) {
            mark(list(pad), place as usize, pad as u8);
        }
        st.files.stale.store(1, Release);
    }
    hook_continue(pad, path, select)
}

#[function_entry_hook(sound_pad_file_index)]
pub unsafe fn extended_index(pad: u32, name: *const u16) -> i16 {
    if state().is_none() || pad >= PADS as u32 || name.is_null() {
        return hook_continue(pad, name);
    }
    // The same name in two folders: the one the pad has, or its own folder's.
    let (wanted, letters) = unsafe {
        let stored = sound_pad_settings_path(pad);
        let same = name_in(stored).is_some_and(|had| letters(had).map(lower).eq(letters(name).map(lower)));
        (if same { folder_in(stored) } else { pad as u8 }, letters(name))
    };
    hook_done(find(pad, wanted, letters).map_or(-1, |place| place as i16))
}

/// Full path of a file of a pad's list into `to`; false when it does not fit.
pub unsafe fn write_path(pad: u32, place: i32, to: &mut [u16; PATH]) -> bool {
    let mut cells = to.iter_mut();
    let mut fits = (0..PLACES as i32).contains(&place);
    if fits {
        let parent = folder_path(folder(pad, place)).iter().copied().take_while(|c| *c != 0);
        let whole = parent.chain([u16::from(b'\\')]).chain(unsafe { letters(name_of(pad, place as usize)) });
        for c in whole {
            match cells.next() {
                Some(cell) if cells.len() > 0 => *cell = c,
                _ => {
                    fits = false;
                    break;
                }
            }
        }
    }
    match cells.next() {
        Some(end) if fits => *end = 0,
        _ => to[0] = 0,
    }
    fits
}

#[function_entry_hook(sound_pad_file_path)]
pub unsafe fn extended_path(pad: u32, index: i32) -> *const u16 {
    let Some(st) = state() else { return hook_continue(pad, index) };
    let to = unsafe { &mut *st.files.path.get() };
    unsafe { write_path(pad & 3, i32::from(index as i16), to) };
    hook_done(to.as_ptr())
}

/// The stock restore gives a pad without a file the first good one of its
/// list. That stays the pad's own folder: the others' files are refused here,
/// unless it is the one the pad had.
#[function_entry_hook(sound_pad_restore_all)]
pub unsafe fn extended_restore() -> u32 {
    if let Some(st) = state() {
        st.files.restoring.fetch_add(1, AcqRel);
    }
    let action = hook_continue();
    if let Some(st) = state() {
        st.files.restoring.fetch_sub(1, AcqRel);
    }
    action
}

#[function_entry_hook(sound_pad_validate)]
pub unsafe fn extended_validate(path: *const u16, pad: u32, index: i32) -> i32 {
    if state().is_some_and(|st| st.files.restoring.load(Acquire) != 0) && pad < PADS as u32 {
        let place = i32::from(index as i16);
        let from = folder(pad, place);
        if u32::from(from) != pad && (0..PLACES as i32).contains(&place) {
            let had = unsafe {
                let stored = sound_pad_settings_path(pad);
                folder_in(stored) == from
                    && name_in(stored).is_some_and(|name| {
                        letters(name).map(lower).eq(letters(name_of(pad, place as usize)).map(lower))
                    })
            };
            if !had {
                return hook_done(1);
            }
        }
    }
    hook_continue(path, pad, index)
}

/// Task: read the folders again after a recording onto a pad.
pub unsafe fn step(st: &super::State) {
    if st.files.stale.load(Acquire) != 0 && card() && !recording() {
        st.files.stale.store(0, Release);
        unsafe { sound_pad_scan_folders() };
    }
}
