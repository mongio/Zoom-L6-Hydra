#!/usr/bin/env python3
"""Aggiunge al toolkit (patches/api/firmware/l6) gli indirizzi del firmware
Zoom L6 1.20 usati da L6 Extended, con la firma dei byte sostituiti.

  bindings.py CARTELLA_TOOLKIT main_firmware.bin
"""
import hashlib, sys
from pathlib import Path

root = Path(sys.argv[1]) / "patches/api/firmware/l6"
image = Path(sys.argv[2]).read_bytes()
BASE = 0x80001000
MARK = "// --- L6 Extended ---"

EXT = MARK + '''
// Firmware L6 1.20. Indirizzi trovati nel disassemblato; quelli marcati (thade)
// vengono da thade/zoom-l6-firmware (MIT).

firmware_functions! {
    /// Recalls mixer scene 0-2 if it was saved; returns it, or -1 when empty.
    pub unsafe fn scene_recall(index: u32) -> i32, at 0x8003_e7d8;
    /// Saves the current mixer into scene 0-2.
    pub unsafe fn scene_save(index: u32) at 0x8003_ebf0;
    /// The scene in force; 3 none.
    pub unsafe fn mixer_current_scene() -> u32, at 0x8000_6210;
    /// One bit per saved scene.
    pub unsafe fn scene_saved_mask() -> u32, at 0x8000_6230;

    /// Pad settings: WAV path (UTF-16), level 0-59, mode 0 one-shot 1 loop 2 hold.
    pub unsafe fn sound_pad_settings_path(pad: u32) -> *mut u16, at 0x8000_6290;
    pub unsafe fn sound_pad_store_path(pad: u32, path: *const u16) at 0x8000_6a38;
    pub unsafe fn sound_pad_level(pad: u32) -> u8, at 0x8000_62a8;
    pub unsafe fn sound_pad_store_level(pad: u32, level: u32) at 0x8000_6a90;
    pub unsafe fn sound_pad_mode(pad: u32) -> u8, at 0x8000_62c8;
    pub unsafe fn sound_pad_store_mode(pad: u32, mode: u32) at 0x8000_6ab0;
    pub unsafe fn sound_pad_apply_level(pad: u32, level: u32, flag: u32) at 0x8000_2b90;
    pub unsafe fn sound_pad_apply_loop(pad: u32, looped: u32) at 0x8003_7dc8;
    pub unsafe fn sound_pad_apply_mode(pad: u32, mode: u32) at 0x8000_2ba8;
    /// Pad settings to the card, as the editor's commands ask.
    pub unsafe fn sound_pad_save_settings() at 0x8000_6ba8;

    /// The pad folder's file list (thade): number of a name or a negative
    /// value, number of the `ordinal`-th in alphabetical order, name, full
    /// path in a shared buffer, how many.
    pub unsafe fn sound_pad_file_index(pad: u32, name: *const u16) -> i16, at 0x8000_8ff0;
    pub unsafe fn sound_pad_file_ordinal(pad: u32, ordinal: i32) -> i16, at 0x8000_8f30;
    pub unsafe fn sound_pad_file_name(pad: u32, index: i32) -> *const u16, at 0x8000_8fa0;
    pub unsafe fn sound_pad_file_path(pad: u32, index: i32) -> *const u16, at 0x8000_8fb8;
    pub unsafe fn sound_pad_file_count(pad: u32) -> i16, at 0x8000_9018;
    /// 0 when the pads can play the file as it is.
    pub unsafe fn sound_pad_validate(path: *const u16, pad: u32, index: i32) -> i32, at 0x8000_9698;
    /// Queues a pad assignment (thade): mode 0 = `path`, 2 = none.
    pub unsafe fn sound_pad_assign_request(mode: u32, path: *const u16, pad: u32, index: i32, count: u32, flag: u32) at 0x8000_8d98;

    /// Reads the four pad folders into the four lists and sorts them.
    pub unsafe fn sound_pad_scan_folders() at 0x8000_9070;
    /// Puts a file of the card, just recorded, in a pad's list (thade).
    pub unsafe fn sound_pad_list_insert(pad: u32, path: *const u16, select: u32) -> i32, at 0x8000_8f08;
    /// Appends the files of a folder to a list and makes it the list's folder.
    pub unsafe fn file_list_append(list: *mut u8, path: *const u16, find: *const u16, filter: *const u16, all: u32) -> i32, at 0x8002_af40;
    /// The next free place of a list, or a negative value (thade).
    pub unsafe fn file_list_free(list: *mut u8) -> i32, at 0x8002_ae58;
    /// Sorts the list `sound_pad_current_list` points at.
    pub unsafe fn sound_pad_sort_current_list() at 0x8000_9030;
    /// Boot and card change: the saved file on each pad, or the first good one.
    pub unsafe fn sound_pad_restore_all() -> u32, at 0x8004_b3a0;
    /// Stock conversion to 48 kHz: `option` 1 makes a new file next to it and
    /// leaves its path in `path`, 2 replaces the file. 0 when done.
    pub unsafe fn sound_pad_convert(path: *mut u16, count: u32, option: u32) -> i32, at 0x8004_d200;
    pub unsafe fn fs_create_directory(path: *const u16, defaults: u32, flags: u32) -> i32, at 0x8006_0a90;
    pub unsafe fn fs_directory_defaults() -> u32, at 0x8005_fdc8;

    pub unsafe fn sound_pad_play(pad: u32) at 0x8000_2cf0;
    pub unsafe fn sound_pad_stop(pad: u32) at 0x8000_2d98;
    /// Stop body: 4 ms ramp of the envelope, waits, clears the state.
    pub unsafe fn sound_pad_halt(pad: u32) at 0x8001_8700;
    /// Posts an event of the panel: kind 0 is a key, state 0 pressed / 1 let go,
    /// then its number (pads 0x15-0x18, scenes 0x1b-0x1d). The main task acts on
    /// it as on a finger.
    pub unsafe fn ui_event(kind: u32, state: u32, key: u32, more: u32, last: u32) at 0x8002_1050;
    /// Pad button events (thade): event 1 press, 0 release.
    pub unsafe fn sound_pad_event(pad: u32, arg: u32, event: u32) at 0x8004_1e00;

    /// AUX and master gains of a lane (0-9): row 0 master, 1 AUX 1, 2 AUX 2 (thade).
    pub unsafe fn mixer_update_lane_gain(lane: u32, row: u32, ramp: u32) at 0x8004_a278;
    /// Every gain again (thade).
    pub unsafe fn mixer_recompute_gains(ramp: u32) at 0x8000_c988;
    /// Gain ramp request to the audio side (thade).
    pub unsafe fn mixer_gain_ramp(target: *mut f32, ms: u32, state: *mut u8, value: f32) -> u32, at 0x8001_0748;
    /// Editor's mixer resets, which write the gains directly (thade).
    pub unsafe fn mixer_reset_1(flag: u32) at 0x8000_ddd8;
    pub unsafe fn mixer_reset_2(flag: u32) at 0x8000_e058;
    /// AUX n + mute: bus 0/1, panel channel 0-5.
    pub unsafe fn mixer_aux_mute_toggle(bus: u32, channel: u32) at 0x8003_ece0;
    /// Encoder in AUX 1 (mode 4) or AUX 2 (mode 5).
    pub unsafe fn mixer_aux_knob(channel: u32, mode: u32, absolute: u32, delta: i32, value: u32) at 0x8003_edb0;
    /// AUX send of a panel channel into the gains.
    pub unsafe fn mixer_apply_aux(channel: u32, bus: u32, value: u32) at 0x8003_eee8;
    /// Ring of a panel channel for a view (4 AUX 1, 5 AUX 2, 7 PAN).
    pub unsafe fn panel_draw_ring(channel: u32, view: u32, value: u32) at 0x8003_f860;
    /// A turned encoder: channel 0-5, view 0-8, absolute, delta, value.
    pub unsafe fn panel_encoder(channel: u32, view: u32, absolute: u32, delta: i32, value: u32) at 0x8003_f1d8;
    /// A MUTE button: channel, 0 from the panel, value, 1 pressed.
    pub unsafe fn panel_mute_button(channel: u32, from: u32, value: u32, down: u32) at 0x8004_0278;
    /// An encoder's ring: pattern 0 filled (rows 0-44) or 1 centred (0-40).
    pub unsafe fn panel_ring_row(ring: u32, pattern: u32, row: u32) at 0x8000_7748;
    /// Mute light of a panel channel.
    pub unsafe fn panel_mute_light(channel: u32, on: u32) at 0x8000_7ad0;
    /// Light of a view button, steady (thade): 4 AUX 1, 5 AUX 2.
    pub unsafe fn panel_select_light(view: u32, on: u32) at 0x8000_7668;
    /// Live state of a key (thade): 1 pressed; 16 AUX 1, 17 AUX 2.
    pub unsafe fn panel_key(key: u32) -> u32, at 0x8000_85a8;
    /// Settings to the internal flash (thade).
    pub unsafe fn settings_save() at 0x8000_6b48;

    /// A whole SysEx of the Editor port: its length, then the bytes.
    pub unsafe fn editor_message(message: *const u8) at 0x8003_05c8;
    /// One block of 64 frames, before pads and inputs are rendered.
    pub unsafe fn audio_block(input: *const u32, more: *const u32) at 0x8001_0a48;
    /// Called by the effect stream right before it takes the EFX send bus.
    pub unsafe fn effect_stream_step() at 0x8005_1158;
    /// Output stage of the audio code (0x202263e8 once copied): sums done,
    /// output gains and limiters still to come.
    pub unsafe fn dsp_output_stage() at 0x800b_0ff0;
    /// The audio code's mixer (0x20224b98 once copied): pads and inputs are in
    /// their planes, EQ and gains still to come.
    pub unsafe fn dsp_mixer() at 0x800a_f7a0;
    /// Bytes of a serial port that have come: port 1 is MIDI IN.
    pub unsafe fn uart_read(to: *mut u8, port: u32, length: u32, count: *mut u32) at 0x8003_3ea8;
    /// Coefficients of a filter: 8 high shelf, 9 low shelf, 10 bell.
    pub unsafe fn dsp_eq_design(out: *mut f32, kind: u32, hz: f32, db: f32, zero: f32, q: f32) at 0x8001_f010;
    /// Bytes to MIDI OUT: `route` 0 from the computer, 1 the mixer's own.
    pub unsafe fn din_send(data: *const u8, length: u32, route: u32) at 0x8003_15b8;
    /// Effects: the type in force (0 Hall ... 4 Echo) and its two parameters;
    /// a choice (0: the next, 1: by number); the choice carried out; lights.
    pub unsafe fn mixer_efx_type(bus: u32) -> u32, at 0x8000_6148;
    pub unsafe fn efx_parameter(kind: u32, index: u32, scene: u32) -> u32, at 0x8000_6128;
    pub unsafe fn efx_choose(number: u32, kind: u32) at 0x8003_f758;
    pub unsafe fn efx_apply(bus: u32, kind: u32, first: u32, second: u32, refresh: u32) at 0x8000_2388;
    pub unsafe fn panel_efx_light(kind: u32, on: u32) at 0x8000_76f8;
    /// A panel light: TAP is 0, 5, 0 and 0x10 lit / 0 off.
    pub unsafe fn panel_light(row: u32, column: u32, zero: u32, level: u32) at 0x8003_b688;
    /// TAP: a tap; the first one's start; ms between taps (0 = none yet); the
    /// timer that forgets them.
    pub unsafe fn efx_tap() at 0x8004_03d0;
    pub unsafe fn efx_tap_begin() at 0x8004_04d8;
    pub unsafe fn efx_tap_interval(ms: *mut u16) -> u32, at 0x8003_d208;
    pub unsafe fn efx_tap_timer(number: u32, call: u32, ms: u32) at 0x8004_1838;
    pub unsafe fn memory_set(to: *mut u8, value: u32, bytes: usize) at 0x8000_178e;
    pub unsafe fn task_delay(ticks: u32) at 0x8007_8d46;
}

firmware_symbols! {
    pub dsp_output_stage_runtime at 0x2022_63e8;
    pub dsp_mixer_runtime at 0x2022_4b98;
}

firmware_variables! {
    pub mut efx_tap_first: u8, at 0x800e_2f18;
    /// Selected view of the encoders (thade).
    pub panel_view: u8, at 0x8033_00d8;
    pub sound_pad1_state: u32, at 0x2001_5e4c;
    pub sound_pad1_envelope: u32, at 0x2001_5e70;
    pub sound_pad2_state: u32, at 0x2001_5e88;
    /// The four pad lists, 0x80950 bytes each (thade).
    pub mut sound_pad_file_lists: [u8; 0x20_2540], at 0x8012_b398;
    pub mut sound_pad_current_list: u32, at 0x805a_0338;
    pub mixer_scene_word: u32, at 0x8033_00d0;
    pub sound_pad1_name: u16, at 0x8032_e560;
    /// First of the AUX 1 and AUX 2 gains, ten floats each.
    pub aux1_gains: u32, at 0x2001_68cc;
    pub aux2_gains: u32, at 0x2001_68f4;
    /// Channel 1's stored AUX 1 / AUX 2 values.
    pub channel1_aux: u16, at 0x8032_ddd4;
    /// L6 Extended's state (RAM the firmware never uses, next to
    /// midi-recorder's root); cleared as the firmware starts.
    pub mut l6_extended_root: u32, at 0x800e_0008;
}
'''

HOOKS = {
    # nome: (indirizzo nell'immagine, byte, continuazione)
    "scene_recall": (0x8003e7d8, 4, "Linear"),
    "scene_save": (0x8003ebf0, 4, "Linear"),
    "sound_pad_scan_folders": (0x80009070, 4, "Linear"),
    "sound_pad_list_insert": (0x80008f08, 4, "Linear"),
    "sound_pad_file_index": (0x80008ff0, 4, "Linear"),
    "sound_pad_file_path": (0x80008fb8, 4, "Linear"),
    "sound_pad_restore_all": (0x8004b3a0, 4, "Linear"),
    "sound_pad_validate": (0x80009698, 4, "Linear"),
    "sound_pad_play": (0x80002cf0, 4, "Linear"),
    "sound_pad_halt": (0x80018700, 6, "Linear"),
    "sound_pad_event": (0x80041e00, 4, "Linear"),
    "mixer_update_lane_gain": (0x8004a278, 6, "Linear"),
    "mixer_recompute_gains": (0x8000c988, 4, "Linear"),
    "mixer_reset_1": (0x8000ddd8, 4, "Linear"),
    "mixer_reset_2": (0x8000e058, 4, "Linear"),
    "mixer_aux_mute_toggle": (0x8003ece0, 4, "Linear"),
    "mixer_aux_knob": (0x8003edb0, 4, "Linear"),
    "panel_draw_ring": (0x8003f860, 4, "Linear"),
    "panel_encoder": (0x8003f1d8, 4, "Linear"),
    "panel_mute_button": (0x80040278, 4, "Linear"),
    "panel_ring_row": (0x80007748, 4, "Linear"),
    "panel_mute_light": (0x80007ad0, 6, "Linear"),
    "editor_message": (0x800305c8, 4, "Linear"),
    "audio_block": (0x80010a48, 4, "Linear"),
    "effect_stream_step": (0x80051158, 4, "Linear"),
    "efx_choose": (0x8003f758, 4, "Linear"),
    "efx_tap": (0x800403d0, 4, "Linear"),
    "uart_read": (0x80033ea8, 4, "Linear"),
    "ui_event": (0x80021050, 4, "Linear"),
    "din_send": (0x800315b8, 4, "Linear"),
    "dsp_mixer": (0x800af7a0, 10, "AbsoluteLinear(crate::firmware::dsp_mixer_runtime::ADDRESS)"),
    "dsp_output_stage": (0x800b0ff0, 10, "AbsoluteLinear(crate::firmware::dsp_output_stage_runtime::ADDRESS)"),
}

def write(path, text):
    if not path.exists() or path.read_text() != text:
        path.write_text(text)

write(root / "extended.rs", EXT)
mod = (root / "mod.rs").read_text()
if "mod extended;" not in mod:
    write(root / "mod.rs", mod + "mod extended;\npub use extended::*;\n")

hooks = (root / "hooks.rs").read_text().split("    " + MARK)[0].rstrip()
if hooks.endswith("}") and hooks.count("{") == hooks.count("}"):
    hooks = hooks[:-1].rstrip()
hooks += "\n    " + MARK + "\n"
for name, (at, length, how) in HOOKS.items():
    digest = hashlib.sha256(image[at - BASE:at - BASE + length]).hexdigest()
    hooks += f"    {name} {{\n        displaced_len: {length},\n        guard_sha256: \"{digest}\",\n        continuation: {how},\n        dynamic_dispatch: false,\n    }};\n"
write(root / "hooks.rs", hooks + "}\n")
