//! L6 Extended for the Zoom L6 1.20 (no display): everything is set from the
//! web editor and kept on the mixer.
//!
//! - pads.rs, table.rs: pads that follow the three scenes, with fades, Pausa,
//!   one at a time and EFX send (from the L6max Extended).
//! - aux.rs: AUX 1/2 as one stereo send with its own pan (the L6max Extended
//!   way); AUX 1 + AUX 2 held 1.5 s also switches it, as in thade's firmware.
//! - efx.rs: TIMELAG next to Room, SCIA next to Spring.
//! - octo/: OCTO, a drone synth in channel 6 (from the L6max Extended).
//! - filter/: a DJ's filter on each channel (from the L6max Extended), and what
//!   the mixer says on MIDI OUT.
//! - lfo/: six LFOs.
//! - orbite/: ORBITE, a sequencer of six turns of tape.
//! - link.rs, wire.rs: the editor's messages.
//!
//! The L6 runs its image from read-only memory: all state is one block of the
//! heap, made as the firmware starts, and its address is in a RAM word.
//!
//! Author: Mario (mongio), GPL-3.0-or-later. AUX addresses, the two-key hold
//! and the free settings bytes come from thade/zoom-l6-firmware (MIT).

use core::sync::atomic::{AtomicU32, Ordering::*};

use crate::rust::prelude::*;

#[path = "aux.rs"]
mod aux_stereo;
#[path = "efx.rs"]
mod efx;
#[path = "files.rs"]
mod files;
#[path = "filter/mod.rs"]
mod filter;
#[path = "lfo/mod.rs"]
mod lfo;
#[path = "link.rs"]
mod link;
#[path = "orbite/mod.rs"]
mod orbite;
#[path = "octo/mod.rs"]
mod octo;
#[path = "pads.rs"]
mod pads;
#[path = "table.rs"]
mod table;
#[path = "wire.rs"]
mod wire;

/// Shown by the editor.
pub const RELEASE: [u32; 2] = [0, 12];

pub const CONFIG: usize = 0x8032_ddc8;

/// All of the patch's memory; starts as zeros.
pub struct State {
    pub pads: pads::Pads,
    pub aux: aux_stereo::Aux,
    pub efx: efx::Efx,
    pub files: files::Files,
    pub octo: octo::Octo,
    pub filter: filter::Filter,
    pub orbite: orbite::Orbite,
    pub lfo: lfo::Lfos,
    pub queue: wire::Queue,
    pub table: core::cell::UnsafeCell<table::Table>,
    pub link: core::cell::UnsafeCell<link::Link>,
    /// Set once the task has read settings and card.
    pub ready: AtomicU32,
}

#[inline(always)]
pub fn state() -> Option<&'static State> {
    let at = unsafe { l6_extended_root.read() } as *const State;
    if at.is_null() { None } else { Some(unsafe { &*at }) }
}

#[inline(always)]
pub fn now() -> u32 {
    unsafe { xTickCount.read() }
}

pub fn recording() -> bool {
    // 1 = recording, on a take or on a pad.
    unsafe { rec_mode.read() & 0xff == 1 || rec_play_ctl_word.read() != 0 }
}

pub fn card() -> bool {
    unsafe { fs_ready() != 0 && sd_card_reader_mode.read() == 0 }
}

/// The memory and the task, before the scheduler starts.
#[function_entry_hook(sys_l6_initialize_and_start_scheduler)]
pub unsafe fn extended_start() {
    unsafe {
        l6_extended_root.write(0);
        let size = core::mem::size_of::<State>();
        let block = pvPortMalloc(size);
        if !block.is_null() {
            for n in 0..size / 4 {
                (block as *mut u32).add(n).write_volatile(0);
            }
            if spawn_task(task, c"L6Extended", 3072, core::ptr::null_mut(), 5).is_ok() {
                l6_extended_root.write(block as u32);
            } else {
                vPortFree(block);
            }
        }
    }
    hook_continue()
}

unsafe extern "C" fn task(_: *mut u8) {
    let Some(st) = state() else {
        loop {
            unsafe { task_delay(1000) };
        }
    };
    let mut card_was = false;
    let mut first = true;
    let mut looked_at = 0;
    loop {
        unsafe { task_delay(10) };
        let time = now();
        if st.ready.load(Relaxed) == 0 {
            // The mixer has loaded its settings and starts well before this.
            if time < 2500 {
                continue;
            }
            pads::load_settings();
            efx::begin();
            st.ready.store(1, Release);
        }
        if time.wrapping_sub(looked_at) >= 200 {
            looked_at = time;
            let card_now = card();
            if card_now && !card_was {
                // Started, or back from the computer: the table may be new.
                unsafe { table::load() };
                if core::mem::take(&mut first) {
                    unsafe { efx::restore(table::effects_of_now()) };
                }
            }
            card_was = card_now;
            if card_now && !recording() {
                unsafe {
                    files::step(st);
                    table::step();
                    table::store_if_changed();
                }
            }
        }
        aux_stereo::step();
        if efx::step() {
            table::changed();
        }
        unsafe {
            pads::step();
            link::step();
            st.filter.step();
            st.orbite.step();
            st.lfo.step();
            st.octo.step();
        }
    }
}
