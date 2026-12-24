//! Built-in Drift-style transition catalog (CPU evaluators).

use std::sync::OnceLock;

use crate::Catalog;

/// Raw `transition.json` documents for the nine ids older projects use.
/// Kept as data so the package grammar is the single source of truth.
const DOCS: &[&str] = &[
    r#"{"id":"crossfade","displayName":"Crossfade","category":"Dissolve"}"#,
    r#"{"id":"dip","displayName":"Dip to Black","category":"Dissolve","audioCurve":"dip"}"#,
    r#"{"id":"dip_white","displayName":"Dip to White","category":"Dissolve","audioCurve":"dip"}"#,
    r#"{"id":"wipe_left","displayName":"Wipe Left","category":"Wipe"}"#,
    r#"{"id":"wipe_right","displayName":"Wipe Right","category":"Wipe"}"#,
    r#"{"id":"wipe_up","displayName":"Wipe Up","category":"Wipe"}"#,
    r#"{"id":"wipe_down","displayName":"Wipe Down","category":"Wipe"}"#,
    r#"{"id":"push_left","displayName":"Push Left","category":"Slide"}"#,
    r#"{"id":"zoom_in","displayName":"Zoom In","category":"Transform"}"#,
];

/// The process-wide catalog.
#[must_use]
pub fn global() -> &'static Catalog {
    static CAT: OnceLock<Catalog> = OnceLock::new();
    CAT.get_or_init(|| {
        let docs: Vec<String> = DOCS.iter().map(|s| (*s).to_string()).collect();
        Catalog::from_json_documents(&docs).expect("built-in drift catalog must parse")
    })
}

/// Whether `id` resolves to a Drift package (so the compositor can route it).
#[must_use]
pub fn has(id: &str) -> bool {
    global().get(id).is_some()
}

#[cfg(test)]
mod tests {
    use super::{global, has};

    #[test]
    fn catalog_is_ready_and_complete() {
        assert_eq!(global().len(), 9);
        assert!(has("crossfade") && has("zoom_in"));
        assert!(!has("not_a_drift_id"));
    }
}
// Force rebuild
