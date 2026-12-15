// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! OCRoid: OCR offline per documenti, pensato per l'italiano.
//!
//! Pipeline su ONNX Runtime, senza Python né OpenCV:
//! 1. orientamento della pagina (PP-LCNet doc_ori, 0/90/180/270 gradi);
//! 2. rilevamento delle righe (PP-OCRv6 tiny det, mappa DB);
//! 3. lettura di ogni riga con il recognizer di OCRoid (PP-OCRv6 tiny rec ri-addestrato);
//! 4. facoltativo: le righe con confidenza media sotto una soglia vengono rilette dal recognizer latino
//!    più grande (latin PP-OCRv5 mobile rec);
//! 5. ordine di lettura: inclinazione stimata dalle righe, poi taglio XY per colonne e blocchi.
//!
//! ```no_run
//! let mut ocr = ocroid::Ocroid::new(ocroid::Config::from_dir("models"))?;
//! let pagina = ocr.read_path("pagina.jpg")?;
//! println!("{}", pagina.text);
//! # Ok::<(), ocroid::Error>(())
//! ```

mod det;
mod geom;
mod img;
mod order;
mod ori;
mod rec;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use image::RgbImage;
use ort::session::builder::GraphOptimizationLevel;

pub use geom::Quad;

/// Errori di OCRoid.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("ONNX Runtime: {0}")]
    Ort(String),
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
    #[error("file {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
    #[error("model {0}: {1}")]
    Model(String, String),
}

impl<R> From<ort::Error<R>> for Error {
    fn from(e: ort::Error<R>) -> Self {
        Error::Ort(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// Percorsi dei modelli e soglie della pipeline.
#[derive(Debug, Clone)]
pub struct Config {
    pub det_model: PathBuf,
    pub ori_model: Option<PathBuf>,
    pub rec_model: PathBuf,
    pub rec_dict: PathBuf,
    /// Recognizer latino per rileggere le righe incerte (motore ibrido). `None` = solo il recognizer di OCRoid.
    pub reread_model: Option<(PathBuf, PathBuf)>,
    /// Le righe con confidenza media sotto questa soglia vengono rilette dal recognizer latino.
    pub reread_below: f32,
    /// Lato lungo massimo dell'immagine data al rilevatore, in pixel.
    pub det_max_side: u32,
    /// Soglia della mappa di probabilità del rilevatore.
    pub det_thresh: f32,
    /// Punteggio medio minimo di una casella di testo.
    pub det_box_thresh: f32,
    /// Allargamento delle caselle (unclip ratio).
    pub det_unclip: f32,
    /// Righe con confidenza sotto questo valore vengono scartate.
    pub min_score: f32,
    /// Thread di ONNX Runtime per sessione.
    pub threads: usize,
}

impl Config {
    /// Configurazione predefinita con i file di `models/` di questo repository.
    pub fn from_dir(dir: impl AsRef<Path>) -> Self {
        let d = dir.as_ref();
        Config {
            det_model: d.join("det.onnx"),
            ori_model: Some(d.join("doc_ori.onnx")),
            rec_model: d.join("tiny_rec_ocroid.onnx"),
            rec_dict: d.join("tiny_rec_dict.txt"),
            reread_model: Some((d.join("latin_rec.onnx"), d.join("latin_rec_dict.txt"))),
            reread_below: 0.98,
            det_max_side: 1280,
            det_thresh: 0.2,
            det_box_thresh: 0.4,
            det_unclip: 1.4,
            min_score: 0.5,
            threads: 1,
        }
    }
}

/// Una riga letta.
#[derive(Debug, Clone)]
pub struct Line {
    /// Quadrilatero della riga nella pagina già raddrizzata: alto-sinistra, alto-destra, basso-destra, basso-sinistra.
    pub quad: Quad,
    pub text: String,
    /// Confidenza media dei caratteri (0..1).
    pub score: f32,
    /// `true` se la riga è stata riletta dal recognizer latino.
    pub reread: bool,
}

/// Il risultato di una pagina.
#[derive(Debug, Clone)]
pub struct Page {
    /// Testo nell'ordine di lettura, una riga per riga.
    pub text: String,
    /// Righe in ordine di rilevamento (non di lettura).
    pub lines: Vec<Line>,
    /// L'ordine di lettura: una voce per riga di testo, con gli indici in `lines` da sinistra a destra.
    pub rows: Vec<Vec<usize>>,
    /// Larghezza e altezza dell'immagine ricevuta, prima di raddrizzarla.
    pub size: (u32, u32),
    /// Rotazione applicata alla pagina prima della lettura (0, 90, 180 o 270 gradi).
    pub rotation: u16,
    /// Millisecondi per l'intera pagina.
    pub ms: f64,
}

impl Page {
    /// Il quadrilatero del testo della riga `i` nell'immagine ricevuta, cioè prima della rotazione della pagina.
    /// I vertici seguono la lettura: il primo è dove il testo comincia, in alto; il secondo dove finisce.
    pub fn source_quad(&self, i: usize) -> Quad {
        let q = self.lines[i].quad;
        // le caselle alte e strette si leggono dall'alto in basso (vedi `img::crop_quad`)
        let q = if img::is_vertical(&q) { [q[1], q[2], q[3], q[0]] } else { q };
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        q.map(|(x, y)| match self.rotation {
            90 => (w - y, x),
            180 => (w - x, h - y),
            270 => (y, h - x),
            _ => (x, y),
        })
    }
}

static ENV: OnceLock<std::result::Result<ort::environment::Environment, String>> = OnceLock::new();

pub(crate) fn environment() -> Result<&'static ort::environment::Environment> {
    ENV.get_or_init(|| ort::init().with_name("ocroid").with_telemetry(false).build().map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| Error::Ort(e.clone()))
}

pub(crate) fn session(path: &Path, threads: usize) -> Result<ort::session::Session> {
    let env = environment()?;
    // Sui processori ARM le ottimizzazioni di ONNX Runtime 1.31.0 rovinano la lettura del modello latino, anche al primo
    // livello: su 16 pagine sintetiche 5157 caratteri sbagliati su 11917, contro 3 senza. Il tempo resta simile.
    let level = if cfg!(target_arch = "aarch64") { GraphOptimizationLevel::Disable } else { GraphOptimizationLevel::All };
    let s = ort::session::Session::builder(env)?
        .with_optimization_level(level)?
        .with_intra_threads(threads)?
        .with_inter_threads(1)?
        .commit_from_file(path)
        .map_err(|e| Error::Model(path.display().to_string(), e.to_string()))?;
    Ok(s)
}

/// Il motore: tiene caricate le sessioni dei modelli.
pub struct Ocroid {
    cfg: Config,
    ori: Option<ori::DocOri>,
    det: det::Detector,
    rec: rec::Recognizer,
    reread: Option<rec::Recognizer>,
}

impl Ocroid {
    pub fn new(cfg: Config) -> Result<Self> {
        let ori = match &cfg.ori_model {
            Some(p) => Some(ori::DocOri::new(p, cfg.threads)?),
            None => None,
        };
        let det = det::Detector::new(&cfg.det_model, &cfg)?;
        let rec = rec::Recognizer::new(&cfg.rec_model, &cfg.rec_dict, 8, cfg.threads)?;
        let reread = match &cfg.reread_model {
            Some((m, d)) => Some(rec::Recognizer::new(m, d, 8, cfg.threads)?),
            None => None,
        };
        Ok(Ocroid { cfg, ori, det, rec, reread })
    }

    /// Legge un file immagine (PNG, JPEG, TIFF, BMP, WebP).
    pub fn read_path(&mut self, path: impl AsRef<Path>) -> Result<Page> {
        let p = path.as_ref();
        let img = image::ImageReader::open(p)
            .map_err(|e| Error::Io { path: p.to_path_buf(), source: e })?
            .with_guessed_format()
            .map_err(|e| Error::Io { path: p.to_path_buf(), source: e })?
            .decode()?;
        self.read(&img.to_rgb8())
    }

    /// Legge una pagina già decodificata.
    pub fn read(&mut self, page: &RgbImage) -> Result<Page> {
        let t0 = Instant::now();
        let size = page.dimensions();
        let (page, rotation) = match self.ori.as_mut() {
            Some(o) => {
                let a = o.predict(page)?;
                (ori::correct(page, a), a)
            }
            None => (page.clone(), 0),
        };
        let quads = self.det.detect(&page)?;
        let crops: Vec<RgbImage> = quads.iter().map(|q| img::crop_quad(&page, q)).collect();
        let mut res = self.rec.recognize(&crops)?;
        let mut reread = vec![false; res.len()];
        if let Some(r) = self.reread.as_mut() {
            let idx: Vec<usize> = (0..res.len()).filter(|&i| res[i].1 < self.cfg.reread_below).collect();
            if !idx.is_empty() {
                let sub: Vec<RgbImage> = idx.iter().map(|&i| crops[i].clone()).collect();
                for (i, v) in idx.into_iter().zip(r.recognize(&sub)?) {
                    res[i] = v;
                    reread[i] = true;
                }
            }
        }
        let lines: Vec<Line> = quads
            .into_iter()
            .zip(res)
            .zip(reread)
            .filter(|((_, (t, s)), _)| !t.trim().is_empty() && *s >= self.cfg.min_score)
            .map(|((quad, (text, score)), reread)| Line { quad, text, score, reread })
            .collect();
        let rows = order::reading_order(&lines);
        let text = order::text_of(&lines, &rows);
        Ok(Page { text, lines, rows, size, rotation, ms: t0.elapsed().as_secs_f64() * 1000.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un punto dell'immagine ricevuta, girato come fa `ori::correct` e riportato indietro, torna dov'era.
    #[test]
    fn le_coordinate_tornano_sull_immagine_ricevuta() {
        let (w, h) = (40u32, 20u32);
        for rotation in [0u16, 90, 180, 270] {
            let mut src = RgbImage::new(w, h);
            src.put_pixel(7, 3, image::Rgb([255, 0, 0]));
            let turned = ori::correct(&src, rotation);
            let (x, y, _) = turned.enumerate_pixels().find(|(_, _, p)| p[0] == 255).unwrap();
            let c = (x as f32 + 0.5, y as f32 + 0.5);
            let quad = [c, (c.0 + 9.0, c.1), (c.0 + 9.0, c.1 + 2.0), (c.0, c.1 + 2.0)];
            let line = Line { quad, text: "a".into(), score: 1.0, reread: false };
            let page = Page { text: String::new(), lines: vec![line], rows: vec![vec![0]], size: (w, h), rotation, ms: 0.0 };
            assert_eq!(page.source_quad(0)[0], (7.5, 3.5), "rotazione {rotation}");
        }
    }
}
