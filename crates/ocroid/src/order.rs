// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Gabriele Denaro (Flaeren)

//! Ordine di lettura: inclinazione della pagina stimata dalle righe, poi taglio XY per colonne e blocchi.

use crate::Line;

struct Unit {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    /// Posizione della riga nell'elenco ricevuto.
    i: usize,
}

/// Righe di testo nell'ordine di lettura; ognuna elenca le caselle che la compongono, da sinistra a destra.
type Rows = Vec<Vec<usize>>;

impl Unit {
    fn h(&self) -> f32 {
        self.y1 - self.y0
    }
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n == 0 {
        0.0
    } else if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// Mediana dell'angolo del bordo superiore delle righe lunghe (y verso il basso), in radianti.
fn page_angle(lines: &[Line]) -> f32 {
    let angs: Vec<f32> = lines
        .iter()
        .filter_map(|l| {
            let [tl, tr, _, bl] = l.quad;
            let w = ((tr.0 - tl.0).powi(2) + (tr.1 - tl.1).powi(2)).sqrt();
            let h = ((bl.0 - tl.0).powi(2) + (bl.1 - tl.1).powi(2)).sqrt();
            (w > 3.0 * h).then(|| (tr.1 - tl.1).atan2(tr.0 - tl.0))
        })
        .collect();
    if angs.is_empty() { 0.0 } else { median(angs) }
}

fn units(lines: &[Line], a: f32) -> Vec<Unit> {
    let (c, s) = (a.cos(), a.sin());
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let p: Vec<(f32, f32)> = l.quad.iter().map(|&(x, y)| (x * c + y * s, -x * s + y * c)).collect();
            Unit {
                x0: p.iter().map(|q| q.0).fold(f32::MAX, f32::min),
                y0: p.iter().map(|q| q.1).fold(f32::MAX, f32::min),
                x1: p.iter().map(|q| q.0).fold(f32::MIN, f32::max),
                y1: p.iter().map(|q| q.1).fold(f32::MIN, f32::max),
                i,
            }
        })
        .collect()
}

/// Righe per sovrapposizione verticale (coordinate già raddrizzate), da sinistra a destra.
fn rows_of(us: &[&Unit]) -> Rows {
    let mut items: Vec<&Unit> = us.to_vec();
    items.sort_by(|a, b| ((a.y0 + a.y1) / 2.0, a.x0).partial_cmp(&((b.y0 + b.y1) / 2.0, b.x0)).unwrap());
    let mut rows: Vec<Vec<&Unit>> = Vec::new();
    for u in items {
        if let Some(r) = rows.last_mut() {
            let ry0 = median(r.iter().map(|v| v.y0).collect());
            let ry1 = median(r.iter().map(|v| v.y1).collect());
            let ov = ry1.min(u.y1) - ry0.max(u.y0);
            if ov >= 0.5 * (ry1 - ry0).min(u.h()) {
                r.push(u);
                continue;
            }
        }
        rows.push(vec![u]);
    }
    rows.into_iter()
        .map(|mut r| {
            r.sort_by(|a, b| a.x0.partial_cmp(&b.x0).unwrap());
            r.iter().map(|u| u.i).collect()
        })
        .collect()
}

/// Spazi vuoti tra intervalli fusi.
fn gaps(mut iv: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    iv.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut out = Vec::new();
    let mut end = iv[0].1;
    for &(a, b) in &iv[1..] {
        if a > end {
            out.push((end, a));
        }
        end = end.max(b);
    }
    out
}

/// Quota di unità del lato più piccolo con una riga allineata dall'altra parte (indizio di tabella).
fn aligned(l: &[&Unit], r: &[&Unit]) -> f32 {
    let (small, big) = if l.len() <= r.len() { (l, r) } else { (r, l) };
    let hit = small
        .iter()
        .filter(|u| {
            let cy = (u.y0 + u.y1) / 2.0;
            big.iter().any(|v| v.y0 <= cy && cy <= v.y1)
        })
        .count();
    hit as f32 / small.len().max(1) as f32
}

fn xycut(us: &[&Unit], hmed: f32, depth: u32) -> Rows {
    if us.len() <= 1 || depth > 40 {
        return rows_of(us);
    }
    // taglio verticale: lo spazio più largo, se abbastanza ampio e se non spezza una tabella
    let mut vg: Vec<(f32, f32)> = gaps(us.iter().map(|u| (u.x0, u.x1)).collect())
        .into_iter()
        .filter(|g| g.1 - g.0 >= 1.5 * hmed)
        .collect();
    vg.sort_by(|a, b| (b.1 - b.0).partial_cmp(&(a.1 - a.0)).unwrap());
    for g in vg {
        let mid = (g.0 + g.1) / 2.0;
        let l: Vec<&Unit> = us.iter().copied().filter(|u| u.x1 <= mid).collect();
        let r: Vec<&Unit> = us.iter().copied().filter(|u| u.x0 >= mid).collect();
        if !l.is_empty() && !r.is_empty() && aligned(&l, &r) < 0.6 {
            let mut out = xycut(&l, hmed, depth + 1);
            out.extend(xycut(&r, hmed, depth + 1));
            return out;
        }
    }
    let hg: Vec<(f32, f32)> =
        gaps(us.iter().map(|u| (u.y0, u.y1)).collect()).into_iter().filter(|g| g.1 - g.0 >= 0.25 * hmed).collect();
    if !hg.is_empty() {
        let mut edges = vec![f32::MIN];
        edges.extend(hg.iter().map(|g| (g.0 + g.1) / 2.0));
        edges.push(f32::MAX);
        let bands: Vec<Vec<&Unit>> = edges
            .windows(2)
            .map(|e| {
                us.iter()
                    .copied()
                    .filter(|u| {
                        let c = (u.y0 + u.y1) / 2.0;
                        e[0] <= c && c < e[1]
                    })
                    .collect::<Vec<_>>()
            })
            .filter(|b| !b.is_empty())
            .collect();
        if bands.len() > 1 {
            return bands.iter().flat_map(|b| xycut(b, hmed, depth + 1)).collect();
        }
    }
    rows_of(us)
}

/// Le righe di testo della pagina nell'ordine di lettura, come indici in `lines`.
pub fn reading_order(lines: &[Line]) -> Rows {
    let us = units(lines, page_angle(lines));
    if us.is_empty() {
        return Vec::new();
    }
    let hmed = median(us.iter().map(Unit::h).collect());
    let refs: Vec<&Unit> = us.iter().collect();
    xycut(&refs, hmed, 0)
}

/// Il testo della pagina: una riga per riga, le caselle della stessa riga separate da uno spazio.
pub fn text_of(lines: &[Line], rows: &[Vec<usize>]) -> String {
    rows.iter().map(|r| r.iter().map(|&i| lines[i].text.as_str()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(x0: f32, y0: f32, x1: f32, y1: f32, t: &str) -> Line {
        Line { quad: [(x0, y0), (x1, y0), (x1, y1), (x0, y1)], text: t.into(), score: 1.0, reread: false }
    }

    #[test]
    fn due_colonne() {
        let ls = vec![
            line(0.0, 0.0, 100.0, 10.0, "a1"),
            line(200.0, 0.0, 300.0, 10.0, "b1"),
            line(0.0, 30.0, 100.0, 40.0, "a2"),
            line(200.0, 45.0, 300.0, 55.0, "b2"),
            line(0.0, 60.0, 100.0, 70.0, "a3"),
        ];
        assert_eq!(text_of(&ls, &reading_order(&ls)), "a1\na2\na3\nb1\nb2");
    }

    #[test]
    fn righe_di_tabella_restano_insieme() {
        let ls = vec![
            line(0.0, 0.0, 50.0, 10.0, "nome"),
            line(200.0, 0.0, 250.0, 10.0, "prezzo"),
            line(0.0, 20.0, 50.0, 30.0, "mela"),
            line(200.0, 20.0, 250.0, 30.0, "1,00"),
        ];
        assert_eq!(text_of(&ls, &reading_order(&ls)), "nome prezzo\nmela 1,00");
    }
}
