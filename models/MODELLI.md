# Modelli inclusi

Tutti i modelli qui sono Apache-2.0 (`LICENSE-APACHE`). Il codice di OCRoid ha un'altra licenza, la GPL-3.0 o successiva (`../LICENSE`). Il repository di PaddleOCR non contiene un file NOTICE da riportare; i crediti sono in `../NOTICE`.

| File | Ruolo | Origine | Licenza | Byte | SHA-256 |
|---|---|---|---|---|---|
| `det.onnx` | rilevamento righe | PaddlePaddle/PP-OCRv6_tiny_det_onnx (Hugging Face), `inference.onnx` | Apache-2.0 | 1.780.590 | 193bab7a04fca699a6c82e6abb5b81bdb28177f0abd4062552b04908dafb19f8 |
| `doc_ori.onnx` | orientamento pagina | PaddlePaddle/PP-LCNet_x1_0_doc_ori_onnx, `inference.onnx` | Apache-2.0 | 6.788.069 | af9a0a4f317ff0709ce752067807f819cb15d883f8ecad89f28df1c6ee2d9c92 |
| `latin_rec.onnx` | rilettura righe incerte | PaddlePaddle/latin_PP-OCRv5_mobile_rec_onnx, `inference.onnx` | Apache-2.0 | 8.042.023 | 7888113072263cb471b93f66dd5e2ad70548dc526fa1ace760d0d973dd121498 |
| `latin_rec_dict.txt` | dizionario di `latin_rec.onnx` (836 caratteri) | estratto da `inference.yml` dello stesso repository | Apache-2.0 | 2.616 | ccbcc45730b3fbbd9050c5bc74db6a99067141ef1035e3d14889a84a6b9b1aff |
| `tiny_rec_ocroid.onnx` | lettura righe (recognizer di OCRoid) | PP-OCRv6_tiny_rec (PaddlePaddle, Apache-2.0) ri-addestrato da noi: vedi sotto | Apache-2.0 (opera derivata) | 4.462.639 | cb3294ca18984bd2d936843a023376b7dc9741ed2ba7ebf1f7d21edf2c254a22 |
| `tiny_rec_dict.txt` | dizionario di `tiny_rec_ocroid.onnx` (6.904 caratteri) | estratto da `inference.yml` di PaddlePaddle/PP-OCRv6_tiny_rec_onnx | Apache-2.0 | 27.156 | c5cbe34ef40c29c4df07ed012bf96569cb69a2d2a01a07027e9f13cb832bd9cd |

Nei dizionari manca lo spazio: il modello lo ha come ultima classe, dopo il blank iniziale.

## Scheda del recognizer di OCRoid (`tiny_rec_ocroid.onnx`)

- **Base:** pesi pre-addestrati ufficiali di PP-OCRv6_tiny_rec (Apache-2.0), fine-tuning con PaddleOCR 3.8.0 ed esportazione in ONNX con la stessa architettura e lo stesso dizionario dell'originale.
- **Dati di addestramento, tutti con licenza che permette la redistribuzione del modello:**
  - righe sintetiche generate da noi con font SIL Open Font License 1.1 (Arimo, Tinos, Cousine, Carlito, Caladea, Open Sans, Noto Sans/Serif, Lato, Source Sans 3, Source Serif 4, Merriweather, PT Sans/Serif, IBM Plex);
  - righe ritagliate da pagine vere degli stessi PDF di dati.gov.it, etichettate da `latin_rec.onnx` (latin_PP-OCRv5, Apache-2.0) e tenute solo quando la lettura era sicura: è distillazione, il modello piccolo impara da quello latino;
  - testi italiani da PDF pubblicati su dati.gov.it con licenza CC BY 4.0 (attribuzione: i singoli dataset del portale nazionale dei dati aperti, dati.gov.it).
- **Non usati:** documenti privati e dati o modelli con licenza non commerciale o RAIL.
- **Risultati (laboratorio, dicembre 2026):**

  | prova | originale | OCRoid |
  |---|---|---|
  | 175 pagine moderne, errore parole, con rilettura latina | 6,53% | 5,74% |
  | 200 pagine Wikisource (libri 1802–1973), CER, con rilettura latina | 2,10% | 2,19% |

  Sui libri antichi il ri-addestramento costa poco; sui documenti moderni migliora. Senza rilettura latina sui libri antichi perde di più (CER 2,47% → 2,77%).
