# Modello dei README di voidflare

Lo standard per ogni repository pubblico. Il riferimento è il README di [SwapCraft](https://github.com/Flaeren/swapcraft); quello di OCRoid è il primo scritto con questo modello.

## Ordine delle parti

1. **Logo** centrato, SVG, `docs/img/logo.svg`, con link al sito. Larghezza 360–410.
2. **Slogan**: `<h3 align="center">`, una frase corta col punto.
3. **Descrizione**: una riga in grassetto che dice cosa fa, per chi e su cosa gira. Sotto, una riga normale col gesto («Drop a file, pick a format, done.»).
4. **Case ufficiali**: in piccolo, repository e sito, e la versione italiana se c'è.
5. **Badge** su due righe:
   - *il progetto*: ultima release, build, piattaforme, linguaggio, licenza;
   - *cosa promette*: 100% offline, niente telemetria, su cosa è costruito.
6. **Indice** centrato, voci separate da `·`, con le ancore.
7. **Immagine principale**: il programma, larga 640–720.
8. **Paragrafo introduttivo**: comincia col nome in grassetto e «(by voidflare)».
9. **Gif** che mostra il programma al lavoro.
10. Sezioni, in quest'ordine: Principles · Quick start · What it reads / converts / shows · How it works · Accuracy (solo se c'è qualcosa di misurato) · Roadmap · Credits and licences · Build from source · Contributing · Licence.
11. **Firma** centrata, in piccolo, dopo una riga orizzontale.

Una parte che non ha contenuto vero si toglie, non si riempie.

## Testo

- README in inglese semplice, frasi corte. L'italiano, se serve, sta in `LEGGIMI.md`.
- Niente aggettivi da pubblicità: al loro posto un numero, un formato, un limite.
- Solo numeri misurati, dicendo su cosa e da chi. Se la prova è nostra e non è pubblica, si scrive.
- I limiti stanno accanto ai risultati, non in fondo.
- Crediti in tabella: parte, autore, licenza. Sempre la frase «not affiliated with or endorsed by».
- Roadmap in due colonne, ✅ fatto e 🔜 prossimo. In «prossimo» solo quello che vogliamo fare davvero.

## Immagini

| File | Cosa mostra | Come si fa |
|---|---|---|
| `logo.svg` | icona, nome, «by voidflare», fondo nero | script; lettere trasformate in tracciati, icona dentro al file |
| `window.png` o `hub.png` | la finestra del programma, in inglese | disegnata in memoria dal programma, mai una foto dello schermo |
| `reading.gif` (o simile) | il programma al lavoro, 3–8 secondi, sotto 4 MB | script |
| `before-after.png` (se serve) | cosa entra e cosa esce | script, con il risultato vero del programma |

- **Logo animato**: animazione CSS dentro l'SVG, che GitHub mostra anche con `<img>`. Senza script e senza file esterni. Lo stato fermo è il logo finito, e con «riduci movimento» non si muove. In OCRoid le parole OCR e VOID scorrono una sull'altra, la V sparisce e resta «OCRoid»; poi una riga di luce passa sul nome.
- **Esempi**: pagine inventate o pubbliche. Mai documenti veri di persone o aziende, né pagine di libri protetti.
- **Percorsi e nomi**: mai il nome dell'utente del PC. Nelle finestre si usa `C:\Users\you`.
- Ogni immagine ha un testo `alt` che dice cosa si vede.

## Colori

| Progetto | Accento | Badge |
|---|---|---|
| SwapCraft | indaco `#818cf8` → `#c7d2fe` | `6366f1` |
| OCRoid | verde lime `#b5e04f` → `#e3f5b4` | `6b8f1a` |

Comuni a tutti: promesse `0f766e`, piattaforma e linguaggio `1f2937`, fondo del logo nero.

## Prima di pubblicare

- [ ] l'autore ha visto l'anteprima
- [ ] ogni link e ogni ancora rispondono
- [ ] immagini viste in chiaro e in scuro, e a larghezza telefono
- [ ] nessun percorso, nome o documento privato nelle immagini
- [ ] versioni, pesi e numeri controllati sulla release vera
