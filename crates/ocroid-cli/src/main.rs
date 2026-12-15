// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! `ocroid-cli [--models DIR] [--fast] [--threads N] [--lines | --json] IMAGE...`
//!
//! Stampa il testo di ogni immagine nell'ordine di lettura. Con `--lines` stampa una riga per casella
//! con confidenza e coordinate (separatore TAB), utile per controllare il risultato. Con `--json` stampa
//! un oggetto JSON per immagine, su una riga sola: è l'uscita per gli altri programmi. `--fast` salta la rilettura
//! delle righe incerte col modello più grande. I nomi italiani delle opzioni (i primi usati) valgono ancora.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::json;

const USO: &str = "usage: ocroid-cli [--models DIR] [--fast] [--threads N] [--lines | --json] IMAGE...";

/// Un decimo di pixel basta.
fn tondo(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

/// `rows`: le righe di testo nell'ordine di lettura; ogni riga è un elenco di caselle con `text`, `score` e `quad`
/// (x e y di inizio alto, fine alto, fine basso, inizio basso, in pixel dell'immagine ricevuta).
fn pagina_json(file: &str, p: &ocroid::Page) -> serde_json::Value {
    let rows: Vec<serde_json::Value> = p
        .rows
        .iter()
        .map(|r| {
            r.iter()
                .map(|&i| {
                    let quad: Vec<f64> = p.source_quad(i).iter().flat_map(|&(x, y)| [tondo(x), tondo(y)]).collect();
                    json!({ "text": p.lines[i].text, "score": (f64::from(p.lines[i].score) * 1000.0).round() / 1000.0, "quad": quad })
                })
                .collect()
        })
        .collect();
    json!({ "file": file, "width": p.size.0, "height": p.size.1, "rotation": p.rotation, "text": p.text, "rows": rows })
}

fn main() -> ExitCode {
    let mut modelli: Option<PathBuf> = None;
    let mut solo_tiny = false;
    let mut righe = false;
    let mut in_json = false;
    let mut thread = 1usize;
    let mut file = Vec::new();
    let mut args = std::env::args_os().skip(1);
    while let Some(a) = args.next() {
        match a.to_str() {
            Some("--models" | "--modelli") => modelli = args.next().map(PathBuf::from),
            Some("--fast" | "--solo-tiny") => solo_tiny = true,
            Some("--lines" | "--righe") => righe = true,
            Some("--json") => in_json = true,
            Some("--threads" | "--thread") => match args.next().and_then(|n| n.to_str()?.parse().ok()).filter(|n| *n > 0) {
                Some(n) => thread = n,
                None => {
                    eprintln!("{USO}");
                    return ExitCode::from(2);
                }
            },
            Some("-V" | "--version") => {
                println!("ocroid-cli {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            Some("-h" | "--help") => {
                println!("{USO}");
                return ExitCode::SUCCESS;
            }
            _ => file.push(PathBuf::from(a)),
        }
    }
    if file.is_empty() {
        eprintln!("{USO}");
        return ExitCode::from(2);
    }
    let dir = modelli.unwrap_or_else(|| {
        std::env::current_exe()
            .ok()
            .and_then(|p| {
                // accanto al programma, oppure come lo mette il pacchetto Linux: bin/ e share/ocroid/models/
                let bin = p.parent()?;
                [bin.join("models"), bin.join("../share/ocroid/models")].into_iter().find(|d| d.is_dir())
            })
            .unwrap_or_else(|| PathBuf::from("models"))
    });
    let mut cfg = ocroid::Config::from_dir(&dir);
    cfg.threads = thread;
    if solo_tiny {
        cfg.reread_model = None;
    }
    let mut ocr = match ocroid::Ocroid::new(cfg) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut ok = true;
    for f in &file {
        match ocr.read_path(f) {
            Ok(p) => {
                if in_json {
                    println!("{}", pagina_json(&f.to_string_lossy(), &p));
                    // chi legge può seguire l'avanzamento pagina per pagina
                    let _ = std::io::stdout().flush();
                    continue;
                }
                if file.len() > 1 {
                    println!("===== {} =====", f.display());
                }
                if righe {
                    for l in &p.lines {
                        let q = l.quad;
                        println!(
                            "{:.3}\t{}\t{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0}\t{}",
                            l.score,
                            if l.reread { "L" } else { "T" },
                            q[0].0, q[0].1, q[1].0, q[1].1, q[2].0, q[2].1, q[3].0, q[3].1,
                            l.text
                        );
                    }
                } else {
                    println!("{}", p.text);
                }
                eprintln!("{}: {} lines, rotation {}°, {:.0} ms", f.display(), p.lines.len(), p.rotation, p.ms);
            }
            Err(e) => {
                eprintln!("error: {}: {e}", f.display());
                ok = false;
            }
        }
    }
    if ok { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
