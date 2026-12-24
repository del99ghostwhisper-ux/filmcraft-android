//! Deterministic CPU transition evaluators.
//!
//! Every function is a pure function of `(from, to, progress)`: preview and
//! export must agree bit-for-bit (Drift's determinism rule). Buffers are
//! premultiplied linear-light f32 RGBA, y down, same as `filmcraft-render`.

/// Evaluate by impl name; unknown names fall back to crossfade (never black).
pub fn evaluate(
    name: &str,
    from: &[f32],
    to: &[f32],
    out: &mut [f32],
    width: u32,
    height: u32,
    progress: f32,
) {
    debug_assert_eq!(from.len(), to.len());
    debug_assert_eq!(from.len(), out.len());
    let p = progress.clamp(0.0, 1.0);
    match name {
        "dip" => dip(from, to, out, p, 0.0),
        "dip_white" => dip(from, to, out, p, 1.0),
        "wipe_left" => wipe(from, to, out, width, height, p, 0),
        "wipe_right" => wipe(from, to, out, width, height, p, 1),
        "wipe_up" => wipe(from, to, out, width, height, p, 2),
        "wipe_down" => wipe(from, to, out, width, height, p, 3),
        "push_left" => push(from, to, out, width, height, p, -1.0),
        "push_right" => push(from, to, out, width, height, p, 1.0),
        "zoom_in" => zoom(from, to, out, width, height, p),
        _ => crossfade(from, to, out, p),
    }
}

fn crossfade(from: &[f32], to: &[f32], out: &mut [f32], p: f32) {
    for ((o, f), t) in out.iter_mut().zip(from).zip(to) {
        *o = f + (t - f) * p;
    }
}

/// Fade through a constant premultiplied colour (black or white).
fn dip(from: &[f32], to: &[f32], out: &mut [f32], p: f32, level: f32) {
    let mid = [level, level, level, 1.0];
    if p < 0.5 {
        blend_const(from, mid, out, p * 2.0);
    } else {
        blend_const(to, mid, out, (1.0 - p) * 2.0);
    }
}

fn blend_const(src: &[f32], k: [f32; 4], out: &mut [f32], q: f32) {
    for (i, o) in out.iter_mut().enumerate() {
        let s = src[i];
        let c = k[i & 3];
        *o = s + (c - s) * q;
    }
}

/// Feathered wipe; `dir`: 0 left, 1 right, 2 up, 3 down.
fn wipe(from: &[f32], to: &[f32], out: &mut [f32], width: u32, height: u32, p: f32, dir: u32) {
    let w = width as f32;
    let h = height as f32;
    for y in 0..height {
        for x in 0..width {
            let (xf, yf) = (x as f32, y as f32);
            let cov = match dir {
                0 => cov(p * (w + 2.0) - 1.0, xf),
                1 => cov(p * (w + 2.0) - 1.0, w - 1.0 - xf),
                2 => cov(p * (h + 2.0) - 1.0, yf),
                _ => cov(p * (h + 2.0) - 1.0, h - 1.0 - yf),
            };
            let i = ((y * width + x) * 4) as usize;
            for c in 0..4 {
                let f = from[i + c];
                let t = to[i + c];
                out[i + c] = f + (t - f) * cov;
            }
        }
    }
}

fn cov(pos: f32, coord: f32) -> f32 {
    ((pos + 1.0 - coord) / 2.0).clamp(0.0, 1.0)
}

/// Slide both clips across the canvas; `dir` -1 pushes left, 1 pushes right.
fn push(from: &[f32], to: &[f32], out: &mut [f32], w: u32, h: u32, p: f32, dir: f32) {
    let shift = p * w as f32;
    for y in 0..h {
        for x in 0..w {
            let xf = x as f32;
            let px = xf + dir * shift;
            let mut px_out = [0.0_f32; 4];
            if px >= 0.0 && px < w as f32 {
                sample(from, w, h, px, y as f32, &mut px_out);
            } else {
                let qx = xf + dir * (w as f32 - shift);
                sample(to, w, h, qx, y as f32, &mut px_out);
            }
            let i = ((y * w + x) * 4) as usize;
            out[i..i + 4].copy_from_slice(&px_out);
        }
    }
}

/// Crossfade while the incoming clip zooms from 80% to 100%.
fn zoom(from: &[f32], to: &[f32], out: &mut [f32], w: u32, h: u32, p: f32) {
    let s = 0.8 + 0.2 * p;
    let (cw, ch) = (w as f32 / 2.0, h as f32 / 2.0);
    for y in 0..h {
        for x in 0..w {
            let (xf, yf) = (x as f32, y as f32);
            let ux = (xf - cw) / s + cw;
            let uy = (yf - ch) / s + ch;
            let mut z = [0.0_f32; 4];
            sample(to, w, h, ux, uy, &mut z);
            let i = ((y * w + x) * 4) as usize;
            for c in 0..4 {
                let f = from[i + c];
                out[i + c] = f + (z[c] - f) * p;
            }
        }
    }
}

fn sample(buf: &[f32], w: u32, h: u32, x: f32, y: f32, out_px: &mut [f32; 4]) {
    let xf = x.clamp(0.0, w as f32 - 1.0);
    let yf = y.clamp(0.0, h as f32 - 1.0);
    let (x0, y0) = (xf as u32, yf as u32);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (xf - x0 as f32, yf - y0 as f32);
    for c in 0..4 {
        let a = buf[((y0 * w + x0) * 4) as usize + c];
        let b = buf[((y0 * w + x1) * 4) as usize + c];
        let d = buf[((y1 * w + x0) * 4) as usize + c];
        let e = buf[((y1 * w + x1) * 4) as usize + c];
        let top = a + (b - a) * fx;
        let bot = d + (e - d) * fx;
        out_px[c] = top + (bot - top) * fy;
    }
}

#[cfg(test)]
mod tests {
    use super::evaluate;

    fn buf(n: usize, v: f32) -> Vec<f32> {
        vec![v; n]
    }

    const NAMES: [&str; 9] = [
        "crossfade", "dip", "dip_white", "wipe_left", "wipe_right",
        "wipe_up", "wipe_down", "push_left", "zoom_in",
    ];

    #[test]
    fn endpoints_are_exact() {
        let from = buf(64, 0.25);
        let to = buf(64, 0.75);
        let mut out = buf(64, -1.0);
        for name in NAMES {
            evaluate(name, &from, &to, &mut out, 4, 4, 0.0);
            assert!(out.iter().zip(&from).all(|(a, b)| (a - b).abs() < 1e-6), "{name} at 0");
            evaluate(name, &from, &to, &mut out, 4, 4, 1.0);
            assert!(out.iter().zip(&to).all(|(a, b)| (a - b).abs() < 1e-6), "{name} at 1");
        }
    }

    #[test]
    fn rendering_is_deterministic() {
        let from: Vec<f32> = (0..160).map(|i| (i % 7) as f32 / 7.0).collect();
        let to: Vec<f32> = (0..160).map(|i| (i % 5) as f32 / 5.0).collect();
        let mut a = buf(160, 0.0);
        let mut b = buf(160, 0.0);
        for name in NAMES {
            evaluate(name, &from, &to, &mut a, 8, 5, 0.37);
            evaluate(name, &from, &to, &mut b, 8, 5, 0.91);
            evaluate(name, &from, &to, &mut b, 8, 5, 0.37);
            assert_eq!(a, b, "{name} not deterministic");
        }
    }
}
