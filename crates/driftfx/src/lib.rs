//! Drift-style transition packages for FilmCraft.
//!
//! Mirrors the package grammar of CutWire Drift (`transition.json`):
//! catalog metadata, typed parameters, per-instance easing and audio
//! curves, plus deterministic CPU evaluators over premultiplied
//! linear-light f32 RGBA buffers (see [`cpu`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub mod cpu;
pub mod builtin;
pub mod text_anim;

/// The nine ids older project files already reference (Drift keeps them too).
pub const LEGACY_IDS: [&str; 9] = [
    "crossfade", "dip", "dip_white", "wipe_left", "wipe_right",
    "wipe_up", "wipe_down", "push_left", "zoom_in",
];

/// How audio behaves across the transition window (Drift `audioCurve`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AudioCurve {
    Crossfade,
    Dip,
    Hold,
}

impl Default for AudioCurve {
    fn default() -> Self {
        Self::Crossfade
    }
}

/// Inspector parameter types; each also names a uniform/eval input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParamType {
    Float,
    Int,
    Bool,
    Color,
    Vec2,
    Enum,
}

impl Default for ParamType {
    fn default() -> Self {
        Self::Float
    }
}

fn default_one() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Param {
    pub identifier: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(rename = "type", default)]
    pub r#type: ParamType,
    #[serde(default)]
    pub min_value: f32,
    #[serde(default = "default_one")]
    pub max_value: f32,
    #[serde(default)]
    pub default_value: f32,
}

/// One transition package manifest (`transition.json`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub id: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub audio_curve: AudioCurve,
    #[serde(default)]
    pub parameters: Vec<Param>,
    #[serde(default)]
    pub fixed_params: BTreeMap<String, serde_json::Value>,
    /// Rust evaluator name; falls back to the id, then to crossfade.
    #[serde(default)]
    pub cpu_impl: Option<String>,
    /// Drift GPU pipeline, preserved verbatim for round-tripping.
    #[serde(default)]
    pub pipeline: Option<serde_json::Value>,
}

/// Per-instance easing curve; endpoints stay pinned (Drift rule).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Easing {
    Linear,
    Smooth,
    Natural,
    Bezier { x1: f32, y1: f32, x2: f32, y2: f32 },
    Custom { points: Vec<[f32; 2]> },
}

impl Default for Easing {
    fn default() -> Self {
        Self::Linear
    }
}

impl Easing {
    /// Remap a linear window position into eased progress, 0..=1.
    #[must_use]
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Smooth => t * t * (3.0 - 2.0 * t),
            Self::Natural => bezier(0.4, 0.0, 0.2, 1.0, t),
            Self::Bezier { x1, y1, x2, y2 } => bezier(*x1, *y1, *x2, *y2, t),
            Self::Custom { points } => polyline(points, t),
        }
    }
}

fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let mut u = t;
    for _ in 0..8 {
        let d = cubic_d(x1, x2, u);
        if d.abs() < 1e-6 {
            break;
        }
        u = (u - (cubic(x1, x2, u) - t) / d).clamp(0.0, 1.0);
    }
    cubic(y1, y2, u)
}

fn cubic(a: f32, b: f32, u: f32) -> f32 {
    let i = 1.0 - u;
    3.0 * i * i * u * a + 3.0 * i * u * u * b + u * u * u
}

fn cubic_d(a: f32, b: f32, u: f32) -> f32 {
    let i = 1.0 - u;
    3.0 * i * i * a + 6.0 * i * u * (b - a) + 3.0 * u * u * (1.0 - b)
}

fn polyline(points: &[[f32; 2]], t: f32) -> f32 {
    let mut prev = [0.0_f32, 0.0_f32];
    for pt in points.iter().chain([[1.0_f32, 1.0_f32]].iter()) {
        if t <= pt[0] {
            let span = pt[0] - prev[0];
            let k = if span > 1e-6 { (t - prev[0]) / span } else { 0.0 };
            return prev[1] + k * (pt[1] - prev[1]);
        }
        prev = *pt;
    }
    1.0
}

/// The loaded transition catalog.
#[derive(Debug, Default)]
pub struct Catalog {
    by_id: BTreeMap<String, Manifest>,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("manifest {index} is not valid JSON: {reason}")]
    InvalidJson { index: usize, reason: String },
    #[error("duplicate transition id `{id}`")]
    DuplicateId { id: String },
}

impl Catalog {
    /// Build from raw `transition.json` documents (Android assets, addons…).
    pub fn from_json_documents(docs: &[String]) -> Result<Self, CatalogError> {
        let mut by_id = BTreeMap::new();
        for (index, doc) in docs.iter().enumerate() {
            let m: Manifest = serde_json::from_str(doc).map_err(|e| CatalogError::InvalidJson {
                index,
                reason: e.to_string(),
            })?;
            let id = m.id.clone();
            if by_id.insert(id.clone(), m).is_some() {
                return Err(CatalogError::DuplicateId { id });
            }
        }
        Ok(Self { by_id })
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Manifest> {
        self.by_id.get(id)
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.by_id.keys().map(String::as_str)
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.by_id.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Evaluator name for a manifest: explicit `cpuImpl`, else its id.
    #[must_use]
    pub fn impl_name(m: &Manifest) -> &str {
        m.cpu_impl.as_deref().unwrap_or(m.id.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::{Catalog, Easing};

    #[test]
    fn easing_pins_endpoints() {
        let curves = [
            Easing::Linear,
            Easing::Smooth,
            Easing::Natural,
            Easing::Bezier { x1: 0.2, y1: 0.8, x2: 0.3, y2: 0.9 },
            Easing::Custom { points: vec![[0.25, 0.1], [0.75, 0.9]] },
        ];
        for e in &curves {
            assert!(e.apply(0.0).abs() < 1e-6);
            assert!((e.apply(1.0) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn parses_a_drift_manifest() {
        let doc = r#"{
            "id": "plasma_burn",
            "displayName": "Plasma Burn",
            "category": "heat",
            "order": 3,
            "audioCurve": "dip",
            "parameters": [
                { "identifier": "intensity", "displayName": "Intensity",
                  "type": "float", "minValue": 0.0, "maxValue": 2.0, "defaultValue": 1.0 }
            ]
        }"#
        .to_string();
        let cat = Catalog::from_json_documents(&[doc]).unwrap();
        let m = cat.get("plasma_burn").unwrap();
        assert_eq!(m.audio_curve, super::AudioCurve::Dip);
        assert_eq!(m.parameters[0].max_value, 2.0);
        assert!(super::LEGACY_IDS.contains(&"crossfade"));
    }
}
