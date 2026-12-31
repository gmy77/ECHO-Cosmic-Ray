# ECHO GCR/SEP-01 — Stima indipendente del fondo galattico durante un GLE

**Protocollo proposto · 31 dicembre 2026 · Stato OPEN**

Documento di ricerca preliminare, non un algoritmo operativo né una dimostrazione di separazione fisica delle particelle. La versione 0.4.3 implementa soltanto l'allineamento temporale distinto degli eventi e le relative didascalie nell'Atlante.

## 1. Domanda scientifica e caso pilota

Un neutron monitor (NM) misura neutroni secondari dell'atmosfera. Il conteggio dipende dallo spettro e dalla direzione dei primari, dalla risposta del rivelatore, dall'altitudine e dalla trasmissione geomagnetica. Durante un GLE, il segnale di origine solare può sovrapporsi al fondo galattico già depresso da un Forbush. La ripresa del fondo può imitare un aumento solare.

Nel dataset `assets/atlas/events/event_may2024.bin` (NMDB, 10 minuti, 9–12 maggio 2024), i due riferimenti sono distinti:

| Riferimento | UTC | Origine |
|---|---|---|
| Minimo del Forbush | 11 maggio, 00:00 | Minimo della statistica mediana della rete nell'asset incorporato, circa −11,21% rispetto alla base per stazione delle prime sei ore |
| Inizio GLE74 | 11 maggio, 01:50 | Catalogo NMDB, valore preliminare |
| Scarto | 110 min | Differenza temporale, non misura di propagazione o di causalità |

I due eventi condividono intenzionalmente lo stesso dataset, ma non lo stesso riferimento. Il minimo è quello osservato nella finestra disponibile, non necessariamente il minimo fisico universale. La statistica di rete usa il valore centrale superiore per un numero pari di campioni (convenzione dell'Atlante); eventuali nuove analisi dovranno dichiarare la propria convenzione. La copertura delle stazioni può cambiare. Il GLE74 durante il recupero Forbush e la tempesta geomagnetica è un caso documentato [1–3].

## 2. Regola primaria: nessuna contaminazione del fondo

Per ogni stazione i e istante t, in unità coerenti (conteggi/s oppure punti percentuali rispetto a un riferimento predefinito):

`Y_i(t) = B_i(t) + S_i(t) + E_i(t)`

- `Y`: osservazione NM corretta per la pressione quando disponibile.
- `B`: conteggio atteso in assenza del GLE (fondo controfattuale, incluso recupero Forbush e risposta geomagnetica modellabile).
- `S`: contributo solare residuo nel conteggio, non direttamente flusso SEP primario.
- `E`: rumore statistico, anisotropia e altri effetti non modellati; il residuo non è quindi automaticamente tutto solare.

**Prima di osservare la finestra di test:** predefinire cutoff temporale, finestre, stazioni, normalizzazione, modelli, parametri, criteri di esclusione, metrica e orizzonte di previsione. Il cutoff deve precedere l'arrivo plausibile delle particelle, con margine conservativo e test di sensibilità. Per GLE74 l'onset NMDB è preliminare: non si assume che ogni dato precedente sia certamente privo di SEP. Confrontare cutoff più anticipati e dichiarare l'eventuale scarsità di dati della fase di recupero.

- Nessun campione NM del GLE entra nel fit, nella selezione degli iperparametri, nel detrending o nella normalizzazione del fondo.
- Nessun dato GOES dell'evento viene usato per scegliere il modello o migliorare il fit. GOES è riservato al confronto dopo il congelamento dei risultati.
- I dati post-evento non entrano nella previsione primaria. Una ricostruzione retrospettiva basata su finestre esterne al GLE potrebbe essere uno studio secondario, separato e dichiarato, non sostituisce il test primario.
- Le stazioni ad alta rigidità non sono controlli certamente immuni ai SEP; non usare i loro conteggi durante il GLE per addestrare il fondo primario.

Calcolare `R_i(t) = Y_i(t) - B_hat_i(t)`. Mantenere anche residui negativi e mancanti; non selezionare solo i positivi. Archiviare previsione congelata, versione del modello, cutoff, lista campioni del fit e hash dei dati, prima del confronto con il GLE.

## 3. Ipotesi concorrenti e soluzioni candidate

- **H0:** il residuo è compatibile con recupero Forbush, variazione della trasmissione geomagnetica, anisotropia e rumore.
- **H1:** rimane un eccesso temporale coerente con un contributo solare ad alta energia, oltre l'incertezza del fondo, confermato da evidenza indipendente.

| Modello | Metodo | Limite |
|---|---|---|
| A | Recupero esponenziale (asintoto, ampiezza e costante di tempo vincolati dai dati pre-evento e dai controlli storici) | Pochi campioni del recupero rendono i parametri non identificabili; non imporre il modello se il recupero non è osservabile |
| B | Estrapolazione robusta locale, ad esempio regressione Huber a pendenza limitata selezionata sui controlli | Una pendenza locale può divergere a lungo termine; usare orizzonti di previsione brevi |
| C, opzionale | Modello gerarchico/state-space per rigidità e stazione, addestrato su altri eventi, senza dati NM nell'intervallo bersaglio | Maggiore complessità, necessita più eventi e verifica indipendente; usare covariate geomagnetiche solo con disponibilità e regole predefinite |

Confrontare con un riferimento semplice di persistenza dell'ultimo livello pre-evento. Non scegliere il modello perché il residuo durante GLE74 appare simile a GOES. Se nessun modello è affidabile, risultato **indeterminato**.

## 4. Incertezza

Costruire intervalli **predittivi**, non soltanto intervalli di confidenza dei parametri: includere rumore di misura, incertezza della previsione, distanza temporale dal cutoff, variabilità tra modelli e tra stazioni. Considerare la dipendenza temporale (bootstrap a blocchi o un modello del rumore correlato) e la correlazione fra stazioni. Calibrare la copertura nominale del 95% su eventi tenuti fuori dall'addestramento, per orizzonte e gruppi di rigidità. Se i controlli sono troppo pochi, dichiarare la copertura non verificata e allargare o non mostrare l'intervallo come calibrato.

Visualizzazione proposta: conteggio osservato, fondo previsto congelato, banda predittiva, residuo con intervallo, cutoff e onset UTC, campioni mancanti e copertura. Dichiarare separatamente il contributo di incertezza sistematica, in particolare la rigidità effettiva durante la tempesta. Non presentare percentuali di SEP/GCR del flusso primario, né probabilità di origine, senza modello di risposta fisico e valida calibrazione.

## 5. Validazione falsificabile (prima dell'integrazione nell'app)

| Test | Disegno | Esito da registrare |
|---|---|---|
| V1 — Integrità e assenza di leakage | Test automatico che modifica/elimina i campioni nel periodo GLE e i valori GOES lasciando invariato il training; il fondo congelato deve rimanere identico e i timestamp del training devono precedere il cutoff. | TRUE / FALSE |
| V2 — Controlli negativi | Forbush storici senza GLE, verificati indipendentemente; nascondere finestre di recupero simili per durata e profondità. Leave-one-event-out: ogni evento escluso sia dal fit sia dalla scelta dei parametri. Confrontare MAE/RMSE, bias, copertura e falsi allarmi con la persistenza. | OPEN finché non disponibili controlli sufficienti |
| V3 — Iniezioni sintetiche | Sommare segnali noti con varie ampiezze, durate e ritardi alle finestre di test dei controlli, dopo congelamento del modello. Misurare recupero dell'ampiezza, area e tempo di massimo, falsi positivi e sensibilità in funzione del rumore. | OPEN; non sostituisce la validazione sulla realtà |
| V4 — GLE74 | Confrontare il residuo congelato con GOES storico, stazioni indipendenti e condizioni geomagnetiche, senza riaddestramento. Confronti in UTC su intervalli sincronizzati; differenze temporali e incertezze dichiarate. | OPEN |
| V5 — Robustezza | Ripetere con cutoff più anticipati, diverse finestre pre-evento, gruppi di rigidità e rimozione di singole stazioni. Nessun tuning usando il segmento GLE; confronto di sensibilità, non selezione a posteriori del risultato più favorevole. | OPEN |

Criteri preliminari da preregistrare prima delle prove: la copertura e i falsi allarmi devono essere compatibili con le soglie nominali sui controlli (inclusa la loro incertezza campionaria); l'errore predittivo deve migliorare la persistenza; nelle iniezioni, stimare la soglia per cui la sensibilità è almeno 80% al tasso di falsi allarmi prescelto, senza assumere che sia raggiungibile. Un singolo punto oltre la banda al 95% non basta per attribuire causalità: per una decisione ad evento servono soglie di durata/coerenza tra stazioni calibrate sui controlli e correzione per i confronti multipli. Per GLE74 non esiste una verità osservabile del fondo controfattuale: validare la plausibilità e riportare l'intervallo, non un'asserita separazione esatta.

## 6. Confronto indipendente con GOES e rigidità

Acquisire dati storici NOAA NCEI per GOES-16, SGPS, maggio 2024 (si possono confrontare canali di protoni ad alta energia, inclusi quelli integrali disponibili con unità e qualità dichiarate). Verificare strumento/satellite, qualità e definizione temporale dei campioni prima di aggregarli; non sommare canali integrali sovrapposti. GOES misura flussi in orbita, mentre NM misura una risposta atmosferica a primari di energia e direzione diverse: non sono la stessa unità. Confrontare tempi, andamento e correlazioni con lag predefiniti; la correlazione non basta a dimostrare causalità. Usare Kp/Dst e informazioni sulla trasmissione geomagnetica per discutere l'ipotesi alternativa. Le fonti storiche NOAA ufficiali sono indicate in [4].

| Stazione | Rc nominale nel catalogo interno (GV) | Ruolo indicativo |
|---|---:|---|
| DOMC (Dome C) | 0,01 | Polare |
| OULU (Oulu) | 0,81 | Polare, riferimento |
| MOSC (Mosca) | 2,43 | Intermedia |
| ROME (Roma) | 6,27 | Medio-alta |
| ATHN (Atene) | 8,53 | Alta |

Valori nominali dell'Atlante, non calcoli della rigidità effettiva in tempesta; ogni stazione è soggetta a disponibilità dei campioni. Altitudine, differenze di monitor e anisotropia possono modificare la risposta; non inferire spettro energetico da una sola coppia di stazioni.

## 7. Stato e prossime operazioni

- TRUE: asset storico NMDB e riferimenti distinti nella v0.4.3; regression test di allineamento passato.
- OPEN: acquisizione GOES storico e relativa qualità; selezione controlli Forbush indipendenti; modelli del fondo; V1–V5; intervalli calibrati e interpretazione fisica.
- OPEN: schermata sperimentale dedicata solo dopo validazione; esportazione CSV di osservato, fondo, limiti, residuo, stazione e timestamp UTC, con provenienza dei dati e parametri congelati.

## Fonti

1. [NMDB — catalogo GLE e intervalli di baseline](https://www.nmdb.eu/nest/gle_list.php).
2. [Unusual Forbush Decreases and Geomagnetic Storms on 24 March, 2024 and 11 May, 2024](https://doi.org/10.3390/atmos15091033), Atmosphere (2024).
3. [The Solar and Geomagnetic Storms in 2024 May: A Flash Data Report](https://doi.org/10.3847/1538-4357/ad9335), The Astrophysical Journal (2024); [Features of Ground Level Enhancement (GLE #74) Event on 11 May 2024](https://doi.org/10.1029/2026JA035375).
4. [NOAA NCEI — GOES-R SEISS](https://www.ncei.noaa.gov/products/goes-r-space-environment-in-situ); [migrazione archivi verso SPOT](https://www.ncei.noaa.gov/node/9756).
