// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Orientamento della pagina con PP-LCNet_x1_0_doc_ori.

use std::path::Path;

use image::RgbImage;
use ort::{session::Session, value::Tensor};

use crate::{Result, img::resize_bilinear};

const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];

pub struct DocOri {
    s: Session,
}

impl DocOri {
    pub fn new(path: &Path, threads: usize) -> Result<Self> {
        Ok(DocOri { s: crate::session(path, threads)? })
    }

    /// Classe predetta: 0, 90, 180 o 270 (90 = pagina ruotata di 90° in senso orario).
    pub fn predict(&mut self, page: &RgbImage) -> Result<u16> {
        let (w, h) = page.dimensions();
        let sc = 256.0 / w.min(h) as f32;
        let (nw, nh) = (((w as f32 * sc).round() as u32).max(224), ((h as f32 * sc).round() as u32).max(224));
        let px = resize_bilinear(page, nw, nh);
        let (x0, y0) = ((nw - 224) / 2, (nh - 224) / 2);
        let mut x = vec![0f32; 3 * 224 * 224];
        for y in 0..224usize {
            for xx in 0..224usize {
                let i = ((y + y0 as usize) * nw as usize + xx + x0 as usize) * 3;
                for c in 0..3 {
                    x[c * 224 * 224 + y * 224 + xx] = (px[i + c] / 255.0 - MEAN[c]) / STD[c];
                }
            }
        }
        let t = Tensor::from_array(([1usize, 3, 224, 224], x))?;
        let out = self.s.run(ort::inputs![t])?;
        let (_, p) = out[0].try_extract_tensor::<f32>()?;
        let k = p.iter().enumerate().max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).map(|(i, _)| i).unwrap_or(0);
        Ok([0, 90, 180, 270][k.min(3)])
    }
}

/// Raddrizza la pagina secondo la classe predetta.
pub fn correct(page: &RgbImage, angle: u16) -> RgbImage {
    match angle {
        90 => image::imageops::rotate270(page),
        180 => image::imageops::rotate180(page),
        270 => image::imageops::rotate90(page),
        _ => page.clone(),
    }
}
