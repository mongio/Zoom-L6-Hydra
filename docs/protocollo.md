# Messaggi dell'editor

`F0 52 00 00 4D <comando> … F7` sulla porta Editor. Numeri a 14 bit: sette bassi prima. «…8» = byte impacchettati sette in otto.
Scena: 0 A, 1 B, 2 C, 3 adesso. 7F (o 3FFF) = lascia com'è.
Cartella: 0-3 PAD1-PAD4, 4 COMUNE, 7F ovunque. Versione dei messaggi: 2 (dalla 0.2).

| Comando | Dal computer | Risposta |
| --- | --- | --- |
| `00` | – | versione messaggi (2), 0B, versione 0, 2 |
| `10` stato | – | stereo, pad seguono, cambio, uno alla volta, scena, scene salvate, scheda + 2·registra, file mancanti, 4 pad (0 fermo 1 suona 2 pausa), 3 «insieme» delle scene, 6 × (AUX 1, AUX 2, mute) |
| `11` opzione | 0 stereo / 1 pad seguono / 2 cambio (0 ferma 1 sfuma 2 sfuma e riparte), valore | stato |
| `12` leggi | scena, pad | scena, pad, tipo (0 lascia 1 nessuno 2 file), trovato, livello, modo, fade in (14), fade out (14), mandata, cartella, nome UTF-16…8 |
| `13` scrivi | scena, pad, tipo, livello, modo, fade in, fade out, mandata, cartella, nome…8 | scena, pad, esito (0 fatto 1 manca 2 formato 3 scheda 4 registra 5 non valido 6 da convertire) |
| `14` file | primo (14) | fino a 4: numero (14), quanti (14), cartella, nome…8 |
| `15` suona | pad, 1/0 | – |
| `16` insieme | scena, 0/1/7F | stato |
| `17` AUX | canale 0-5, AUX 0-1, valore | – |
| `18` converti | cartella, 1 copia / 2 al posto, nome…8 | esito, cartella, nome…8 del file a 48 kHz (dopo la conversione, anche minuti) |
