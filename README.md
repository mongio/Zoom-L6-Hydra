# Zoom L6 Hydra

**L6 Extended**: firmware alternativo, non ufficiale, per la Zoom LiveTrak **L6** (non la L6max), con il suo editor web.
Base: firmware Zoom 1.20. Versione 0.12, provata su un mixer vero.

- **Pad per scena**: ogni scena A, B, C ha i suoi quattro campioni, con modo (anche Pausa), livello, fade in e out, mandata all'effetto.
- **Cartella comune** `SOUND_PAD/COMUNE`: gli stessi campioni per tutti i pad.
- **Conversione**: i WAV che non sono a 48 kHz li converte il mixer; MP3, M4A, FLAC e OGG li converte l'editor.
- **TIMELAG e SCIA**: due effetti in più, accanto a Room e a Spring, scelti con SEL come gli altri; la spia segna il tempo insieme a TAP. Quelli di Zoom restano.
- **L6 Live**: pagina per telefono e tablet Android, da usare dal vivo. Mostra scena, effetto, BPM e pad; suona i pad, richiama le scene, regola TIMELAG e SCIA.
- **OCTO**: synth drone a quattro voci al posto dell'ingresso del canale 6, dal firmware della L6max. Manopole del mixer, pagina per telefono e computer, preset sulla microSD, MIDI.
- **ORBITE**: sequencer senza passi. Sei giri di nastro di lunghezza diversa, uno per manopola, che si attirano o si respingono; suonano la loro voce (legno, vetro, campana, gong), OCTO, i pad, i canali del mixer e il MIDI OUT. Con la sua pagina e 30 scale.
- **Sei LFO**: muovono pan, livello, mandate, filtro, EQ, MASTER, effetti e voce di ORBITE, liberi o a tempo; anche in giro fra quattro casse con l'AUX stereo. Si salvano con le scene.
- **Filtro da DJ** su ogni canale: FREQ tenuto lo accende, le manopole sono il taglio.
- **MIDI OUT pulito**: note dei pad, manopole e cambi scena del mixer non escono più dal jack, se non lo chiedi.
- **microSD dal computer**: l'editor la apre senza toglierla dal mixer.
- **AUX stereo**: AUX SEND 1 e 2 come sinistro e destro, con una posizione propria per ogni canale.

In lista: i comandi dell'editor Zoom che qui mancano, 44,1 kHz.

## Usarlo

Editor: [su Editor Lab](https://mongio.github.io/Editor-Lab/) o [`editor/l6-editor.html`](editor/l6-editor.html), con Chrome o Edge.
Dal telefono: [L6 Live](https://mongio.github.io/Editor-Lab/l6/live/) (sorgente in [`live/`](live/)), con Chrome su Android, [L6 OCTO](https://mongio.github.io/Editor-Lab/l6/octo/) ([`octo/`](octo/)) e [L6 ORBITE](https://mongio.github.io/Editor-Lab/l6/orbite/) ([`orbite/`](orbite/)).
Manuale con tutte le scorciatoie: [sul web](https://mongio.github.io/Editor-Lab/l6/manuale/), [PDF](https://mongio.github.io/Editor-Lab/l6/manuale/manuale.pdf) o [`docs/GUIDA.md`](docs/GUIDA.md).
Messaggi MIDI: [`docs/protocollo.md`](docs/protocollo.md).

Il firmware di Zoom non è in questo repository. Per costruire `L6.BIN` serve quello originale 1.20, scaricato dal sito Zoom:

```
scripts/build.sh /percorso/L6.BIN uscita
```

Lo installi a tuo rischio. Non affiliato a ZOOM Corporation.

## Autore e licenza

Mario (mongio), GPL-3.0-or-later. Costruito sul toolkit [zoom-l6-hacks](https://github.com/derekstavis/zoom-l6-hacks) di
derekstavis (GPL-3.0); indirizzi AUX e altre scoperte da [zoom-l6-firmware](https://github.com/thade/zoom-l6-firmware) di thade (MIT).
