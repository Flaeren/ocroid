// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Geometria delle caselle: rettangolo di area minima e ordinamento dei vertici.

/// Quattro vertici (x, y): alto-sinistra, alto-destra, basso-destra, basso-sinistra.
pub type Quad = [(f32, f32); 4];

pub fn dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

/// Rettangolo ruotato: centro, lati (lungo l'angolo e perpendicolare), angolo in radianti.
#[derive(Debug, Clone, Copy)]
pub struct RotRect {
    pub cx: f64,
    pub cy: f64,
    pub w: f64,
    pub h: f64,
    pub angle: f64,
}

impl RotRect {
    pub fn corners(&self) -> [(f64, f64); 4] {
        let (c, s) = (self.angle.cos(), self.angle.sin());
        let (hw, hh) = (self.w / 2.0, self.h / 2.0);
        [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)].map(|(x, y)| (self.cx + x * c - y * s, self.cy + x * s + y * c))
    }
}

/// Inviluppo convesso (catena monotona di Andrew).
fn hull(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut p: Vec<(f64, f64)> = pts.to_vec();
    p.sort_by(|a, b| a.partial_cmp(b).unwrap());
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let cross = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut lo: Vec<(f64, f64)> = Vec::new();
    for &q in &p {
        while lo.len() >= 2 && cross(lo[lo.len() - 2], lo[lo.len() - 1], q) <= 0.0 {
            lo.pop();
        }
        lo.push(q);
    }
    let mut up: Vec<(f64, f64)> = Vec::new();
    for &q in p.iter().rev() {
        while up.len() >= 2 && cross(up[up.len() - 2], up[up.len() - 1], q) <= 0.0 {
            up.pop();
        }
        up.push(q);
    }
    lo.pop();
    up.pop();
    lo.extend(up);
    lo
}

/// Rettangolo di area minima che contiene i punti (calibri rotanti sugli spigoli dell'inviluppo).
pub fn min_area_rect(pts: &[(f64, f64)]) -> RotRect {
    let h = hull(pts);
    if h.len() < 3 {
        let (x0, x1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (y0, y1) = h.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        return RotRect { cx: (x0 + x1) / 2.0, cy: (y0 + y1) / 2.0, w: x1 - x0, h: y1 - y0, angle: 0.0 };
    }
    let mut best: Option<(f64, RotRect)> = None;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let ang = (b.1 - a.1).atan2(b.0 - a.0);
        let (c, s) = (ang.cos(), ang.sin());
        let (mut u0, mut u1, mut v0, mut v1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for p in &h {
            let u = p.0 * c + p.1 * s;
            let v = -p.0 * s + p.1 * c;
            u0 = u0.min(u);
            u1 = u1.max(u);
            v0 = v0.min(v);
            v1 = v1.max(v);
        }
        let area = (u1 - u0) * (v1 - v0);
        if best.as_ref().is_none_or(|(ba, _)| area < *ba) {
            let (cu, cv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
            best = Some((area, RotRect { cx: cu * c - cv * s, cy: cu * s + cv * c, w: u1 - u0, h: v1 - v0, angle: ang }));
        }
    }
    best.unwrap().1
}

/// Ordina 4 punti come alto-sinistra, alto-destra, basso-destra, basso-sinistra (stessa regola del Python).
pub fn order_points(mut p: [(f32, f32); 4]) -> Quad {
    p.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let (mut l, mut r) = ([p[0], p[1]], [p[2], p[3]]);
    l.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    r.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    [l[0], r[0], r[1], l[1]]
}

/// Area di un poligono (formula del laccio), sempre positiva.
pub fn polygon_area(pts: &[(f64, f64)]) -> f64 {
    let n = pts.len();
    if n < 3 {
        return 0.0;
    }
    (0..n).map(|i| pts[i].0 * pts[(i + 1) % n].1 - pts[(i + 1) % n].0 * pts[i].1).sum::<f64>().abs() / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rettangolo_ruotato() {
        // quadrato di lato 10 ruotato di 30°
        let r = RotRect { cx: 50.0, cy: 40.0, w: 20.0, h: 10.0, angle: 0.5236 };
        let m = min_area_rect(&r.corners());
        assert!((m.w * m.h - 200.0).abs() < 1e-6, "{m:?}");
        assert!((m.cx - 50.0).abs() < 1e-6 && (m.cy - 40.0).abs() < 1e-6);
    }

    #[test]
    fn ordine_vertici() {
        let q = order_points([(10.0, 5.0), (0.0, 0.0), (10.0, 0.0), (0.0, 5.0)]);
        assert_eq!(q, [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)]);
    }
}
