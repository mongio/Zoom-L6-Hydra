# Messaggi dell'editor

`F0 52 00 00 4D <comando> … F7` sulla porta Editor. Numeri a 14 bit: sette bassi prima. «…8» = byte impacchettati sette in otto.
Scena: 0 A, 1 B, 2 C, 3 adesso. 7F (o 3FFF) = lascia com'è.
Cartella: 0-3 PAD1-PAD4, 4 COMUNE, 7F ovunque. Versione dei messaggi: 3 (dalla 0.3).

| Comando | Dal computer | Risposta |
| --- | --- | --- |
| `00` | – | versione messaggi (3), 0B, versione 0, 4 |
| `10` stato | – | stereo, pad seguono, cambio, uno alla volta, scena, scene salvate, scheda + 2·registra, file mancanti, 4 pad (0 fermo 1 suona 2 pausa), 3 «insieme» delle scene, 6 × (AUX 1, AUX 2, mute), effetto (0 Hall 1 Room 2 Spring 3 Delay 4 Echo), nostri (bit 0 TIMELAG al posto di Room, bit 1 SCIA al posto di Spring); dalla 0.5 anche tempo in ms (14 bit, 0 = effetto Zoom), ms dall'ultima battuta (14 bit), segno (14 bit: cambia quando cambiano i pad o i file) |
| `1A` tasto (dalla 0.5) | tipo (0 scena, 1 pad), numero, 1 giù / 0 su | nessuna. Una scena mai salvata si ignora, non si salva mai da qui. Un pad tenuto giù si lascia da solo dopo 1,5 s senza messaggi |
| `1B` OCTO (dalla 0.9) | niente = com'è; `0` spento/acceso; `1` indice, valore (14 bit); `2` preset; `3` voce, giù/su; `4` manopole a OCTO; `5` HOLD; `6` nota, giù/su; `7` pagina 0-3; `8` canale MIDI (0 spento, 17 tutti) | acceso (2 = spento da solo), alleggerimento, per mille di processore, blocco audio, massimo e OCTO (14 bit), preset, 20 valori, 4 note in decimi di semitono (14 bit), bit manopole/HOLD/modificato, pagina (0 = mixer), voci che suonano, ultimo valore girato e contatore, banco aperto, banco del preset, canale MIDI, contatore del banco, nome (8 lettere) |
| `1C` preset di OCTO (dalla 0.9) | niente = nomi; `1` posto, nome = salva; `2` posto = svuota; `3` banco | nomi: due messaggi `0`, metà, banco, 16 × 8 lettere (0 = vuoto); il resto: cosa, esito (0 fatto, 1 manca la scheda, 2 registratore in uso, 3 errore, 4 non valido) |
| `1D` filtri (dalla 0.10) | niente = com'è; `0` spenti/accesi; `1` canale 0-5, posto 0-127, usato 0/1; `2` risonanza 0-2, corsa 0-2; `3` mixer su MIDI OUT 0/1 | accesi, risonanza, corsa, MIDI OUT, 6 × (posto, usato). Posto 64 = aperto, sotto LP, sopra HP |
| `1E` ORBITE (dalla 0.11) | niente = com'è; `0` ferma/suona; `1` giro 0-5, valore 0-7, numero (+64 per giro e attrazione); `2` serie 0-2; `3` tutti in alto; `4` giro, mano giù/su; `5` giro, spostamento (14, +8192, un giro intero = 8192); `6` opzione (0 scala 1 uscita 2 canale 3 tonica), numero; `8` comando della voce 0-5, 0-127 (dalla 0.12); `7` pagina 1-7, 9 = voce, 0 = chiudi | suona, pagina (0 chiuso, 8 altra), serie, scala, uscita (1 OCTO + 2 MIDI OUT), canale (0 uno per giro), tonica, giri tenuti, ultimo mosso, conto, OCTO, per mille di processore (14), 6 × posizione (14), 6 × (giro+64, cosa fa, valore, durata, colpi, caso, attrazione+64, acceso); dalla 0.12 in fondo i 6 comandi della voce (materia, tocco, coda, luce, fedeltà, usura) e gli stessi con gli LFO |
| `1F` LFO (dalla 0.12) | `0` serie (0-2 scene, 3 adesso) = leggi; `1` serie, LFO 0-5, valore 0-6, numero; `2` da, a = copia; `3` ms della battuta (14); `4` pagina: 0 chiudi, 1 profondità, 2 velocità | serie, salvata, tempo da (0 TAP 1 MIDI IN 2 computer), ms battuta (14), pagina, 6 × (canale 0-5 / 6 MASTER / 7 TIMELAG / 8 SCIA / 9 voce di ORBITE, destinazione, forma, velocità, sync 0-13, profondità 0-100, acceso, onda, fase) |
| `11` opzione | 0 stereo / 1 pad seguono / 2 cambio (0 ferma 1 sfuma 2 sfuma e riparte), valore | stato |
| `12` leggi | scena, pad | scena, pad, tipo (0 lascia 1 nessuno 2 file), trovato, livello, modo, fade in (14), fade out (14), mandata, cartella, nome UTF-16…8 |
| `13` scrivi | scena, pad, tipo, livello, modo, fade in, fade out, mandata, cartella, nome…8 | scena, pad, esito (0 fatto 1 manca 2 formato 3 scheda 4 registra 5 non valido 6 da convertire) |
| `14` file | primo (14) | fino a 4: numero (14), quanti (14), cartella, nome…8 |
| `15` suona | pad, 1/0 | – |
| `16` insieme | scena, 0/1/7F | stato |
| `17` AUX | canale 0-5, AUX 0-1, valore | – |
| `18` converti | cartella, 1 copia / 2 al posto, nome…8 | esito, cartella, nome…8 del file a 48 kHz (dopo la conversione, anche minuti) |
| `19` effetti | niente = leggi; 0, posto (0 Room 1 Spring), scelta di SEL (0 tutti e due 1 originale 2 nuovo); 1, effetto, nuovo 0/1; 2, posto, parametro 0-7, valore (14) | effetto, nostri, 2 scelte di SEL, 8 valori di TIMELAG (14), 8 di SCIA (14) |

Valori: TIMELAG tempo 20-3400 ms, ripetizioni, tono, usura, saturazione 0-100, ping-pong 0/1, larghezza 0-50, hold 0/1.
SCIA tempo 20-2000 ms, ripetizioni, tono eco, decadimento, smorzamento 0-100, dimensione 50-150, modulazione, da eco a riverbero 0-100.
