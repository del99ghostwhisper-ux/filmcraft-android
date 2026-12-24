//! Bridge between FilmCraft's CPU compositor and the Drift-style transition
//! engine (`filmcraft-driftfx`). One path for preview and export (Drift's
//! determinism rule); unknown ids fall back to a crossfade, never black.

use filmcraft_driftfx::{cpu, Catalog, Easing};

use crate::image::Image;

/// Render Drift package `id` at linear window position `t` with the
/// instance's `easing`. Buffers are premultiplied linear-light f32 RGBA.
pub fn apply(catalog: &Catalog, id: &str, easing: &Easing, a: &Image, b: &Image, t: f32) -> Image {
    let (w, h) = (a.w, a.h);
    if w == 0 || h == 0 || (b.w, b.h) != (w, h) {
        return if t < 0.5 { a.clone() } else { b.clone() };
    }
    let p = easing.apply(t);
    let name = catalog.get(id).map(Catalog::impl_name).unwrap_or(id);
    let mut out = Image::new(w, h);
    cpu::evaluate(name, &a.px, &b.px, &mut out.px, w as u32, h as u32, p);
    out
}
