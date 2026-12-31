# ECHO Cosmic Ray

**Dashboard desktop per la radiazione cosmica e il meteo spaziale.** Raccoglie i
dati pubblici dei neutron monitor della rete NMDB e di NOAA SWPC, li elabora e li
mostra in tempo quasi reale, con un atlante della rete mondiale e la riproduzione
degli eventi storici.

*Windows desktop dashboard for cosmic-ray and space-weather monitoring: NMDB
neutron monitors, GOES particles, solar wind, geomagnetic indices and a world
atlas of historical GLE and Forbush events. Rust + WinUI.*

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)
![Versione](https://img.shields.io/badge/versione-0.4.3-blue)
![Licenza](https://img.shields.io/badge/licenza-MIT-3DA639)
![Dati](https://img.shields.io/badge/dati-NMDB%20·%20NOAA%20·%20SILSO-2ea44f)

![Dashboard](docs/dashboard.png)

## Osservatorio web pubblico

[**ECHO Cosmic Ray online**](https://gmy77.github.io/ECHO-Cosmic-Ray/) (GitHub Pages).
Il sito statico (`index.html`, `web/`) rende accessibili senza installazione i
conteggi NMDB di Oulu e Roma, i protoni GOES e Kp NOAA, le serie storiche
NMDA con gli allineamenti distinti e il protocollo GCR/SEP-01. I grafici
si aggiornano autonomamente ogni cinque minuti. Il selettore luna/sole applica
il tema scuro o chiaro anche ai grafici e salva la preferenza nel browser;
fonti non disponibili e campioni
mancanti sono indicati senza sostituire i dati con simulazioni. I valori NMDB
sono medie a 5 minuti con almeno tre campioni validi; schede = ultimo dato grezzo.
Il sito non replica tutte le funzioni del programma desktop e non calcola una
separazione quantitativa SEP/GCR. È destinato a divulgazione e ricerca non commerciale.
Per avvio locale: `python -m http.server 8000` nella radice; test dei parser e
allineamenti storici: `node web/test.mjs`.

## Novità della versione 0.4.3

| Versione | Modifiche |
|---|---|
| **0.4.3** | Atlante: GLE allineati all’insorgenza UTC NMDB, Forbush al minimo negativo osservato; riferimenti distinti per maggio 2024 e buchi non interpolati. |
| 0.4.2 | Grafico del differenziale Oulu − Roma, scarto in punti percentuali, correlazione di Pearson e copertura delle medie sincronizzate. |
| 0.4.1 | Colori coerenti per le stazioni, legende e assi più leggibili, palette migliorata per dose e Atlante, statistiche GCR delle 24 ore e versione visibile nell'intestazione. |
| 0.4.0 | Nuova pagina Origine delle particelle, confronto temporale di protoni GOES e neutroni NMDB, tre soglie energetiche e spiegazione dei fenomeni SEP, GLE e Forbush. |

La serie differenziale confronta le variazioni percentuali di ciascuna stazione
rispetto al proprio riferimento. Ogni intervallo UTC di 30 minuti richiede
almeno 20 minuti di dati coincidenti. Un valore positivo indica una variazione
maggiore a Oulu, uno negativo a Roma; non misura una differenza assoluta di
flusso. La correlazione è calcolata solo con almeno 12 intervalli validi e
varianza non nulla in entrambe le serie: è un indicatore descrittivo, non una
prova di causalità. I riferimenti provvisori sono segnalati nell'interfaccia.

## Perché esiste

La radiazione cosmica al suolo è un termometro del Sole e del campo magnetico
terrestre. Quando il Sole si calma, i raggi cosmici aumentano; quando una nube di
plasma colpisce la magnetosfera, calano di colpo (effetto Forbush); quando un
brillamento accelera protoni fino a GeV, le stazioni polari registrano un picco
(GLE). Questi dati sono pubblici ma sparsi, in formati diversi e poco leggibili.
L'app li mette insieme in una finestra sola, con la stessa scala e lo stesso
orologio.

## La dashboard

- **Oulu e Roma al minuto**, con la variazione rispetto al minimo solare e alle
  ultime 24 ore; 30 giorni di medie orarie a confronto.
- **Differenziale Oulu − Roma**: variazione normalizzata in punti percentuali,
  medie sincrone su intervalli UTC di 30 minuti con almeno 20 campioni comuni,
  correlazione descrittiva e copertura degli intervalli.
- **Meteo spaziale**: Kp stimato e previsione a 3 giorni, X-ray GOES, protoni
  ≥10 MeV, vento solare, densità, Bz/Bt, Dst, F10.7, scale NOAA R/S/G e ultimi
  bollettini SWPC.
- **Profilo di dose per quota** (0–40 km) per la località scelta, confrontato con
  una zona polare e una equatoriale.
- **Mappa mondiale** dell'intensità al suolo con taglio di Störmer da dipolo
  inclinato.
- **Avvisi di Windows** con isteresi: tempeste G, tempeste di radiazione S,
  brillamenti R, cali di Forbush, possibili GLE, Bz fortemente negativo.
- **Storico orario in CSV** apribile con Excel (separatore `;`, virgola decimale).

## Origine delle particelle

La pagina dedicata confronta le ultime 24 ore su un asse temporale comune:

- **SEP / GOES**: flussi integrali di protoni ≥10, ≥50 e ≥100 MeV in pfu,
  con ultimo dato, orario UTC e massimo osservato nella finestra.
- **GCR / NMDB**: conteggi/s di Oulu e Roma e andamento percentuale rispetto
  ai rispettivi minimi solari (medie di cinque minuti, buchi non interpolati).
  Oulu è sempre ciano, Roma sempre ambra: gli ultimi valori, gli estremi
  delle 24 ore e il numero di intervalli validi sono evidenziati per stazione.
- **Interpretazione**: confronto visivo di possibili GLE e cali di Forbush.
  Il flusso GOES contiene anche un fondo e i neutron monitor possono rispondere
  a particelle solari molto energetiche: non si tratta di una separazione
  univoca per origine, né di percentuali sul totale.

## L'atlante dei raggi cosmici

Una pagina dedicata alla rete mondiale dei neutron monitor: **42 stazioni
NMDB**, con coordinate, quota e rigidità di taglio.

![Atlante](docs/atlante-mappa.png)

- **Mappa animata**: ogni punto è una stazione, colorata secondo la variazione
  percentuale dei conteggi. Il cursore scorre la settimana (o i 3 giorni
  dell'evento) e la riproduzione automatica va da 0,5× a 4×.
- **Eventi storici riproducibili**: GLE 66 (ottobre 2003), GLE 69 (gennaio 2005),
  GLE 71 (maggio 2012), GLE 74 (maggio 2024) e i cali di Forbush del giugno 1991,
  novembre 2003, giugno 2015, maggio 2024 e aprile 2023.
- **Heatmap stazioni × tempo**: 42 righe ordinate per rigidità, una colonna per
  passo. Si vede il fronte dell'evento scendere dalle stazioni polari a quelle
  equatoriali, e si vedono i buchi della rete.
- **Spettro di rigidità**: Δ% contro Rc in scala logaritmica, con il fit
  `Δ% = a − γ·ln(Rc)`. Nei GLE la risposta crolla alle alte rigidità (γ grande);
  nei Forbush resta piatta.
- **Eventi a confronto**: i nove eventi sovrapposti come mediana della rete e
  allineati a riferimenti differenti: inizio GLE UTC dal [catalogo NMDB](https://www.nmdb.eu/nest/gle_list.php) e minimo negativo della mediana osservata per i Forbush.
  La base per stazione resta quella delle prime sei ore della finestra; t = 0
  non significa variazione zero. L’asse mostra ±24 ore dal riferimento.
  Per maggio 2024 le due viste condividono intenzionalmente lo stesso asset:
  minimo FD **11 maggio 00:00 UTC** (mediana della rete nell’asset a 10 minuti: circa −11,21%), inizio GLE74
  **11 maggio 01:50 UTC** (catalogo NMDB, preliminare), 110 minuti dopo.
  Il GLE si sovrappone al recupero del Forbush: la mediana della rete non è
  una separazione quantitativa SEP/GCR. Riferimento scientifico:
  [Unusual Forbush Decreases and Geomagnetic Storms (2024)](https://doi.org/10.3390/atmos15091033).
- **Piccoli multipli**: una curva per stazione, ordinate per rigidità di taglio
  crescente; un clic evidenzia la stazione sulla mappa.
- **Ciclo solare dal 1964**: variazione mensile di Oulu contro il numero di
  macchie solari SILSO.

![Confronto eventi e ciclo solare](docs/atlante-confronto.png)

## Ricerca sperimentale — ECHO GCR/SEP-01

Obiettivo: stimare il fondo galattico durante un GLE e analizzare il residuo
nei neutron monitor, senza confondere il recupero di un Forbush con un aumento
solare. **Il modello del fondo non deve utilizzare i campioni dell'aumento GLE
né il flusso GOES dell'evento per essere costruito o selezionato.**

Il [protocollo scientifico GCR/SEP-01](docs/GCR-SEP-01.md) descrive le ipotesi
concorrenti, i modelli candidati, la separazione temporale dei dati, il confronto
indipendente con GOES e stazioni a diversa rigidità, l'incertezza predittiva e i
criteri di validazione falsificabili. Il caso pilota è maggio 2024.

**Stato:** allineamento temporale dell'Atlante implementato nella 0.4.3;
separazione quantitativa SEP/GCR, acquisizione storica GOES, stima del fondo e
validazione statistica sono ancora sperimentali (OPEN). Non sono funzionalità
operative della 0.4.3 e non costituiscono risultati scientifici già verificati.

## Installazione

L'eseguibile è autosufficiente: mappa, loghi, eventi storici e istantanea della
rete sono incorporati. Non serve installare nulla.

1. scarica un pacchetto pubblicato nella sezione [Releases](https://github.com/gmy77/ECHO-Cosmic-Ray/releases), oppure compila il sorgente della versione corrente seguendo le istruzioni di build;
2. avvia l'eseguibile. Al primo avvio la dashboard scarica i dati; senza rete
   mostra quello che ha già dentro. Le build e i backup locali in `dist/` non
   sono versionati nel repository.

I dati raccolti finiscono in `%APPDATA%\ECHO Cosmic Ray\` (pulsante **Cartella
dati** in fondo alla finestra):

| File | Contenuto |
|---|---|
| `impostazioni.txt` | località, quota, notifiche attive/spente |
| `storico_orario.csv` | una riga per ora: Oulu/Roma, % dal minimo solare, Kp max, X-ray max, protoni max, vento, Bz min, Dst |

## Build

```powershell
cargo test --release
cargo build --release
```

Serve Rust stabile su Windows (edition 2021). L'exe esce in `target\release` e
funziona da solo. L'icona e i metadati di versione sono incorporati da `build.rs`
(`winresource`).

## Architettura

```text
cosmic-ray-dashboard/
├─ src/
│  ├─ main.rs        # componente, pagine, messaggi, ciclo di aggiornamento
│  ├─ api.rs         # fonti, cadenze, download in parallelo, parsing
│  ├─ state.rs       # serie unite, modulazione, Forbush, GLE
│  ├─ origins.rs     # confronto SEP/GCR, grafici e statistiche per stazione
│  ├─ alerts.rs      # eventi con isteresi, notifiche, storico CSV
│  ├─ charts.rs      # grafici della dashboard
│  ├─ model.rs       # modello fisico, località, scale NOAA, mappa
│  ├─ atlas.rs       # stazioni, formato binario, eventi, serie solare
│  ├─ atlas_draw.rs  # bitmap: piccoli multipli, heatmap, spettro, eventi
│  └─ atlas_ui.rs    # pagina Atlante: stato, mappa, pannelli
├─ assets/           # icona, mappa, loghi, dati dell'atlante (assets/atlas)
├─ tools/            # pipeline dati (atlas_build.py), icona, mappa
├─ docs/             # screenshot
├─ build.rs
└─ Cargo.toml
```

Scelte tecniche che valgono la pena di essere dette:

- **Bitmap disegnate a mano** (canvas RGB + font 3×5) per i grafici densi:
  centinaia di linee ridisegnate a ogni fotogramma non reggono, una bitmap sì.
- **Formato binario compatto `NMDA`** per gli eventi: intestazione con stazione,
  passo e istante iniziale, poi `f32` riga per riga, `NaN` per i buchi. Nove
  eventi e l'istantanea della rete stanno in pochi megabyte dentro l'exe.
- **Finestre evento da 3 giorni a 10 minuti**, base = mediana delle prime 6 ore.
- **Download parallelo con cadenze indipendenti**: una fonte lenta non blocca le
  altre, e una fonte che fallisce riprova dopo 2 minuti.

## Dati, cadenze, rete

| Fonte | Dato | Cadenza |
|---|---|---|
| NMDB | Oulu e Roma al minuto | 2 min |
| NMDB | medie orarie 30 giorni | 1 h |
| NMDB | rete completa per l'atlante | 30 min |
| NOAA SWPC | Kp, vento solare, IMF | 2 min |
| NOAA SWPC | X-ray GOES, protoni ≥10/50/100 MeV (24 h) | 3–5 min |
| NOAA SWPC | scale, bollettini, Dst, F10.7 | 10 min – 6 h |
| SILSO | macchie solari mensili | incluso negli asset |

NMDB non è raggiungibile da tutte le reti. Le richieste passano quindi da un
piccolo **Cloudflare Worker** che inoltra solo `/nest/draw_graph.php`, estrae la
tabella ASCII e la tiene in cache 60 secondi; se non risponde, l'app prova la
connessione diretta e poi un reader pubblico.

Poiché NMDB conserva solo 7 giorni, un secondo Worker salva **ogni ora** le
misure delle 42 stazioni in un bucket R2 dedicato (`rete/AAAA/MM/GG/HH.json`,
lettura con `GET /archive?giorno=AAAA-MM-GG`). L'archivio cresce da solo e
servirà a estendere la finestra dell'atlante oltre la settimana.

## Metodo e limiti

- **Riferimenti fissi**: Oulu, minimo solare 114,07 conteggi/s (dicembre 2009);
  Roma, 129,16 (dicembre 2020). Per Roma si usano solo i dati dopo il salto
  strumentale dell'agosto 2017.
- **Dose**: ancore UNSCEAR/ICRU per Rc ≈ 5 GV, interpolazione log-lineare,
  effetto della latitudine crescente con la quota. **Non è una misura
  dosimetrica.**
- **Mappa**: taglio di Störmer da dipolo inclinato; non include le anomalie
  locali del campo (per esempio l'Atlantico meridionale).
- Le variazioni si calcolano su medie a 30–60 minuti: il dato al minuto è
  rumoroso (circa ±1,5%).
- La copertura storica è disomogenea: nel 1991 la rete era molto più piccola.
  Dove i dati mancano, l'app lo dice invece di interpolare.

## Ringraziamenti

Un grazie a chi misura, conserva e condivide questi dati:

- **NMDB** ([www.nmdb.eu](https://www.nmdb.eu)) — rete dei neutron monitor
- **Università di Oulu, Osservatorio di Sodankylä** ([cosmicrays.oulu.fi](https://cosmicrays.oulu.fi)) — neutron monitor di Oulu
- **Osservatorio SVIRCO, INAF-IAPS, Università Roma Tre** — neutron monitor di Roma
- **NOAA SWPC** ([swpc.noaa.gov](https://www.swpc.noaa.gov)) — Kp, GOES, vento solare, F10.7, scale, bollettini
- **WDC for Geomagnetism, Kyoto** ([wdc.kugi.kyoto-u.ac.jp](https://wdc.kugi.kyoto-u.ac.jp)) — indice Dst
- **SILSO, Royal Observatory of Belgium** ([sidc.be/silso](https://www.sidc.be/silso/)) — numero mensile di macchie solari
- **Natural Earth** ([naturalearthdata.com](https://www.naturalearthdata.com)) — linee di costa, dominio pubblico

Riconoscimento richiesto da NMDB:

> We acknowledge the NMDB database (www.nmdb.eu), founded under the European
> Union's FP7 programme (contract no. 213007), and the PIs of individual neutron
> monitors at: Oulu (Sodankylä Geophysical Observatory of the University of Oulu,
> Finland) and Rome (SVIRCO Observatory, INAF/IFSI-UniRomaTre, Italy) for
> providing data.

ECHO Cosmic Ray è un progetto personale, non affiliato né approvato dagli enti
citati. I loghi servono solo a riconoscere la provenienza dei dati.

## Avvertenze

- I dati vengono da servizi pubblici: disponibilità, latenza e formato possono
  cambiare senza preavviso.
- Le informazioni hanno scopo informativo e divulgativo. Per valutazioni
  operative, sanitarie o di radioprotezione servono fonti e strumenti
  certificati.

## Licenza

Rilasciato sotto licenza **MIT**: puoi usare, modificare e ridistribuire il
codice, anche commercialmente, tenendo il copyright e il testo della licenza.
Vedi [LICENSE](LICENSE).

Copyright (c) 2026 **PIGNOLO GIMMY**.

I dati appartengono ai rispettivi enti (NMDB e i singoli osservatori, NOAA SWPC,
WDC Kyoto, SILSO): la licenza MIT riguarda il codice di questa applicazione, non
i dati che scarica.
