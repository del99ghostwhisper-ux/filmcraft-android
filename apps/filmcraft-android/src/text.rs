//! Text clips: one text layer on a graphic clip, styled the phone's way (a font, a size, a colour,
//! an optional box behind the text, alignment and a width).

use filmcraft_engine::Session;
use filmcraft_geom::Vec2;
use filmcraft_project::graphic::{LayerContent, TEXT_LAYER};
use filmcraft_project::{ClipId, ItemKind, ParamValue, TrackItem};
use filmcraft_render::graphic_clip;
use filmcraft_time::Tick;
use serde_json::{Value, json};

use crate::edits::{self, STILL_SECONDS, ex};
use crate::model;
use crate::{MobileError, presets::PresetInfo};

/// Text alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

/// A text clip's look. Colours are ARGB.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TextStyle {
    pub font: String,
    pub font_style: String,
    /// Font size in frame pixels.
    pub size: f64,
    pub color: u32,
    /// The box behind the text, if any (its alpha is the box's opacity).
    pub background: Option<u32>,
    /// An outline, if any.
    pub stroke: Option<u32>,
    pub shadow: bool,
    pub align: TextAlign,
    /// The text's width as a fraction of the frame's (0.1 to 1.0).
    pub width: f64,
}

/// Where a selected item sits on the frame, in frame pixels, for drawing its outline and for
/// moving it with a finger.
#[derive(Debug, Clone, uniffi::Record)]
pub struct Placement {
    /// Centre.
    pub x: f64,
    pub y: f64,
    /// Untransformed size of the content.
    pub width: f64,
    pub height: f64,
    /// Scale (1.0 = as placed) and rotation (degrees, clockwise).
    pub scale: f64,
    pub rotation: f64,
}

fn hex(argb: u32) -> String {
    format!("#{:06x}", argb & 0x00ff_ffff)
}

fn alpha(argb: u32) -> f64 {
    f64::from(argb >> 24) / 255.0 * 100.0
}

fn to_argb(c: &[f32; 4]) -> u32 {
    let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u32;
    (b(c[3]) << 24) | (b(c[0]) << 16) | (b(c[1]) << 8) | b(c[2])
}

/// The default size of new text: 13 % of the frame's short side, big enough to read on a phone.
fn default_size(w: u32, h: u32) -> f64 {
    f64::from(w.min(h)) * 0.13
}

/// Add a 4-second text clip at the playhead on the lowest free overlay lane. Blank text makes
/// nothing.
pub(crate) fn add_text(s: &mut Session, text: &str) -> Result<Option<u64>, MobileError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let (_, seq) = model::sequence(s)?;
    let (w, h) = (seq.settings.width, seq.settings.height);
    let rate = s.sequence_rate();
    let at = rate.snap(s.playhead());
    let end = at + rate.snap_nearest(filmcraft_time::Tick::from_seconds_f64(STILL_SECONDS));
    // the lowest overlay lane free there (never the main track)
    let track = edits::free_lane_index(s, filmcraft_project::TrackKind::Video, 1, None, at, end, None)?;
    let clip = s.edit_group("Add Text", |s| {
        let r = s.execute(
            "graphics.newText",
            json!({
                "text": text, "time": at.0, "seconds": STILL_SECONDS, "size": default_size(w, h),
                "font": "Inter", "fontStyle": "SemiBold", "box": [w, 1], "track": track,
            }),
        )?;
        let clip = r["clip"].as_u64().ok_or_else(|| filmcraft_engine::EngineError::Other("The text could not be added.".into()))?;
        // a box the frame's width, as tall as the text, centred in the frame
        s.execute("graphics.set", json!({"clip": clip, "layer": 0, "props": {"align": "Center", "box_height": 0}}))?;
        recenter(s, clip, f64::from(w) / 2.0, f64::from(h) / 2.0)?;
        Ok(clip)
    })?;
    ex(s, "timeline.select", json!({"clips": [clip]}))?;
    Ok(Some(clip))
}

/// Anchor a text layer at its box's centre and put that centre at (`cx`, `cy`): so it stays
/// put when the text or its size changes, and turns and scales about its middle.
fn recenter(s: &mut Session, clip: u64, cx: f64, cy: f64) -> filmcraft_engine::Result<()> {
    let v = s.execute("graphics.list", json!({"clip": clip}))?;
    let l = v["layers"].as_array().and_then(|a| a.first()).cloned().unwrap_or_default();
    let num = |x: &Value| x.as_f64().filter(|v| v.is_finite()).unwrap_or(0.0);
    let lb = &l["localBounds"];
    let (bw, bh) = (num(&lb[2]) - num(&lb[0]), num(&lb[3]) - num(&lb[1]));
    s.execute("graphics.set", json!({"clip": clip, "layer": 0, "props": {"anchor": [num(&lb[0]) + bw / 2.0, num(&lb[1]) + bh / 2.0], "position": [cx, cy]}}))?;
    Ok(())
}

/// The centre of a text clip's box on the frame.
fn center(s: &mut Session, clip: u64) -> Option<(f64, f64)> {
    placement(s, clip).ok().map(|p| (p.x, p.y))
}

/// Change a text clip's text; blank text deletes the clip.
pub(crate) fn set_text(s: &mut Session, id: u64, text: &str) -> Result<(), MobileError> {
    if text.trim().is_empty() {
        return edits::delete(s, id);
    }
    let (cx, cy) = center(s, id).unwrap_or((0.0, 0.0));
    s.edit_group("Edit Text", |s| {
        s.execute("graphics.setText", json!({"clip": id, "layer": 0, "text": text}))?;
        recenter(s, id, cx, cy)
    })?;
    Ok(())
}

fn layer(c: &TrackItem) -> Option<&filmcraft_project::EffectInstance> {
    c.effects.iter().find(|e| e.effect == TEXT_LAYER)
}

fn p<'a>(e: &'a filmcraft_project::EffectInstance, id: &str) -> Option<&'a ParamValue> {
    e.param(id).map(|p| &p.value)
}

fn f(e: &filmcraft_project::EffectInstance, id: &str, d: f64) -> f64 {
    match p(e, id) {
        Some(ParamValue::Float(v)) => *v,
        _ => d,
    }
}

fn b(e: &filmcraft_project::EffectInstance, id: &str) -> bool {
    matches!(p(e, id), Some(ParamValue::Bool(true)))
}

fn color(e: &filmcraft_project::EffectInstance, id: &str) -> [f32; 4] {
    match p(e, id) {
        Some(ParamValue::Color(c)) => *c,
        _ => [1.0, 1.0, 1.0, 1.0],
    }
}

fn text_p(e: &filmcraft_project::EffectInstance, id: &str) -> String {
    match p(e, id) {
        Some(ParamValue::Text(t)) => t.clone(),
        _ => String::new(),
    }
}

/// A text clip's style.
pub(crate) fn style(s: &Session, id: u64) -> Result<TextStyle, MobileError> {
    let (_, seq) = model::sequence(s)?;
    let c = seq.find_item(ClipId(id)).map(|x| x.1).ok_or_else(|| MobileError::Command("That text is gone.".into()))?;
    let e = layer(c).ok_or_else(|| MobileError::Command("That clip has no text.".into()))?;
    let w = f64::from(seq.settings.width.max(1));
    let align = match p(e, "align") {
        Some(ParamValue::Choice(1)) => TextAlign::Center,
        Some(ParamValue::Choice(2)) => TextAlign::Right,
        _ => TextAlign::Left,
    };
    let bg = b(e, "background").then(|| {
        let mut c = color(e, "background_color");
        c[3] = (f(e, "background_opacity", 100.0) / 100.0) as f32;
        to_argb(&c)
    });
    let box_w = f(e, "box_width", 0.0);
    Ok(TextStyle {
        font: text_p(e, "font"),
        font_style: text_p(e, "font_style"),
        size: f(e, "size", 100.0),
        color: to_argb(&color(e, "fill_color")),
        background: bg,
        stroke: b(e, "stroke").then(|| to_argb(&color(e, "stroke_color"))),
        shadow: b(e, "shadow"),
        align,
        width: if box_w > 0.0 { (box_w / w).clamp(0.1, 1.0) } else { 1.0 },
    })
}

fn props(st: &TextStyle, frame_w: u32) -> Value {
    let width = if st.width.is_finite() { st.width.clamp(0.1, 1.0) } else { 1.0 };
    let size = if st.size.is_finite() { st.size.clamp(4.0, 2000.0) } else { 100.0 };
    json!({
        "font": st.font, "font_style": st.font_style, "size": size,
        "fill": true, "fill_color": hex(st.color),
        "background": st.background.is_some(),
        "background_color": hex(st.background.unwrap_or(0)),
        "background_opacity": st.background.map(alpha).unwrap_or(100.0),
        "background_size": size * 0.25, "background_radius": size * 0.1,
        "stroke": st.stroke.is_some(), "stroke_color": hex(st.stroke.unwrap_or(0xff00_0000)), "stroke_width": (size * 0.06).max(1.0),
        "shadow": st.shadow, "shadow_opacity": 60.0, "shadow_distance": size * 0.06, "shadow_blur": size * 0.2,
        "align": match st.align { TextAlign::Left => "Left", TextAlign::Center => "Center", TextAlign::Right => "Right" },
        "box_width": (f64::from(frame_w) * width).round(),
        "box_height": 0,
    })
}

/// Restyle a text clip; `merge` folds a drag into one undo step.
pub(crate) fn set_style(s: &mut Session, id: u64, st: &TextStyle, merge: bool) -> Result<(), MobileError> {
    let (_, seq) = model::sequence(s)?;
    let w = seq.settings.width;
    let (cx, cy) = center(s, id).unwrap_or((0.0, 0.0));
    let key = format!("style:{id}");
    // a drag (merge) is one undo step: keep the centre in the same merged edit
    let mut q = json!({"clip": id, "layer": 0, "props": props(st, w)});
    if merge {
        q["merge"] = json!(key);
    }
    ex(s, "graphics.set", q)?;
    let v = ex(s, "graphics.list", json!({"clip": id}))?;
    let l = v["layers"].as_array().and_then(|a| a.first()).cloned().unwrap_or_default();
    let num = |x: &Value| x.as_f64().filter(|v| v.is_finite()).unwrap_or(0.0);
    let lb = &l["localBounds"];
    let (bw, bh) = (num(&lb[2]) - num(&lb[0]), num(&lb[3]) - num(&lb[1]));
    let mut r = json!({"clip": id, "layer": 0, "props": {"anchor": [num(&lb[0]) + bw / 2.0, num(&lb[1]) + bh / 2.0], "position": [cx, cy]}});
    if merge {
        r["merge"] = json!(key);
    }
    ex(s, "graphics.set", r)?;
    Ok(())
}

/// Give every text clip this style (keeping each one's size).
pub(crate) fn set_style_everywhere(s: &mut Session, st: &TextStyle) -> Result<(), MobileError> {
    let (_, seq) = model::sequence(s)?;
    let ids: Vec<u64> = seq.video_tracks.iter().flat_map(|t| t.items.iter()).filter(|c| layer(c).is_some()).map(|c| c.id.0).collect();
    s.edit_group("Apply To All", |s| {
        for id in ids {
            let own = style(s, id).map_err(|e| filmcraft_engine::EngineError::Other(e.to_string()))?;
            let st = TextStyle { size: own.size, ..st.clone() };
            let w = s.active_sequence().map(|q| q.settings.width).unwrap_or(1080);
            s.execute("graphics.set", json!({"clip": id, "layer": 0, "props": props(&st, w)}))?;
        }
        Ok(())
    })?;
    Ok(())
}

struct Preset {
    id: &'static str,
    name: &'static str,
    font: &'static str,
    font_style: &'static str,
    color: u32,
    background: Option<u32>,
    stroke: Option<u32>,
    shadow: bool,
}

/// FilmCraft's text styles.
const PRESETS: &[Preset] = &[
    Preset { id: "classic", name: "Classic", font: "Inter", font_style: "SemiBold", color: 0xffff_ffff, background: None, stroke: None, shadow: true },
    Preset {
        id: "serif",
        name: "Serif",
        font: "Noto Serif",
        font_style: "Regular",
        color: 0xffff_ffff,
        background: Some(0xcc12_1212),
        stroke: None,
        shadow: false,
    },
    Preset {
        id: "paper",
        name: "Paper",
        font: "Noto Serif",
        font_style: "Regular",
        color: 0xff11_1111,
        background: Some(0xffff_ffff),
        stroke: None,
        shadow: false,
    },
    Preset { id: "marker", name: "Marker", font: "Inter", font_style: "Bold", color: 0xffff_ffff, background: Some(0xffe8_a400), stroke: None, shadow: false },
    Preset {
        id: "terminal",
        name: "Terminal",
        font: "JetBrains Mono",
        font_style: "Regular",
        color: 0xfff2_f2f2,
        background: Some(0xff11_1111),
        stroke: None,
        shadow: false,
    },
    Preset { id: "pop", name: "Pop", font: "Inter", font_style: "Bold", color: 0xffff_ffff, background: Some(0xffe0_2a6a), stroke: None, shadow: false },
    Preset {
        id: "night",
        name: "Night",
        font: "Inter",
        font_style: "SemiBold",
        color: 0xff8f_b4ff,
        background: Some(0xff16_1a40),
        stroke: None,
        shadow: false,
    },
    Preset {
        id: "outline",
        name: "Outline",
        font: "Inter",
        font_style: "Bold",
        color: 0xffff_ffff,
        background: None,
        stroke: Some(0xff00_0000),
        shadow: false,
    },
    Preset { id: "sunny", name: "Sunny", font: "Inter", font_style: "Bold", color: 0xffff_d60a, background: None, stroke: Some(0xff1a_1a1a), shadow: true },
    Preset { id: "soft", name: "Soft", font: "Inter", font_style: "Medium", color: 0xff1b_1b1b, background: Some(0xccff_f4e6), stroke: None, shadow: false },
    // ---- Drift-Inspired Styles ----
    Preset { id: "glitch", name: "Glitch", font: "JetBrains Mono", font_style: "Bold", color: 0xff00ffff, background: Some(0xff000000), stroke: Some(0xffff0000), shadow: true },
    Preset { id: "comic", name: "Comic", font: "Bebas Neue", font_style: "Bold", color: 0xffffff00, background: Some(0xff000000), stroke: Some(0xff000000), shadow: true },
    Preset { id: "fire", name: "Fire", font: "Archivo Black", font_style: "Regular", color: 0xffff4500, background: None, stroke: Some(0xffff0000), shadow: true },
    Preset { id: "ice", name: "Ice", font: "Inter", font_style: "Bold", color: 0xff00ffff, background: Some(0xff000080), stroke: None, shadow: true },
    Preset { id: "candy", name: "Candy", font: "Inter", font_style: "Bold", color: 0xffff69b4, background: None, stroke: Some(0xffff1493), shadow: false },
    Preset { id: "sticker", name: "Sticker", font: "Inter", font_style: "Bold", color: 0xffffffff, background: Some(0xffff6b6b), stroke: Some(0xff000000), shadow: true },
    Preset { id: "rainbow_wave", name: "Rainbow wave", font: "Bebas Neue", font_style: "Regular", color: 0xffff0000, background: None, stroke: None, shadow: false },
    Preset { id: "cinematic", name: "Cinematic", font: "Noto Serif", font_style: "Regular", color: 0xffd4af37, background: None, stroke: None, shadow: true },
    Preset { id: "shimmer", name: "Shimmer", font: "Inter", font_style: "Light", color: 0xffe0e0e0, background: None, stroke: None, shadow: true },
    Preset { id: "sketch", name: "Sketch", font: "Caveat", font_style: "Regular", color: 0xff000000, background: None, stroke: None, shadow: false },
    Preset { id: "editorial", name: "Editorial", font: "Noto Serif", font_style: "Italic", color: 0xff333333, background: None, stroke: None, shadow: false },
    Preset { id: "one_word_colour", name: "One word colour", font: "Inter", font_style: "Bold", color: 0xffff0000, background: None, stroke: None, shadow: false },
    Preset { id: "word_background", name: "Word background", font: "Inter", font_style: "Bold", color: 0xffffffff, background: Some(0xffff0000), stroke: None, shadow: false },
    Preset { id: "sentence_background", name: "Sentence background", font: "Inter", font_style: "Regular", color: 0xffffffff, background: Some(0xffffc107), stroke: None, shadow: false },
    Preset { id: "karaoke_pop", name: "Karaoke pop", font: "Inter", font_style: "Bold", color: 0xffffff00, background: None, stroke: None, shadow: true },
    Preset { id: "karaoke_highlight", name: "Karaoke highlight", font: "Inter", font_style: "Bold", color: 0xffffffff, background: Some(0xff00ff00), stroke: None, shadow: false },
    Preset { id: "mirage", name: "Mirage", font: "Inter", font_style: "Light", color: 0xff00ffff, background: None, stroke: None, shadow: true },
    Preset { id: "underline", name: "Underline", font: "Noto Serif", font_style: "Regular", color: 0xffffffff, background: None, stroke: Some(0xffff0000), shadow: false },
    Preset { id: "bulky", name: "Bulky", font: "Archivo Black", font_style: "Regular", color: 0xffffffff, background: Some(0xff000000), stroke: None, shadow: true },
    Preset { id: "word_outline", name: "Word outline", font: "Inter", font_style: "Bold", color: 0xffffffff, background: None, stroke: Some(0xff000000), shadow: false },
    Preset { id: "gold", name: "Gold", font: "Noto Serif", font_style: "Bold", color: 0xffffd700, background: None, stroke: None, shadow: true },
    Preset { id: "chrome", name: "Chrome", font: "Inter", font_style: "Bold", color: 0xffc0c0c0, background: None, stroke: Some(0xff000000), shadow: true },
    Preset { id: "retro_3d", name: "Retro 3D", font: "Archivo Black", font_style: "Regular", color: 0xffff6b6b, background: None, stroke: Some(0xff000000), shadow: true },

];

pub(crate) fn presets() -> Vec<PresetInfo> {
    PRESETS.iter().map(|p| PresetInfo { id: p.id.into(), name: p.name.into() }).collect()
}

/// The style preset `id` would give a clip now styled `own` (size, alignment and width kept).
pub(crate) fn preset_style(id: &str, own: &TextStyle) -> Option<TextStyle> {
    let p = PRESETS.iter().find(|p| p.id == id)?;
    Some(TextStyle {
        font: p.font.into(),
        font_style: p.font_style.into(),
        color: p.color,
        background: p.background,
        stroke: p.stroke,
        shadow: p.shadow,
        ..own.clone()
    })
}

/// The style a text clip had before any preset: the phone's plain default.
pub(crate) fn plain_style(own: &TextStyle) -> TextStyle {
    TextStyle { font: "Inter".into(), font_style: "SemiBold".into(), color: 0xffff_ffff, background: None, stroke: None, shadow: false, ..own.clone() }

}

/// The font families text can use, sorted.
pub(crate) fn fonts(s: &mut Session) -> Vec<String> {
    let Ok(v) = s.execute("fonts.list", json!({"system": true})) else { return vec!["Inter".into()] };
    let mut names: Vec<String> = v.as_array().map(|a| a.iter().filter_map(|f| f["family"].as_str().map(str::to_string)).collect()).unwrap_or_default();
    // the phone's per-script Noto families (hundreds) are not title fonts
    names.retain(|n| {
        let script = (n.starts_with("Noto Sans ") || n.starts_with("Noto Serif ")) && !n.ends_with(" Display");
        !script && !n.is_empty()
    });
    names.sort_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

/// Where a text clip's layer sits on the frame.
pub(crate) fn placement(s: &mut Session, id: u64) -> Result<Placement, MobileError> {
    let v = ex(s, "graphics.list", json!({"clip": id}))?;
    let l = v["layers"].as_array().and_then(|a| a.first()).ok_or_else(|| MobileError::Command("That clip has no text.".into()))?;
    let num = |x: &Value, d: f64| x.as_f64().filter(|v| v.is_finite()).unwrap_or(d);
    let quad: Vec<(f64, f64)> =
        l["quad"].as_array().map(|q| q.iter().filter_map(|p| Some((p.get(0)?.as_f64()?, p.get(1)?.as_f64()?))).collect()).unwrap_or_default();
    let (cx, cy) = if quad.len() == 4 {
        (quad.iter().map(|p| p.0).sum::<f64>() / 4.0, quad.iter().map(|p| p.1).sum::<f64>() / 4.0)
    } else {
        (num(&l["position"][0], 0.0), num(&l["position"][1], 0.0))
    };
    let lb = &l["localBounds"];
    let (scale, rotation) = (num(&l["scale"], 100.0) / 100.0, num(&l["rotation"], 0.0));
    // the letters themselves when they can be measured, so the outline hugs them
    if let Some((x, y, width, height)) = ink(s, id) {
        return Ok(Placement { x, y, width, height, scale, rotation });
    }
    Ok(Placement { x: cx, y: cy, width: num(&lb[2], 0.0) - num(&lb[0], 0.0), height: num(&lb[3], 0.0) - num(&lb[1], 0.0), scale, rotation })
}

/// The text's lines as laid out (each from its first letter to its last, ascent to descent),
/// rather than the box they wrap in: centre on the frame and unscaled size.
fn ink(s: &Session, id: u64) -> Option<(f64, f64, f64, f64)> {
    let (_, seq) = model::sequence(s).ok()?;
    let it = model::find(seq, ClipId(id))?.clip;
    let size = match s.project.item(it.item).map(|p| &p.kind) {
        Some(ItemKind::Graphic { width, height, .. }) => (*width, *height),
        _ => (seq.settings.width, seq.settings.height),
    };
    let last = (it.end() - Tick(1)).max(it.start);
    let mt = it.source_time_at(s.playhead().max(it.start).min(last));
    let specs = graphic_clip::item_layer_specs(it, mt, size);
    let spec = specs.iter().map(|(_, sp)| sp).find(|sp| matches!(&sp.content, LayerContent::Text(t) if !t.vertical))?;
    let LayerContent::Text(t) = &spec.content else { return None };
    let layout = graphic_clip::text_layout(t);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for line in layout.lines.iter().filter(|l| l.width > 0.0) {
        b = [b[0].min(line.x), b[1].min(line.baseline - line.ascent), b[2].max(line.x + line.width), b[3].max(line.baseline + line.descent)];
    }
    if !(b[2] > b[0] && b[3] > b[1]) {
        return None;
    }
    let mid = Vec2::new(f64::from(b[0] + b[2]) / 2.0, f64::from(b[1] + b[3]) / 2.0);
    let c = graphic_clip::layer_matrix(spec).apply(mid);
    let (w, h) = (f64::from(b[2] - b[0]), f64::from(b[3] - b[1]));
    [c.x, c.y, w, h].iter().all(|v| v.is_finite()).then_some((c.x, c.y, w, h))
}

// ---- Drift-style presets (reimplementación propia; valores de referencia a 1080 px) ----

/// Props completas de `graphics.set` para un preset, escaladas por `k = lado_corto/1080`.
fn drift_props(id: &str, k: f64) -> Option<Value> {
    let px = |v: f64| (v * k).round();
    let font = |f: &str, st: &str, sz: f64| json!({"font": f, "font_style": st, "size": px(sz), "leading": px(sz * 0.2)});
    let stroke = |c: &str, w: f64| json!({"stroke": true, "stroke_color": c, "stroke_width": px(w), "stroke_type": "Outer"});
    let stroke2 = |c: &str, w: f64| json!({"stroke2": true, "stroke2_color": c, "stroke2_width": px(w), "stroke2_type": "Outer"});
    let shadow = |c: &str, op: f64, ang: f64, d: f64, blur: f64| json!({"shadow": true, "shadow_color": c, "shadow_opacity": op, "shadow_angle": ang, "shadow_distance": px(d), "shadow_size": 0, "shadow_blur": px(blur)});
    let glow = |c: &str, blur: f64, op: f64| json!({"glow_on": true, "glow_color": c, "glow_blur": px(blur), "glow_opacity": op});
    let extrude = |c: &str, depth: f64, angle: f64, darken: f64| json!({"extrude_on": true, "extrude_color": c, "extrude_depth": px(depth), "extrude_angle": angle, "extrude_darken": darken});
    let grad = |a: &str, b: &str, ang: f64| json!({"fill_kind": "Linear Gradient", "gradient_start": a, "gradient_end": b, "gradient_angle": ang, "fill_color": a});
    let grad3 = |a: &str, m: &str, mp: f64, b: &str, ang: f64| json!({"fill_kind": "Linear Gradient", "gradient_start": a, "gradient_mid_on": true, "gradient_mid": m, "gradient_mid_pos": mp, "gradient_end": b, "gradient_angle": ang, "fill_color": a});
    let mut p = json!({
        "fill": true, "fill_kind": "Solid", "fill_color": "#ffffff",
        "stroke": false, "stroke_color": "#000000", "stroke_width": 0, "stroke_type": "Outer",
        "stroke2": false, "stroke2_color": "#000000", "stroke2_width": 0, "stroke2_type": "Outer",
        "background": false, "background_color": "#000000", "background_opacity": 100, "background_size": 0, "background_radius": 0,
        "shadow": false, "shadow_color": "#000000", "shadow_opacity": 60, "shadow_angle": 180, "shadow_distance": 0, "shadow_size": 0, "shadow_blur": 0,
        "align": "Center", "caps": "Normal", "tracking": 0, "underline": false,
    });
    let merge = |p: &mut Value, v: Value| { for (kk, vv) in v.as_object().unwrap() { p[kk.as_str()] = vv.clone(); } };
    match id {
        "impact" => { merge(&mut p, font("Anton", "Regular", 120.0)); merge(&mut p, json!({"tracking": 16.7})); merge(&mut p, grad3("#ffe678", "#ff5014", 50.0, "#780a00", 90.0)); merge(&mut p, stroke("#000000", 4.0)); merge(&mut p, shadow("#000000", 60.0, 180.0, 8.0, 14.0)); }
        "pop" => { merge(&mut p, font("Fredoka", "SemiBold", 80.0)); merge(&mut p, grad("#ff6ec7", "#7873f5", 0.0)); merge(&mut p, stroke("#ffffff", 5.0)); merge(&mut p, stroke2("#000000", 9.0)); }
        "neon" => { merge(&mut p, font("Bebas Neue", "Regular", 110.0)); merge(&mut p, json!({"tracking": 36.4})); merge(&mut p, json!({"fill_color": "#ebffff"})); merge(&mut p, stroke("#00dcff", 2.0)); merge(&mut p, shadow("#00dcff", 50.0, 180.0, 0.0, 40.0)); }
        "hormozi" => { merge(&mut p, font("Anton", "Regular", 96.0)); merge(&mut p, json!({"caps": "All Caps"})); merge(&mut p, stroke("#000000", 9.0)); merge(&mut p, shadow("#000000", 60.0, 180.0, 6.0, 10.0)); }
        "one_word_colour" => { merge(&mut p, font("Montserrat", "ExtraBold", 84.0)); merge(&mut p, stroke("#000000", 3.0)); merge(&mut p, shadow("#000000", 60.0, 180.0, 4.0, 8.0)); }
        "word_background" => { merge(&mut p, font("Inter", "ExtraBold", 80.0)); merge(&mut p, stroke("#000000", 2.0)); }
        "karaoke_pop" => { merge(&mut p, font("League Spartan", "Black", 88.0)); merge(&mut p, json!({"caps": "All Caps"})); merge(&mut p, shadow("#000000", 50.0, 180.0, 3.0, 12.0)); }
        "karaoke_highlight" => { merge(&mut p, font("Inter", "ExtraBold", 78.0)); merge(&mut p, stroke("#000000", 2.0)); }
        "comic" => { merge(&mut p, font("Fredoka", "Bold", 92.0)); merge(&mut p, json!({"fill_color": "#ffd640"})); merge(&mut p, stroke("#000000", 6.0)); merge(&mut p, stroke2("#ffffff", 10.0)); merge(&mut p, shadow("#000000", 100.0, 135.0, 8.0, 0.0)); }
        "fire" => { merge(&mut p, font("Anton", "Regular", 110.0)); merge(&mut p, json!({"tracking": 18.2})); merge(&mut p, grad3("#ffe678", "#ff5014", 50.0, "#780a00", 90.0)); merge(&mut p, shadow("#ff7800", 80.0, 180.0, 0.0, 22.0)); }
        "bulky" => { merge(&mut p, font("Archivo Black", "Regular", 78.0)); merge(&mut p, json!({"align": "Left"})); }
        "sticker" => { merge(&mut p, font("Plus Jakarta Sans", "ExtraBold", 80.0)); merge(&mut p, stroke("#ff3b30", 4.0)); merge(&mut p, stroke2("#ffffff", 14.0)); merge(&mut p, shadow("#000000", 35.0, 180.0, 4.0, 0.0)); }
        "glitch" => { merge(&mut p, font("DM Sans", "ExtraBold", 88.0)); }
        _ => return None,
    }
    Some(p)
}

/// Rangos (índices de carácter) de cada palabra de `text`.
fn word_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut n = 0usize;
    for (i, c) in text.chars().enumerate() {
        n = i + 1;
        if c.is_whitespace() { if let Some(a) = start.take() { out.push((a, i)); } }
        else if start.is_none() { start = Some(i); }
    }
    if let Some(a) = start { out.push((a, n)); }
    out
}

/// Acentos por palabra estáticos del preset (runs vacíos limpian los anteriores).
fn word_runs(preset: &str, text: &str, k: f64) -> Vec<Value> {
    let words = word_ranges(text);
    match preset {
        "one_word_colour" => words.iter().enumerate().filter(|(i, _)| i % 3 == 0)
            .map(|(_, (a, b))| json!({"start": a, "end": b, "fill": [1.0, 0.231, 0.188, 1.0]})).collect(),
        "word_background" => words.iter().map(|(a, b)| json!({"start": a, "end": b, "pill": [[0.898, 0.157, 0.157, 1.0], 8.0, 6.0]})).collect(),
        "karaoke_highlight" => words.iter().map(|(a, b)| json!({"start": a, "end": b, "pill": [[0.133, 0.773, 0.369, 1.0], 8.0, 8.0]})).collect(),
        "bulky" => words.iter().map(|(a, b)| json!({"start": a, "end": b, "pill": [[0.0, 0.0, 0.0, 0.92], 8.0, 2.0], "size": if words.first() == Some(&(a, b)) { (78.0 * 1.35 * k).round() } else { 78.0 * k }})).collect(),
        _ => Vec::new(),
    }
}

/// Aplica un preset Drift completo (apariencia + acentos por palabra) a un clip de texto.
pub(crate) fn apply_preset(s: &mut Session, id: u64, preset: &str) -> Result<(), MobileError> {
    let (_, seq) = model::sequence(s)?;
    let k = f64::from(seq.settings.width.min(seq.settings.height).max(1)) / 1080.0;
    let props = drift_props(preset, k).ok_or_else(|| MobileError::Command(format!("Unknown style {preset}.")))?;
    let (cx, cy) = center(s, id).unwrap_or((0.0, 0.0));
    ex(s, "graphics.set", json!({"clip": id, "layer": 0, "props": props}))?;
    let v = ex(s, "graphics.list", json!({"clip": id}))?;
    let text = v["layers"][0]["text"].as_str().unwrap_or("").to_string();
    ex(s, "graphics.setRuns", json!({"clip": id, "layer": 0, "runs": word_runs(preset, &text, k)}))?;
    recenter(s, id, cx, cy).map_err(|e| MobileError::Command(e.to_string()))?;
    Ok(())
}
