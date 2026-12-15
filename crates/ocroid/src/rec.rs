// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Lettura delle righe con un recognizer CTC (PP-OCR): altezza 48, larghezza variabile, batch per proporzioni.

use std::path::Path;

use image::RgbImage;
use ort::{session::Session, value::Tensor};

use crate::{Error, Result, img::resize_bilinear};

const H: usize = 48;

pub struct Recognizer {
    s: Session,
    /// blank + dizionario + spazio, come le uscite del modello
    chars: Vec<String>,
    batch: usize,
}

impl Recognizer {
    pub fn new(model: &Path, dict: &Path, batch: usize, threads: usize) -> Result<Self> {
        let txt = std::fs::read_to_string(dict).map_err(|e| Error::Io { path: dict.to_path_buf(), source: e })?;
        let mut chars = vec![String::new()];
        chars.extend(txt.split('\n').filter(|l| !l.is_empty()).map(|l| l.trim_end_matches('\r').to_string()));
        chars.push(" ".to_string());
        Ok(Recognizer { s: crate::session(model, threads)?, chars, batch })
    }

    /// Testo e confidenza media per ogni ritaglio, nello stesso ordine.
    pub fn recognize(&mut self, crops: &[RgbImage]) -> Result<Vec<(String, f32)>> {
        let ratio = |c: &RgbImage| c.width() as f32 / c.height().max(1) as f32;
        let mut order: Vec<usize> = (0..crops.len()).collect();
        order.sort_by(|&a, &b| ratio(&crops[a]).partial_cmp(&ratio(&crops[b])).unwrap());
        let mut out = vec![(String::new(), 0f32); crops.len()];
        for idx in order.chunks(self.batch) {
            let maxr = idx.iter().map(|&i| ratio(&crops[i])).fold(320.0 / 48.0, f32::max);
            let w = (H as f32 * maxr).ceil() as usize;
            let mut x = vec![0f32; idx.len() * 3 * H * w];
            for (j, &i) in idx.iter().enumerate() {
                let nw = ((H as f32 * ratio(&crops[i])).ceil() as usize).clamp(1, w);
                let px = resize_bilinear(&crops[i], nw as u32, H as u32);
                for y in 0..H {
                    for xx in 0..nw {
                        for c in 0..3 {
                            // canali BGR, normalizzati in [-1, 1]
                            x[((j * 3 + c) * H + y) * w + xx] = (px[(y * nw + xx) * 3 + (2 - c)] / 255.0 - 0.5) / 0.5;
                        }
                    }
                }
            }
            let t = Tensor::from_array(([idx.len(), 3, H, w], x))?;
            let res = self.s.run(ort::inputs![t])?;
            let (shape, y) = res[0].try_extract_tensor::<f32>()?;
            let (steps, classes) = (shape[1] as usize, shape[2] as usize);
            for (j, &i) in idx.iter().enumerate() {
                let (mut txt, mut ps, mut prev) = (String::new(), Vec::new(), usize::MAX);
                for t in 0..steps {
                    let row = &y[(j * steps + t) * classes..(j * steps + t + 1) * classes];
                    let (k, p) = row.iter().enumerate().fold((0, f32::MIN), |a, (k, &p)| if p > a.1 { (k, p) } else { a });
                    if k != prev && k != 0 && k < self.chars.len() {
                        txt.push_str(&self.chars[k]);
                        ps.push(p);
                    }
                    prev = k;
                }
                let score = if ps.is_empty() { 0.0 } else { ps.iter().sum::<f32>() / ps.len() as f32 };
                out[i] = (txt, score);
            }
        }
        Ok(out)
    }
}
