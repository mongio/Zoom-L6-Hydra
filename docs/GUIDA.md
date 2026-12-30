# L6 Extended 0.5: guida rapida

Firmware non ufficiale per la Zoom LiveTrak **L6** (non per la L6max). È una versione di prova: la 0.4 gira su un mixer vero, la 0.5 finora solo in un emulatore. Installala con calma, non prima di una serata.

## 1. Installare

1. Copia la microSD sul computer, per sicurezza. Tieni da parte il `L6.BIN` originale 1.20 di Zoom e un lettore di microSD: servono per tornare indietro.
2. Copia il `L6.BIN` del pacchetto nella cartella principale della microSD e rimettila nel mixer.
3. Collega l'alimentazione USB. A mixer spento tieni premuto **PLAY/STOP**, poi premi e tieni **POWER** finché si accende la spia. Lascia i tasti.
4. La spia lampeggia piano per circa 30 secondi, poi veloce: ha finito. Spegni e riaccendi. Prima di allora non staccare la corrente.

Per tornare al firmware Zoom rifai gli stessi passi con il file originale. ZOOM L6 Editor continua a mostrare la versione 1.20: è normale.

## 2. Aprire l'editor

1. Collega la L6 al computer via USB e chiudi ZOOM L6 Editor.
2. Apri `l6-editor.html`, o l'editor della L6 su [Editor Lab](https://mongio.github.io/Editor-Lab/), con **Chrome** o **Edge**, premi **Connetti** e dai il permesso MIDI.
3. In alto deve comparire «Collegata, L6 Extended 0.5». La porta la trova da solo.

![L'editor con i quattro pad della scena A](img/editor.png)

## 3. Mettere i campioni sulla scheda

| Cartella | Chi la usa |
| --- | --- |
| `SOUND_PAD/COMUNE` | tutti i pad: è la più comoda |
| `SOUND_PAD/PAD1` … `PAD4` | quel pad, ma li possono usare anche gli altri |

- **Senza togliere la scheda:** a registratore fermo, nell'editor premi **Apri la microSD del mixer**: compare fra i dischi del computer. Copia i file, espelli il disco e premi **Ho espulso: torna al mixer**.
- **MP3, M4A, FLAC, OGG:** nell'editor vai a «Prepara i campioni», scegli i file e copia sulla microSD i WAV che ottieni.
- **WAV a 44,1 o 96 kHz già sulla scheda:** sceglili per un pad. L'editor propone di convertirli, con una copia o al posto dell'originale. Lavora il mixer: con i file lunghi aspetta e non spegnerlo.
- Nomi fino a 64 lettere, 1000 file in tutto.

## 4. Dare a ogni scena i suoi pad

1. Nell'editor scegli **Scena A**, **B** o **C**.
2. Per ogni pad scegli campione, modo, livello, fade in, fade out e mandata all'effetto interno. Si salva da solo.
3. Se la scena non esiste ancora, tieni premuto il suo tasto sul mixer per più di un secondo, finché si accende. I pad scelti nell'editor restano.
4. Per richiamarla dai un tocco breve al tasto: cambiano mixer e pad insieme.

I quattro modi:

| Modo | Cosa fa |
| --- | --- |
| One-shot | suona una volta, dall'inizio alla fine; tenuto premuto si ferma |
| Loop | un tocco parte, un tocco si ferma |
| Hold | suona finché tieni premuto |
| Pausa | un tocco parte, un tocco mette in pausa, un tocco riprende; tenuto premuto poco più di un secondo torna all'inizio |

Altre scelte utili:

- **Uno alla volta:** quando parte un pad, gli altri si fermano.
- **Se un pad sta suonando quando cambi scena:** si ferma, sfuma, oppure sfuma e riparte con il campione nuovo.
- **Lascia com'è:** la scena non tocca quel pad.
- **Adesso:** mostra i pad come sono in questo momento. «Copia questi pad in» li mette in una scena.

Anche senza computer: se tieni premuto il tasto della scena in cui sei, si salvano pure i pad del momento.

## 5. TIMELAG e SCIA

- **TIMELAG** è un eco a nastro lungo, fino a 3,4 secondi, che si accumula. **SCIA** è un delay che entra nel riverbero.
- Sul mixer premi **SEL**: Hall, Room, *TIMELAG*, Spring, *SCIA*, Delay, Echo. TIMELAG usa la spia di Room, SCIA quella di Spring: con i nostri la spia si spegne un attimo a ogni battuta, insieme al lampo di TAP.
- Alza la mandata EFX dei canali e regola **EFX RTN**, come per gli altri effetti.
- **TAP** dà il tempo degli echi: battilo e le luci lo seguono. L'editor lo mostra in millisecondi e BPM.
- Gli altri parametri sono nell'editor, alla voce «Effetto interno». Lì scegli anche se SEL passa da tutti e due o solo da uno. Si salvano con la scena, tenendo premuto il suo tasto.
- **Hold** blocca il nastro di TIMELAG: quello che c'è continua a girare, il suono nuovo non entra. Cambiando effetto si spegne.

## 6. AUX stereo

1. Accendilo dall'editor, oppure tieni premuti **AUX 1** e **AUX 2** per un secondo e mezzo. Le due spie lampeggiano: sei in stereo.
2. Collega **AUX SEND 1** all'ingresso sinistro del pedale o dell'apparecchio esterno e **AUX SEND 2** al destro.
3. In modo **AUX 1** la manopola del canale regola quanto segnale mandi. In modo **AUX 2** regola la posizione fra sinistra e destra, separata dal pan principale.
4. Stesso gesto per tornare a due AUX mono.

Una scena salvata in mono e richiamata in stereo usa il vecchio valore di AUX 2 come posizione. Risalvala in stereo.

## 7. L6 Live, dal telefono

Pagina per telefono o tablet **Android**, con Chrome. Su iPhone e iPad non funziona.

1. Collega la L6 al telefono con un cavo USB dati e tienila alimentata.
2. Apri [L6 Live](https://mongio.github.io/Editor-Lab/l6/live/), o premi **LIVE!** nell'editor; poi tocca **Collega** e dai il permesso MIDI. Dal menu di Chrome aggiungila alla schermata Home. Aperta una volta con internet, dopo funziona anche senza.
3. In alto vedi scena, effetto e BPM, che lampeggiano a tempo con TIMELAG e SCIA. Con gli effetti Zoom il tempo non c'è.
4. I pad suonano come i tasti del mixer, anche in modo Hold. A, B e C richiamano le scene già salvate; per salvarle serve il tasto del mixer.
5. I cursori regolano TIMELAG e SCIA: trascina da dove vuoi, il valore parte da quello che c'è.
6. **Blocca** la lascia come solo display: niente parte per sbaglio.

![L6 Live su un telefono in orizzontale](img/live.png)

## 8. Se qualcosa non va

| Cosa vedi | Cosa fare |
| --- | --- |
| L'editor non trova la L6 | chiudi ZOOM L6 Editor e L6 Live, ricollega il cavo; se non basta scegli la porta in fondo alla pagina |
| «La L6 è collegata, ma non risponde» | il mixer ha ancora il firmware Zoom: ripeti l'installazione |
| «Il file non è sulla scheda» | il campione è stato tolto o rinominato |
| I pad non si modificano | il mixer sta registrando, oppure la microSD è in uso dal computer |
| ZOOM L6 Editor mostra Room o Spring | è TIMELAG o SCIA: quell'editor non li conosce |
| Il mixer resta spento e buio | metti il `L6.BIN` originale sulla scheda con il lettore, stacca i cavi USB e togli le batterie, ricollega l'alimentazione e reinstalla |

Problemi: apri «Porte MIDI e registro» in fondo all'editor, premi **Copia il registro** e mandalo a Mario.
