# L6 Extended 0.12: il manuale

Firmware non ufficiale per la Zoom LiveTrak **L6** (non per la L6max). Provato su un mixer vero. Installalo con calma, non prima di una serata.

**Hai fretta?** Tutti i gesti sul mixer stanno nel capitolo 12, «Tutte le scorciatoie».

## 1. Installare

1. Copia la microSD sul computer, per sicurezza. Tieni da parte il `L6.BIN` originale 1.20 di Zoom e un lettore di microSD: servono per tornare indietro.
2. Copia il `L6.BIN` del pacchetto nella cartella principale della microSD e rimettila nel mixer.
3. Collega l'alimentazione USB. A mixer spento tieni premuto **PLAY/STOP**, poi premi e tieni **POWER** finché si accende la spia. Lascia i tasti.
4. La spia lampeggia piano per circa 30 secondi, poi veloce: ha finito. Spegni e riaccendi. Prima di allora non staccare la corrente.

Per tornare al firmware Zoom rifai gli stessi passi con il file originale. ZOOM L6 Editor continua a mostrare la versione 1.20: è normale.

## 2. Aprire l'editor

1. Collega la L6 al computer via USB e chiudi ZOOM L6 Editor.
2. Apri `l6-editor.html`, o l'editor della L6 su [Editor Lab](https://mongio.github.io/Editor-Lab/), con **Chrome** o **Edge**, premi **Connetti** e dai il permesso MIDI.
3. In alto deve comparire «Collegata, L6 Extended 0.12». La porta la trova da solo.

![L'editor con i quattro pad](img/editor.png)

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
6. I tasti **OCTO** e **ORBITE** portano alle loro pagine (capitoli 8 e 10).
7. **Blocca** la lascia come solo display: niente parte per sbaglio.

![L6 Live su un telefono in orizzontale](img/live.png)

## 8. OCTO, il synth drone

Quattro voci che suonano **al posto dell'ingresso del canale 6**: fader, EQ, mandate e registrazione valgono come sempre. All'accensione del mixer è sempre spento.

1. In LEVEL abbassa la manopola 6. Apri la pagina [L6 OCTO](https://mongio.github.io/Editor-Lab/l6/octo/) (o **OCTO** nell'editor e in L6 Live), tocca **Collega** e poi **SPENTO** per accenderlo. Alza piano.
![La pagina di OCTO su un telefono](img/octo.png)

2. Con OCTO acceso questi quattro tasti del mixer aprono le sue pagine:

| Tasto | Manopole da 1 a 6 |
| --- | --- |
| PAN | voce 1, voce 2, voce 3, voce 4, filtro, risonanza |
| EFX | intona 1, 2, 3, 4, glide, deriva |
| AUX 1 | mod 1-2, mod 3-4, sorgente, forma, LFO sul filtro, velocità LFO |
| AUX 2 | attacco, rilascio, tempo delay, delay, distorsione, larghezza |

- **MUTE 1-4** in quelle pagine sono le voci: spia accesa, la voce suona. **LEVEL** resta al mixer.
- **LEVEL tenuto** quasi un secondo ridà le manopole al mixer mentre OCTO suona, e di nuovo a OCTO. Lampeggiano i tasti di chi le ha.
- **HOLD** acceso: le voci suonano sempre e ogni tasto della tastiera ne intona una, a turno. Spento: suonano finché tieni premuto.
- **Preset:** tocca il nome in alto. 16 banchi da 32, sulla microSD (`OCTO.BIN`, `OCTO02.BIN`…); i file sono gli stessi della L6max Extended. Il banco 2 ha già venti suoni. Si salva a registratore fermo.
- **MIDI** da MIDI IN o dalla porta Mixer Control, canale 8 (si cambia nella pagina dei preset): note, pedale, pitch bend, Program Change, CC 20-27 e 102-117.
- Se il processore è pieno OCTO toglie il delay, poi due voci, poi si spegne da solo.

## 9. Filtro dei canali

Un filtro da DJ per ogni canale. All'accensione del mixer è sempre spento.

1. **Tieni premuto FREQ** quasi un secondo: i filtri si accendono, la spia di FREQ lampeggia finché restano accesi, in qualunque pagina. Stesso gesto per spegnerli.
2. Nella pagina FREQ premi i **MUTE** dei canali da filtrare: spia accesa, il canale ha il filtro. La prima volta non ce l'ha nessuno.
3. Gira la manopola del canale. Al centro il filtro non c'è e la manopola si ferma; a sinistra toglie gli alti, fino al silenzio; a destra toglie i bassi.

Da sapere:

- Nelle altre pagine manopole e MUTE sono quelli di sempre e i filtri continuano a lavorare. Per cambiare la frequenza dei medi spegni i filtri.
- Nell'editor, alla voce «Filtro dei canali», scegli la **risonanza** (leggera, media, forte; di partenza media) e la **corsa della manopola** (normale, rapida, scattante; di partenza scattante).
- Canali e tagli si salvano con la scena, tenendo premuto il suo tasto. Le scene non accendono né spengono i filtri.
- Il filtro sta prima dell'EQ, vale anche per OCTO nel canale 6 e si sente nella registrazione MASTER. Le tracce dei singoli canali restano senza.

**MIDI OUT:** dal jack non escono più le note dei pad, le manopole e i cambi scena del mixer, che facevano suonare o cambiare suono al synth collegato. Al computer via USB arrivano sempre. Se li vuoi anche lì: editor, Opzioni, «Comandi del mixer su MIDI OUT».

**TAP:** due colpi a meno di 200 ms contano come uno, quindi il massimo è 300 BPM.

## 10. ORBITE, sei giri di nastro

Un sequencer senza passi né griglia. Ogni manopola è un giro di nastro: una luce corre nel suo cerchio e quando passa **in alto** succede qualcosa. I giri sono lunghi diversi, quindi l'insieme non si ripete quasi mai.

1. **Tieni premuto LOW** quasi un secondo: le manopole diventano i sei giri.
2. **PLAY/STOP** li fa partire e li ferma.
3. **LEVEL** ridà tutto al mixer. ORBITE continua a suonare: per fermarlo rientra e premi PLAY/STOP.

| Tasto | Cosa fa la manopola |
| --- | --- |
| PAN | il giro: al centro fermo, a destra avanti, a sinistra all'indietro; da un minuto a un quarto di secondo |
| EFX | cosa succede: nota, pad, apre il canale, muove il filtro, lancio nell'effetto |
| AUX 1 | che nota, che pad, oppure quanto |
| AUX 2 | quanto dura, da 50 ms a 25 secondi |
| HIGH | colpi per giro, da 1 a 9 |
| MID | caso: da sempre uguale a imprevedibile |
| LOW | attrazione: a destra i giri si attirano fino a cadere insieme, a sinistra scappano l'uno dall'altro |
| AUX 1 premuto ancora | la **voce**, qui sotto |

- **MUTE:** un tocco spegne o accende il giro; tenuto lo ferma come una mano sulla bobina. La spia si spegne un attimo a ogni colpo.
- **TAP** li riporta tutti in alto. **SCENE A, B e C** sono tre serie di giri, già pronte da cambiare. Si salvano da sole sulla microSD. FREQ resta ai filtri.
- **Il giro lavora sul suo canale.** «Apre il canale» lo tiene chiuso e lo apre a ogni passaggio; «muove il filtro» lo apre e lo richiude col filtro; «lancio» lo manda nell'effetto interno, anche con il livello a zero. A ORBITE fermo i canali tornano normali.
- **Le note** le suona la voce di ORBITE, nel canale 6 insieme a quello che ci è collegato, e vanno anche a MIDI OUT, canale 1. Se OCTO è acceso le suona lui, al posto dell'ingresso del canale 6. Nella pagina puoi scegliere solo il mixer o solo MIDI OUT.
- **La pagina** [L6 ORBITE](https://mongio.github.io/Editor-Lab/l6/orbite/) (o **ORBITE** nell'editor e in L6 Live) mostra le orbite: puoi afferrare un punto col dito e girarlo. In Opzioni ci sono 30 scale, la tonica, dove vanno le note e il canale MIDI. Si prova anche senza mixer.

![La pagina di ORBITE su un telefono](img/orbite.png)

**La voce.** In AUX 1 premi di nuovo AUX 1: la spia lampeggia e ogni manopola è un comando del suono. Vale per tutti e sei i giri e cambia con la serie A, B o C.

| Manopola | Comando | Da sinistra a destra |
| --- | --- | --- |
| 1 | MATERIA | legno, vetro, campana, gong, con tutto quello che sta in mezzo |
| 2 | TOCCO | martelletto, feltro, soffio, archetto |
| 3 | CODA | più corta o più lunga della durata del giro; al centro è quella |
| 4 | LUCE | scura, naturale al centro, chiara |
| 5 | FEDELTÀ | da sei risonanze pulite al suono completo, che pesa di più sul processore |
| 6 | USURA | nastro che ondeggia, si scurisce e satura |

Tutti e sei si possono muovere con gli LFO (capitolo 11). Con il MUTE tenuto, il suono di quel giro resta sospeso.

## 11. LFO, il mixer che si muove da solo

Sei onde che spostano manopole al posto tuo, attorno al punto in cui le hai lasciate. Spegnendo un LFO tutto torna esattamente dov'era.

1. **Tieni premuto HIGH** quasi un secondo: la spia HIGH lampeggia e le manopole diventano i sei LFO.
2. **MUTE** accende e spegne l'LFO di quella manopola. Di partenza ognuno muove il PAN del suo canale.
3. **Le manopole** regolano la **profondità**. Un tocco breve su **HIGH** passa alla **velocità**, un altro torna indietro.
4. Un qualunque altro tasto di pagina (PAN, LEVEL…) chiude. Gli LFO continuano.

Il resto si sceglie nell'editor, sezione **LFO**:

| Voce | Cosa puoi scegliere |
| --- | --- |
| Muove | un canale, il MASTER, TIMELAG, SCIA o la voce di ORBITE |
| Che cosa | pan, livello, AUX, mandata EFX, filtro, equalizzatore; su TIMELAG, SCIA e ORBITE i loro comandi |
| Forma | seno, triangolo, rampa su, rampa giù, quadra, a caso |
| A tempo | libera, oppure da 1/16 a 8 battute, anche terzine e puntati |

![La sezione LFO dell'editor](img/lfo.png)

- **Livello e mandate** scendono soltanto da dove li hai messi: un LFO non alza mai il volume. Con la manopola a zero non si sente niente.
- **Giro: MASTER e AUX** porta il canale in tondo fra quattro casse: due sul MASTER e due sull'AUX stereo, che deve essere acceso. Profondità al 100 % e forma «rampa su» per un giro completo e regolare. Se il suono va a zig-zag, scambia i cavi di AUX 1 e AUX 2.
- **Filtro** vuole il filtro acceso su quel canale (capitolo 9).
- **Il tempo** viene da TAP o dalla casella BPM. Se arriva un clock MIDI, dal jack MIDI IN o dal computer, comanda quello.
- **Scene:** gli LFO si salvano con la scena, tenendo premuto il suo tasto. Dall'editor puoi anche copiarli da una scena all'altra.
- Con ORBITE aperto HIGH serve a ORBITE: per gli LFO premi prima LEVEL.

## 12. Tutte le scorciatoie

«Tenuto» vuol dire circa un secondo, dove non c'è scritto altro.

**Da qualunque pagina**

| Gesto | Cosa fa |
| --- | --- |
| **LOW** tenuto | apre ORBITE |
| **HIGH** tenuto | apre e chiude la pagina LFO (non con ORBITE aperto) |
| **FREQ** tenuto | accende e spegne i filtri |
| **AUX 1 + AUX 2** tenuti 1,5 s | AUX stereo o mono |
| **LEVEL** tenuto, con OCTO acceso | manopole al mixer o a OCTO |
| **SEL** | Hall, Room, TIMELAG, Spring, SCIA, Delay, Echo |
| **TAP** | tempo di TIMELAG, SCIA e LFO |
| **SCENE** breve | richiama mixer, pad, effetto, filtri e LFO |
| **SCENE** tenuto | li salva |
| **REC + pad** | registra su quel pad |
| **Pad** in modo Pausa, tenuto | si ferma e torna all'inizio |

**ORBITE aperto**

| Gesto | Cosa fa |
| --- | --- |
| **PLAY/STOP** | fa partire e ferma i giri |
| **TAP** | tutti in alto insieme |
| **SCENE A, B, C** | le tre serie di giri |
| **MUTE** breve | giro acceso o spento |
| **MUTE** tenuto | ferma il giro con la mano, il suono resta sospeso |
| **PAN, EFX, AUX 1, AUX 2** | giro, cosa fa, nota o quanto, durata |
| **HIGH, MID, LOW** | colpi, caso, attrazione |
| **AUX 1** ancora | la voce: materia, tocco, coda, luce, fedeltà, usura |
| **FREQ** | la pagina dei filtri; PAN torna ai giri |
| **LEVEL** | esce, ORBITE continua |

**Pagina LFO (la spia HIGH lampeggia)**

| Gesto | Cosa fa |
| --- | --- |
| **Manopole** | profondità, oppure velocità |
| **HIGH** breve | passa da profondità a velocità |
| **MUTE** | LFO acceso o spento |
| **Un altro tasto di pagina** | esce, gli LFO continuano |

**Filtri accesi (la spia FREQ lampeggia)**

| Gesto | Cosa fa |
| --- | --- |
| **FREQ** breve | la pagina dei filtri |
| **Manopole** | al centro niente, a sinistra toglie gli alti, a destra i bassi |
| **MUTE** | filtro del canale sì o no |

**OCTO acceso**

| Gesto | Cosa fa |
| --- | --- |
| **PAN, EFX, AUX 1, AUX 2** | le sue quattro pagine (capitolo 8) |
| **MUTE 1-4** | le quattro voci |

**Installazione:** a mixer spento, **PLAY/STOP** tenuto e poi **POWER**.

**Spie:** HIGH lampeggia = pagina LFO. FREQ = filtri accesi. AUX 1 e AUX 2 insieme per un attimo = AUX stereo acceso. AUX 1 da sola = voce di ORBITE. TAP = tempo degli echi.

## 13. Se qualcosa non va

| Cosa vedi | Cosa fare |
| --- | --- |
| L'editor non trova la L6 | chiudi ZOOM L6 Editor, L6 Live e OCTO, ricollega il cavo; se non basta scegli la porta in fondo alla pagina |
| «La L6 è collegata, ma non risponde» | il mixer ha ancora il firmware Zoom: ripeti l'installazione |
| «Il file non è sulla scheda» | il campione è stato tolto o rinominato |
| I pad non si modificano | il mixer sta registrando, oppure la microSD è in uso dal computer |
| ZOOM L6 Editor mostra Room o Spring | è TIMELAG o SCIA: quell'editor non li conosce |
| Il mixer resta spento e buio | metti il `L6.BIN` originale sulla scheda con il lettore, stacca i cavi USB e togli le batterie, ricollega l'alimentazione e reinstalla |

Problemi: apri «Porte MIDI e registro» in fondo all'editor, premi **Copia il registro** e mandalo a Mario.
