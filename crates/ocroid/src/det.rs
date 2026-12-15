// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Rilevamento delle righe con PP-OCRv6 tiny det (mappa di probabilità DB).

use std::path::Path;

use image::{GrayImage, Luma, RgbImage};
use imageproc::contours::{BorderType, find_contours};
use imageproc::drawing::draw_polygon_mut;
use imageproc::point::Point;
use ort::{session::Session, value::Tensor};

use crate::geom::{Quad, RotRect, min_area_rect, order_points, polygon_area};
use crate::{Config, Result, img::resize_bilinear};

const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];
const MAX_CONTOURS: usize = 3000;

pub struct Detector {
    s: Session,
    max_side: u32,
    thresh: f32,
    box_thresh: f32,
    unclip: f32,
}

impl Detector {
    pub fn new(path: &Path, cfg: &Config) -> Result<Self> {
        Ok(Detector {
            s: crate::session(path, cfg.threads)?,
            max_side: cfg.det_max_side,
            thresh: cfg.det_thresh,
            box_thresh: cfg.det_box_thresh,
            unclip: cfg.det_unclip,
        })
    }

    pub fn detect(&mut self, page: &RgbImage) -> Result<Vec<Quad>> {
        let (w, h) = page.dimensions();
        let r = (self.max_side as f32 / w.max(h) as f32).min(1.0);
        let nh = (((h as f32 * r / 32.0).round() as u32) * 32).max(32);
        let nw = (((w as f32 * r / 32.0).round() as u32) * 32).max(32);
        let px = resize_bilinear(page, nw, nh);
        let plane = (nw * nh) as usize;
        let mut x = vec![0f32; 3 * plane];
        // il modello è stato addestrato con canali in ordine BGR (immagini lette da OpenCV)
        for i in 0..plane {
            for c in 0..3 {
                x[c * plane + i] = (px[i * 3 + (2 - c)] / 255.0 - MEAN[c]) / STD[c];
            }
        }
        let t = Tensor::from_array(([1usize, 3, nh as usize, nw as usize], x))?;
        let out = self.s.run(ort::inputs![t])?;
        let (_, prob) = out[0].try_extract_tensor::<f32>()?;
        let prob = prob.to_vec();
        drop(out);

        let mask = GrayImage::from_fn(nw, nh, |x, y| Luma([if prob[(y * nw + x) as usize] > self.thresh { 255 } else { 0 }]));
        let (sx, sy) = (w as f32 / nw as f32, h as f32 / nh as f32);
        let mut quads = Vec::new();
        for c in find_contours::<i32>(&mask).into_iter().filter(|c| c.border_type == BorderType::Outer).take(MAX_CONTOURS) {
            let pts: Vec<(f64, f64)> = c.points.iter().map(|p| (p.x as f64, p.y as f64)).collect();
            if polygon_area(&pts) < 9.0 {
                continue;
            }
            let rect = min_area_rect(&pts);
            if rect.w.min(rect.h) < 3.0 {
                continue;
            }
            if score(&prob, nw, &c.points) < self.box_thresh {
                continue;
            }
            // unclip: allarga il rettangolo di d = area * ratio / perimetro
            let d = rect.w * rect.h * self.unclip as f64 / (2.0 * (rect.w + rect.h));
            let big = RotRect { w: rect.w + 2.0 * d, h: rect.h + 2.0 * d, ..rect };
            if big.w.min(big.h) < 5.0 {
                continue;
            }
            let pts = big.corners().map(|(x, y)| {
                (((x as f32) * sx).clamp(0.0, (w - 1) as f32), ((y as f32) * sy).clamp(0.0, (h - 1) as f32))
            });
            quads.push(order_points(pts));
        }
        Ok(quads)
    }
}

/// Probabilità media dentro al contorno.
fn score(prob: &[f32], nw: u32, pts: &[Point<i32>]) -> f32 {
    let (x0, x1) = pts.iter().fold((i32::MAX, i32::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x)));
    let (y0, y1) = pts.iter().fold((i32::MAX, i32::MIN), |a, p| (a.0.min(p.y), a.1.max(p.y)));
    let (bw, bh) = ((x1 - x0 + 1) as u32, (y1 - y0 + 1) as u32);
    let mut m = GrayImage::new(bw, bh);
    let mut poly: Vec<Point<i32>> = pts.iter().map(|p| Point::new(p.x - x0, p.y - y0)).collect();
    poly.dedup();
    if poly.len() > 1 && poly.first() == poly.last() {
        poly.pop();
    }
    if poly.len() >= 3 {
        draw_polygon_mut(&mut m, &poly, Luma([1]));
    }
    // il bordo stesso fa parte del contorno, come in cv2.fillPoly
    for p in &poly {
        m.put_pixel(p.x as u32, p.y as u32, Luma([1]));
    }
    let (mut s, mut n) = (0f64, 0u32);
    for (x, y, v) in m.enumerate_pixels() {
        if v[0] == 1 {
            s += prob[((y as i32 + y0) as u32 * nw + (x as i32 + x0) as u32) as usize] as f64;
            n += 1;
        }
    }
    if n == 0 { 0.0 } else { (s / n as f64) as f32 }
}
