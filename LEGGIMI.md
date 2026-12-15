# OCRoid

[English](README.md)

OCRoid legge il testo da foto e scansioni di documenti, senza internet e senza mandare niente a nessuno. È pensato per l'italiano: lettere accentate, euro, numeri e documenti da ufficio.

## Cosa fa

1. Raddrizza la pagina se è girata di 90, 180 o 270 gradi.
2. Trova le righe di testo.
3. Le legge con un modello piccolo addestrato da noi su testi italiani.
4. Le righe di cui non è sicuro le rilegge con un modello più grande.
5. Rimette le righe nell'ordine di lettura, anche su due colonne o con tabelle semplici.

Tutto gira sul processore, senza scheda video. Una pagina richiede circa 2 secondi su un PC normale, con un solo thread.

## Come si usa

```
ocroid-cli pagina.jpg
ocroid-cli --lines pagina.jpg   # una riga per casella, con confidenza e coordinate
ocroid-cli --json pagina.jpg    # JSON, per altri programmi
ocroid-cli --fast pagina.jpg    # più veloce, senza rilettura
```

Da Rust:

```rust
let mut ocr = ocroid::Ocroid::new(ocroid::Config::from_dir("models"))?;
let pagina = ocr.read_path("pagina.jpg")?;
println!("{}", pagina.text);
```

## Quanto è preciso

Sulle nostre 175 pagine di prova (documenti moderni) sbaglia il 5,7% delle parole; il modello di partenza ne sbaglia il 6,5%. Sui libri antichi di Wikisource sbaglia circa 2 caratteri su 100. Dettagli in `models/MODELLI.md`.

## Limiti

- Pagine molto curve o in ombra: qualche riga si legge male. Il raddrizzamento delle pagine curve non c'è ancora.
- Tabelle complesse e scrittura a mano: non ancora.

## Licenze

- Codice: GNU GPL 3.0 o successiva (`LICENSE`, in breve in `LICENZA.md`). Chi distribuisce una versione modificata deve pubblicarne il codice.
- Modelli: Apache-2.0 (`models/LICENSE-APACHE`), elenco e origine in `models/MODELLI.md`. Derivano da PaddleOCR.
