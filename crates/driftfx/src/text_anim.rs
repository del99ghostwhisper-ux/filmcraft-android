//! Deterministic text entrance/exit curves (pure f32, no GPU, no deps).

/// Animated state of a text layer at a given progress.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextAnim {
    pub alpha: f32,
    pub dx: f32,
    pub dy: f32,
    pub scale: f32,
    pub rot: f32,
}

const OFF: f32 = 80.0;
const TAU: f32 = std::f32::consts::TAU;

/// The 30 entrance ids. Exit reuses the SAME ids mirrored in time, so both
/// tabs always have an identical count.
pub const ANIMS: &[&str] = &[
    "fade", "slide_down", "slide_up", "slide_left", "slide_right",
    "zoom_in", "zoom_out", "colour_wave", "wipe", "drop",
    "spin", "flip", "rain", "converge", "pop",
    "blur", "typewriter", "type_blur", "rise", "bounce",
    "fade_up", "snap", "rubber_stamp", "blur_word", "glitch",
    "skew_slide", "squash_stretch", "flicker", "focus", "open",
];

#[must_use]
pub fn has(id: &str) -> bool { ANIMS.contains(&id) }

fn fract(x: f32) -> f32 { x - x.floor() }

fn entrance(id: &str, p: f32) -> TextAnim {
    let p = p.clamp(0.0, 1.0);
    let (a, dx, dy, s, r) = match id {
        "fade" => (p, 0.0, 0.0, 1.0, 0.0),
        "slide_down" => (p, 0.0, (p - 1.0) * OFF, 1.0, 0.0),
        "slide_up" => (p, 0.0, (1.0 - p) * OFF, 1.0, 0.0),
        "slide_left" => (p, (1.0 - p) * OFF, 0.0, 1.0, 0.0),
        "slide_right" => (p, (p - 1.0) * OFF, 0.0, 1.0, 0.0),
        "zoom_in" => (p, 0.0, 0.0, 0.5 + 0.5 * p, 0.0),
        "zoom_out" => (p, 0.0, 0.0, 2.0 - p, 0.0),
        "colour_wave" => (p, 0.0, (1.0 - p) * OFF * 0.5 * (p * 6.0).sin(), 1.0, 0.0),
        "wipe" => (p, 0.0, 0.0, 1.0, 0.0),
        "drop" => (p, 0.0, (p - 1.0) * OFF, 1.0, 0.0),
        "spin" => (p, 0.0, 0.0, 1.0, (1.0 - p) * TAU),
        "flip" => (p, 0.0, 0.0, 1.0, (1.0 - p) * std::f32::consts::PI),
        "rain" => (p, 0.0, (p - 1.0) * OFF * 2.0, 1.0, 0.0),
        "converge" => (p, 0.0, 0.0, 1.5 - 0.5 * p, 0.0),
        "pop" => (p, 0.0, 0.0, 0.6 + 0.4 * p + 0.3 * (p * TAU).sin() * (1.0 - p), 0.0),
        "blur" => (p, 0.0, 0.0, 1.0, 0.0),
        "typewriter" => (p, 0.0, 0.0, 1.0, 0.0),
        "type_blur" => (p, 0.0, 0.0, 1.0, 0.0),
        "rise" => (p, 0.0, (1.0 - p) * OFF, 1.0, 0.0),
        "bounce" => (p, 0.0, (1.0 - p) * OFF - 20.0 * (p * 2.0 * TAU).sin() * (1.0 - p), 1.0, 0.0),
        "fade_up" => (p, 0.0, (1.0 - p) * OFF * 0.5, 1.0, 0.0),
        "snap" => (p, 0.0, 0.0, 1.0 + (1.0 - p) * (1.0 - p), 0.0),
        "rubber_stamp" => (p, 0.0, 0.0, 0.2 + 0.8 * p + 0.4 * (p * 3.0 * TAU).sin() * (1.0 - p), 0.0),
        "blur_word" => (p, 0.0, 0.0, 1.0, 0.0),
        "glitch" => (p, (fract(p * 13.0) - 0.5) * OFF * 2.0 * (1.0 - p), 0.0, 1.0, 0.0),
        "skew_slide" => (p, (1.0 - p) * OFF, 0.0, 1.0, (1.0 - p) * 0.3),
        "squash_stretch" => (p, 0.0, 0.0, 1.0 - 0.3 * (p * TAU).sin() * (1.0 - p), 0.0),
        "flicker" => ((p * (0.5 + 0.5 * (p * 10.0 * TAU).sin().abs())).clamp(0.0, 1.0), 0.0, 0.0, 1.0, 0.0),
        "focus" => (p, 0.0, 0.0, 1.3 - 0.3 * p, 0.0),
        "open" => (p, 0.0, (p - 1.0) * OFF * 0.3, 0.9 + 0.1 * p, 0.0),
        _ => (p, 0.0, 0.0, 1.0, 0.0),
    };
    TextAnim { alpha: a, dx, dy, scale: s, rot: r }
}

/// Evaluate a text animation. `out = true` mirrors time (exit).
#[must_use]
pub fn eval(id: &str, p: f32, out: bool) -> TextAnim {
    if out { entrance(id, 1.0 - p) } else { entrance(id, p) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entrance_exit_same_count() {
        assert_eq!(ANIMS.len(), 30);
        assert_eq!(eval("fade", 0.0, false).alpha, 0.0);
        assert_eq!(eval("fade", 0.0, true).alpha, 1.0);
    }
}
