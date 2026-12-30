# L6 Extended (pad per scena, cartella comune, TIMELAG e SCIA, AUX stereo)

Patch per la Zoom LiveTrak **L6** 1.20 (non la L6max). Si regola dall'editor `editor/l6-editor.html`;
niente display, quindi niente menu. Istruzioni: `docs/LEGGIMI.txt`. Messaggi: `docs/protocollo.md`.

- `pads.rs`, `table.rs`: da pad-per-scena della L6max Extended.
- `files.rs`: un solo elenco di campioni per i quattro pad (SOUND_PAD/COMUNE e PAD1-PAD4).
- `efx.rs`: TIMELAG accanto a Room e SCIA accanto a Spring, nella tabella degli effetti in RAM (0x800e2bfc), senza
  toccare quelli di serie. `timelag.rs`, `scia.rs`, `linea.rs`, `lastra.rs`, `math.rs` dalla L6max Extended.
- `octo/`: OCTO nel canale 6. `mod.rs` blocco audio e misure, `engine.rs`, `guard.rs`, `factory.rs`, `math.rs` dalla L6max Extended;
  `panel.rs` manopole, anelli e MUTE; `keys.rs` tasti e MIDI; `bank.rs` preset sulla scheda. Delay a 0x81f80000.
- `link.rs`: messaggi dell'editor; la conversione a 48 kHz è la routine di Zoom.
- `aux.rs`: AUX stereo della L6max Extended. Indirizzi AUX, limiter, tasti AUX 1 + AUX 2 e byte liberi
  delle impostazioni da [thade/zoom-l6-firmware](https://github.com/thade/zoom-l6-firmware) (MIT).
- L'immagine MAIN della L6 è in sola lettura: lo stato sta nell'heap (circa 20 KB con il task).

Autore: Mario (mongio), GPL-3.0-or-later. Costruita sul toolkit di derekstavis/zoom-l6-hacks (GPL-3.0).
