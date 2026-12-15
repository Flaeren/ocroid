// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Operazioni sulle immagini che devono comportarsi come quelle usate in addestramento (OpenCV).

use image::RgbImage;
use imageproc::geometric_transformations::{Border, Interpolation, Projection, warp_into};

use crate::geom::{Quad, dist};

/// Ridimensionamento bilineare con centri dei pixel a metà, come `cv2.resize(..., INTER_LINEAR)`.
/// Restituisce i valori in [0, 255] come f32, intercalati RGB, riga per riga.
pub fn resize_bilinear(src: &RgbImage, nw: u32, nh: u32) -> Vec<f32> {
    let (w, h) = src.dimensions();
    let (sx, sy) = (w as f32 / nw as f32, h as f32 / nh as f32);
    let raw = src.as_raw();
    let xs: Vec<(usize, usize, f32)> = (0..nw)
        .map(|x| {
            let f = ((x as f32 + 0.5) * sx - 0.5).max(0.0);
            let x0 = (f.floor() as usize).min(w as usize - 1);
            let x1 = (x0 + 1).min(w as usize - 1);
            (x0, x1, f - x0 as f32)
        })
        .collect();
    let mut out = vec![0f32; (nw * nh * 3) as usize];
    for y in 0..nh as usize {
        let f = ((y as f32 + 0.5) * sy - 0.5).max(0.0);
        let y0 = (f.floor() as usize).min(h as usize - 1);
        let y1 = (y0 + 1).min(h as usize - 1);
        let fy = f - y0 as f32;
        let (r0, r1) = (y0 * w as usize * 3, y1 * w as usize * 3);
        for (x, &(x0, x1, fx)) in xs.iter().enumerate() {
            for c in 0..3 {
                let a = raw[r0 + x0 * 3 + c] as f32;
                let b = raw[r0 + x1 * 3 + c] as f32;
                let d = raw[r1 + x0 * 3 + c] as f32;
                let e = raw[r1 + x1 * 3 + c] as f32;
                let top = a + (b - a) * fx;
                let bot = d + (e - d) * fx;
                out[(y * nw as usize + x) * 3 + c] = top + (bot - top) * fy;
            }
        }
    }
    out
}

/// Le caselle molto più alte che larghe sono testo girato di 90°, da leggere dall'alto in basso.
pub fn is_vertical(q: &Quad) -> bool {
    let w = dist(q[0], q[1]).max(dist(q[2], q[3])) as u32;
    let h = dist(q[0], q[3]).max(dist(q[1], q[2])) as u32;
    h.max(1) as f32 / w.max(1) as f32 >= 1.5
}

/// Ritaglia un quadrilatero raddrizzandolo (prospettiva, bicubica, bordi replicati).
/// Le righe molto più alte che larghe vengono ruotate di 90° in senso antiorario, come in addestramento.
pub fn crop_quad(page: &RgbImage, q: &Quad) -> RgbImage {
    let w = dist(q[0], q[1]).max(dist(q[2], q[3])) as u32;
    let h = dist(q[0], q[3]).max(dist(q[1], q[2])) as u32;
    let (w, h) = (w.max(1), h.max(1));
    let to = [(0.0, 0.0), (w as f32, 0.0), (w as f32, h as f32), (0.0, h as f32)];
    let from = [q[0], q[1], q[2], q[3]];
    let mut out = RgbImage::new(w, h);
    match Projection::from_control_points(from, to) {
        Some(p) => warp_into(page, p, Interpolation::Bicubic, Border::Replicate, &mut out),
        None => out.fill(255),
    }
    if is_vertical(q) { image::imageops::rotate270(&out) } else { out }
}

