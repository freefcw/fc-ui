//! # Animation Utilities and Presets
//!
//! Professional animation system providing smooth, polished easing functions and reusable
//! animation configurations for desktop application interfaces.
//! ## Features
//!
//! - **Easing Functions**: Mathematical easing curves for natural motion
//! - **Duration Presets**: Standardized timing values following UI guidelines
//! - **Animation Presets**: Ready-to-use animations for common interactions
//! - **Spring Physics**: Realistic bouncy animations with configurable parameters
//! - **Performance**: Optimized calculations with minimal runtime overhead
//!
//! ## Easing Categories
//!
//! - **Linear**: Constant velocity (rarely natural for UI)
//! - **Quadratic/Cubic/Quartic**: Smooth acceleration/deceleration
//! - **Exponential**: Dramatic acceleration (good for entrances)
//! - **Spring**: Natural bouncy motion with physics simulation
//! - **Back**: Slight overshoot for emphasis (subtle bounce effect)
//!
//! ## Usage Examples
//!
//! ### Basic Animation
//! ```rust,ignore
//! use fc_ui::animations::*;
//!
//! // Fade in with smooth easing
//! div()
//!     .with_animation(
//!         "fade-in",
//!         fade_in(Duration::from_millis(300)),
//!         |el, delta| el.opacity(delta)
//!     )
//! ```
//!
//! ### Spring Animation
//! ```rust,ignore
//! // Natural slide with bounce
//! div()
//!     .with_animation(
//!         "slide-spring",
//!         spring_slide(Duration::from_millis(400)),
//!         |el, delta| el.ml(px(-100.0 * (1.0 - delta)))
//!     )
//! ```
//!
//! ### Preset Usage
//! ```rust,ignore
//! // Use predefined animations
//! div().with_animation(
//!     "bounce",
//!     presets::bounce_in(),
//!     |el, delta| el.opacity(delta)
//! )
//! ```
//!
//! ## Design Decisions
//!
//! - **Performance First**: All calculations are lightweight and cache-friendly
//! - **Natural Motion**: Easing curves based on real-world physics observations
//! - **Consistency**: Standardized durations and easing across the library
//! - **Extensibility**: Easy to add custom easing functions and presets
//! - **GPUI Integration**: Seamless integration with GPUI's animation system
//!

use gpui::*;
use smallvec::SmallVec;
use std::time::Duration;

/// Standard animation durations following modern UI guidelines
pub mod durations {
    use std::time::Duration;

    /// Ultra fast (100ms) - for micro-interactions
    pub const ULTRA_FAST: Duration = Duration::from_millis(100);

    /// Very fast (150ms) - for subtle state changes
    pub const FASTEST: Duration = Duration::from_millis(150);

    /// Quick exit (120ms) - for small overlay dismissals (popovers, menus)
    pub const EXIT_QUICK: Duration = Duration::from_millis(120);

    /// Standard exit (250ms) - default for overlay dismissals (dialogs, toasts)
    pub const EXIT_STANDARD: Duration = Duration::from_millis(250);

    /// Fast (200ms) - for quick transitions
    pub const FAST: Duration = Duration::from_millis(200);

    /// Normal (300ms) - default for most animations
    pub const NORMAL: Duration = Duration::from_millis(300);

    /// Slow (400ms) - for emphasis
    pub const SLOW: Duration = Duration::from_millis(400);

    /// Very slow (500ms) - for dramatic effects
    pub const SLOWEST: Duration = Duration::from_millis(500);

    /// Extra slow (600ms) - for very dramatic effects
    pub const EXTRA_SLOW: Duration = Duration::from_millis(600);
}

/// Professional easing functions for smooth animations
/// Based on CSS cubic-bezier curves and spring physics
pub mod easings {
    /// Linear easing (no acceleration)
    pub fn linear(t: f32) -> f32 {
        t
    }

    /// Ease in quad - starts slow, accelerates
    pub fn ease_in_quad(t: f32) -> f32 {
        t * t
    }

    /// Ease out quad - starts fast, decelerates
    pub fn ease_out_quad(t: f32) -> f32 {
        t * (2.0 - t)
    }

    /// Ease in-out quad - smooth acceleration and deceleration
    pub fn ease_in_out_quad(t: f32) -> f32 {
        if t < 0.5 {
            2.0 * t * t
        } else {
            -1.0 + (4.0 - 2.0 * t) * t
        }
    }

    /// Ease in cubic - stronger acceleration
    pub fn ease_in_cubic(t: f32) -> f32 {
        t * t * t
    }

    /// Ease out cubic - stronger deceleration (most natural feeling)
    pub fn ease_out_cubic(t: f32) -> f32 {
        let t = t - 1.0;
        t * t * t + 1.0
    }

    /// Ease in-out cubic - smooth and professional (recommended default)
    pub fn ease_in_out_cubic(t: f32) -> f32 {
        if t < 0.5 {
            4.0 * t * t * t
        } else {
            let t = 2.0 * t - 2.0;
            1.0 + t * t * t / 2.0
        }
    }

    /// Ease in quart - very strong acceleration
    pub fn ease_in_quart(t: f32) -> f32 {
        t * t * t * t
    }

    /// Ease out quart - very smooth deceleration
    pub fn ease_out_quart(t: f32) -> f32 {
        let t = t - 1.0;
        1.0 - t * t * t * t
    }

    /// Ease in-out quart - very smooth both ways
    pub fn ease_in_out_quart(t: f32) -> f32 {
        if t < 0.5 {
            8.0 * t * t * t * t
        } else {
            let t = t - 1.0;
            1.0 - 8.0 * t * t * t * t
        }
    }

    /// Ease out expo - dramatic deceleration
    pub fn ease_out_expo(t: f32) -> f32 {
        if t >= 1.0 {
            1.0
        } else {
            1.0 - 2_f32.powf(-10.0 * t)
        }
    }

    /// Ease in-out expo - dramatic both ways
    pub fn ease_in_out_expo(t: f32) -> f32 {
        if t == 0.0 {
            0.0
        } else if t >= 1.0 {
            1.0
        } else if t < 0.5 {
            2_f32.powf(20.0 * t - 10.0) / 2.0
        } else {
            (2.0 - 2_f32.powf(-20.0 * t + 10.0)) / 2.0
        }
    }

    /// Spring easing - natural bouncy effect
    ///
    /// Starts at 0 and settles at 1 with a decaying oscillation. The output is
    /// intentionally not clamped so the bounce can overshoot 1.0, matching
    /// GPUI's `Animation::with_easing` semantics.
    pub fn spring(t: f32) -> f32 {
        if t >= 1.0 {
            return 1.0;
        }
        let damping = 0.7;
        let frequency = 1.5;
        let decay = (-damping * t * 10.0).exp();
        let oscillation = (frequency * t * std::f32::consts::PI * 2.0).cos();
        1.0 - decay * oscillation
    }

    /// Elastic easing - more pronounced spring effect
    ///
    /// The output is intentionally not clamped so the elastic wobble can
    /// overshoot 1.0, matching GPUI's `Animation::with_easing` semantics.
    pub fn elastic(t: f32) -> f32 {
        if t == 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let p = 0.3;
        let s = p / 4.0;
        let t_adj = t - 1.0;
        1.0 + (2_f32.powf(10.0 * t_adj)) * ((t_adj - s) * (2.0 * std::f32::consts::PI) / p).sin()
    }

    /// Smooth spring - subtle spring effect (recommended for UI)
    ///
    /// The output is intentionally not clamped so the subtle spring can
    /// overshoot 1.0, matching GPUI's `Animation::with_easing` semantics.
    pub fn smooth_spring(t: f32) -> f32 {
        if t >= 1.0 {
            return 1.0;
        }
        let damping = 0.9; // Increased damping for smoother effect
        let frequency = 1.0;
        let decay = (-damping * t * 10.0).exp();
        let oscillation = (frequency * t * std::f32::consts::PI * 2.0).sin();
        t + decay * oscillation * 0.1 // Very subtle spring
    }

    /// Back easing - slight overshoot for emphasis
    ///
    /// `c1` is deliberately smaller than the canonical 1.70158 for a subtle
    /// overshoot. The output is not clamped, matching GPUI's
    /// `Animation::with_easing` semantics.
    pub fn ease_out_back(t: f32) -> f32 {
        if t >= 1.0 {
            return 1.0;
        }
        let c1 = 1.2;
        let c3 = c1 + 1.0;
        let t_adj = t - 1.0;
        1.0 + c3 * t_adj * t_adj * t_adj + c1 * t_adj * t_adj
    }

    pub fn ease_in_expo(t: f32) -> f32 {
        if t == 0.0 {
            0.0
        } else {
            2_f32.powf(10.0 * t - 10.0)
        }
    }

    pub fn ease_in_circ(t: f32) -> f32 {
        1.0 - (1.0 - t * t).sqrt()
    }

    pub fn ease_out_circ(t: f32) -> f32 {
        let t = t - 1.0;
        (1.0 - t * t).sqrt()
    }

    pub fn ease_in_out_circ(t: f32) -> f32 {
        if t < 0.5 {
            (1.0 - (1.0 - (2.0 * t).powi(2)).sqrt()) / 2.0
        } else {
            ((1.0 - (-2.0 * t + 2.0).powi(2)).sqrt() + 1.0) / 2.0
        }
    }

    pub fn ease_in_back(t: f32) -> f32 {
        let c1 = 1.70158;
        let c3 = c1 + 1.0;
        (c3 * t * t * t - c1 * t * t).max(0.0)
    }

    pub fn ease_in_out_back(t: f32) -> f32 {
        let c1 = 1.70158;
        let c2 = c1 * 1.525;
        if t < 0.5 {
            ((2.0 * t).powi(2) * ((c2 + 1.0) * 2.0 * t - c2)) / 2.0
        } else {
            let result =
                ((2.0 * t - 2.0).powi(2) * ((c2 + 1.0) * (t * 2.0 - 2.0) + c2) + 2.0) / 2.0;
            result.clamp(0.0, 1.0)
        }
    }

    pub fn ease_in_elastic(t: f32) -> f32 {
        if t == 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let c4 = (2.0 * std::f32::consts::PI) / 3.0;
        let result = -(2_f32.powf(10.0 * t - 10.0) * ((t * 10.0 - 10.75) * c4).sin());
        result.clamp(0.0, 1.0)
    }

    pub fn ease_out_elastic(t: f32) -> f32 {
        if t == 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let c4 = (2.0 * std::f32::consts::PI) / 3.0;
        let result = 2_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0;
        result.clamp(0.0, 1.0)
    }

    pub fn ease_in_quint(t: f32) -> f32 {
        t * t * t * t * t
    }

    pub fn ease_out_quint(t: f32) -> f32 {
        let t = t - 1.0;
        1.0 + t * t * t * t * t
    }

    pub fn ease_in_out_quint(t: f32) -> f32 {
        if t < 0.5 {
            16.0 * t * t * t * t * t
        } else {
            let t = 2.0 * t - 2.0;
            1.0 + t * t * t * t * t / 2.0
        }
    }

    pub fn steps(n: u32) -> impl Fn(f32) -> f32 {
        move |t: f32| {
            let n = n.max(1) as f32;
            (t * n).floor() / n
        }
    }

    pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Fn(f32) -> f32 {
        move |t: f32| {
            if t <= 0.0 {
                return 0.0;
            }
            if t >= 1.0 {
                return 1.0;
            }
            let mut low = 0.0_f32;
            let mut high = 1.0_f32;
            let mut mid;
            for _ in 0..20 {
                mid = (low + high) / 2.0;
                let x = cubic_bezier_sample(mid, x1, x2);
                if (x - t).abs() < 0.0001 {
                    return cubic_bezier_sample(mid, y1, y2);
                }
                if x < t {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            cubic_bezier_sample((low + high) / 2.0, y1, y2)
        }
    }

    fn cubic_bezier_sample(t: f32, p1: f32, p2: f32) -> f32 {
        let t2 = t * t;
        let t3 = t2 * t;
        3.0 * (1.0 - t) * (1.0 - t) * t * p1 + 3.0 * (1.0 - t) * t2 * p2 + t3
    }

    pub fn smooth() -> impl Fn(f32) -> f32 {
        ease_in_out_cubic
    }

    pub fn snappy() -> impl Fn(f32) -> f32 {
        ease_out_back
    }
}

/// Creates a smooth fade-in animation
///
/// Uses cubic easing for the most natural fade effect
pub fn fade_in(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_cubic)
}

/// Creates a smooth fade-out animation
pub fn fade_out(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_in_cubic)
}

/// Creates a smooth slide animation
///
/// Best for sliding panels, drawers, and menus
pub fn slide_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_cubic)
}

/// Creates a spring-based slide animation
///
/// Natural feeling slide with subtle bounce
pub fn spring_slide(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::smooth_spring)
}

/// Creates a scale animation with back easing
///
/// Scales with a slight overshoot for emphasis
pub fn scale_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_back)
}

/// Creates a smooth scale animation without overshoot
pub fn scale_smooth(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_cubic)
}

/// Creates a rotation animation
pub fn rotate_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::linear)
}

/// Creates a smooth, professional pulse animation
///
/// Uses sine wave for natural breathing effect
pub fn pulse_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::linear)
}

/// Creates a shake animation (horizontal movement)
///
/// Uses elastic easing for realistic shake
pub fn shake_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_quad)
}

/// Creates a bounce animation with spring physics
pub fn bounce_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::spring)
}

/// Creates a smooth bounce without overshoot
pub fn bounce_smooth(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::ease_out_quart)
}

/// Creates an elastic spring animation
pub fn spring_animation(duration: Duration) -> Animation {
    Animation::new(duration).with_easing(easings::smooth_spring)
}

/// Creates a one-shot [`Animation`] that holds `easing(0.0)` for `delay` before
/// running `duration` with `easing`.
pub fn delayed_animation(
    delay: Duration,
    duration: Duration,
    easing: impl Fn(f32) -> f32 + 'static,
) -> Animation {
    if delay.is_zero() {
        return Animation::new(duration).with_easing(easing);
    }
    if duration.is_zero() {
        return Animation::new(delay)
            .with_easing(move |t| if t < 1.0 { easing(0.0) } else { easing(1.0) });
    }
    let total = delay.saturating_add(duration);
    let split = (delay.as_secs_f64() / total.as_secs_f64()) as f32;
    let active_span = (1.0 - split).max(f32::EPSILON);
    Animation::new(total).with_easing(move |t| {
        if t <= split {
            easing(0.0)
        } else {
            easing(((t - split) / active_span).clamp(0.0, 1.0))
        }
    })
}

/// Pre-configured animation presets with optimal settings
pub mod presets {
    use crate::capabilities::motion::animations::durations;
    use crate::capabilities::motion::animations::{
        bounce_animation, bounce_smooth, fade_in, fade_out, pulse_animation, rotate_animation,
        scale_animation, scale_smooth, shake_animation, slide_animation, spring_animation,
        spring_slide,
    };
    use gpui::Animation;
    use std::time::Duration;

    // Fade animations
    /// Ultra-quick fade in (100ms) - for tooltips
    pub fn fade_in_ultra_quick() -> Animation {
        fade_in(durations::ULTRA_FAST)
    }

    /// Quick fade in (200ms) - for fast transitions
    pub fn fade_in_quick() -> Animation {
        fade_in(durations::FAST)
    }

    /// Normal fade in (300ms) - standard UI transition
    pub fn fade_in_normal() -> Animation {
        fade_in(durations::NORMAL)
    }

    /// Slow fade in (400ms) - for emphasis
    pub fn fade_in_slow() -> Animation {
        fade_in(durations::SLOW)
    }

    /// Quick fade out (200ms)
    pub fn fade_out_quick() -> Animation {
        fade_out(durations::FAST)
    }

    /// Normal fade out (300ms)
    pub fn fade_out_normal() -> Animation {
        fade_out(durations::NORMAL)
    }

    // Slide animations with improved easing
    /// Slide in from top with smooth easing
    pub fn slide_in_top() -> Animation {
        slide_animation(durations::NORMAL)
    }

    /// Slide in from bottom with smooth easing
    pub fn slide_in_bottom() -> Animation {
        slide_animation(durations::NORMAL)
    }

    /// Slide in from left with smooth easing
    pub fn slide_in_left() -> Animation {
        slide_animation(durations::NORMAL)
    }

    /// Slide in from right with smooth easing
    pub fn slide_in_right() -> Animation {
        slide_animation(durations::NORMAL)
    }

    /// Spring slide from left - natural feeling
    pub fn spring_slide_left() -> Animation {
        spring_slide(durations::SLOW)
    }

    /// Spring slide from right - natural feeling
    pub fn spring_slide_right() -> Animation {
        spring_slide(durations::SLOW)
    }

    // Scale animations
    /// Scale up with back easing (slight overshoot)
    pub fn scale_up() -> Animation {
        scale_animation(durations::FAST)
    }

    /// Scale down with back easing
    pub fn scale_down() -> Animation {
        scale_animation(durations::FAST)
    }

    /// Smooth scale up (no overshoot)
    pub fn scale_up_smooth() -> Animation {
        scale_smooth(durations::FAST)
    }

    /// Smooth scale down (no overshoot)
    pub fn scale_down_smooth() -> Animation {
        scale_smooth(durations::FAST)
    }

    // Rotation animations
    /// Continuous spin (2 seconds per rotation)
    pub fn spin() -> Animation {
        rotate_animation(Duration::from_secs(2)).repeat()
    }

    /// Fast spin (1 second per rotation)
    pub fn spin_fast() -> Animation {
        rotate_animation(Duration::from_secs(1)).repeat()
    }

    /// Slow spin (3 seconds per rotation) - for loading indicators
    pub fn spin_slow() -> Animation {
        rotate_animation(Duration::from_secs(3)).repeat()
    }

    // Pulse animations - improved smoothness
    /// Smooth pulse effect (1 second cycle)
    pub fn pulse() -> Animation {
        pulse_animation(Duration::from_secs(1)).repeat()
    }

    /// Fast pulse (600ms cycle) - for urgent notifications
    pub fn pulse_fast() -> Animation {
        pulse_animation(durations::EXTRA_SLOW).repeat()
    }

    /// Slow pulse (1.5 second cycle) - for subtle breathing effect
    pub fn pulse_slow() -> Animation {
        pulse_animation(Duration::from_millis(1500)).repeat()
    }

    // Interactive animations
    /// Shake effect (error indication)
    pub fn shake() -> Animation {
        shake_animation(durations::FAST)
    }

    /// Strong shake (critical error)
    pub fn shake_strong() -> Animation {
        shake_animation(durations::NORMAL)
    }

    // Bounce animations
    /// Bounce in effect with spring physics
    pub fn bounce_in() -> Animation {
        bounce_animation(durations::SLOW)
    }

    /// Smooth bounce (no overshoot)
    pub fn bounce_smooth_preset() -> Animation {
        bounce_smooth(durations::NORMAL)
    }

    // Spring animations
    /// Spring effect (natural feeling)
    pub fn spring() -> Animation {
        spring_animation(durations::SLOW)
    }

    /// Quick spring
    pub fn spring_quick() -> Animation {
        spring_animation(durations::NORMAL)
    }
}

/// Animation state management helper
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum AnimationState {
    /// Animation hasn't started
    #[default]
    Idle,
    /// Animation is running
    Running,
    /// Animation completed
    Complete,
}

impl AnimationState {
    /// Check if animation is idle
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    /// Check if animation is running
    pub fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }

    /// Check if animation is complete
    pub fn is_complete(&self) -> bool {
        matches!(self, Self::Complete)
    }
}

/// Calculate smooth pulse scale (sine wave based)
///
/// Returns a scale factor that oscillates smoothly
pub fn pulse_scale(delta: f32, min_scale: f32, max_scale: f32) -> f32 {
    let oscillation = (delta * std::f32::consts::PI * 2.0).sin();
    let normalized = (oscillation + 1.0) / 2.0; // Convert -1..1 to 0..1
    min_scale + (max_scale - min_scale) * normalized
}

/// Calculate smooth pulse opacity
///
/// Returns an opacity value that oscillates smoothly
pub fn pulse_opacity(delta: f32, min_opacity: f32, max_opacity: f32) -> f32 {
    let oscillation = (delta * std::f32::consts::PI * 2.0).sin();
    let normalized = (oscillation + 1.0) / 2.0;
    min_opacity + (max_opacity - min_opacity) * normalized
}

/// Calculate shake offset with natural decay
pub fn shake_offset(delta: f32, max_offset: f32) -> f32 {
    let frequency = 4.0;
    let decay = 1.0 - delta;
    (delta * std::f32::consts::PI * frequency).sin() * max_offset * decay
}

pub fn lerp_f32(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t.clamp(0.0, 1.0)
}

pub fn lerp_pixels(from: Pixels, to: Pixels, t: f32) -> Pixels {
    let t = t.clamp(0.0, 1.0);
    px(f32::from(from) + (f32::from(to) - f32::from(from)) * t)
}

pub fn lerp_color(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let t = t.clamp(0.0, 1.0);
    // Hue travels the shortest path around the color wheel (h is 0..1).
    let mut dh = to.h - from.h;
    if dh > 0.5 {
        dh -= 1.0;
    } else if dh < -0.5 {
        dh += 1.0;
    }
    Hsla {
        h: (from.h + dh * t).rem_euclid(1.0),
        s: from.s + (to.s - from.s) * t,
        l: from.l + (to.l - from.l) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

pub fn lerp_shadow(from: &BoxShadow, to: &BoxShadow, t: f32) -> BoxShadow {
    let t = t.clamp(0.0, 1.0);
    BoxShadow {
        color: lerp_color(from.color, to.color, t),
        offset: point(
            lerp_pixels(from.offset.x, to.offset.x, t),
            lerp_pixels(from.offset.y, to.offset.y, t),
        ),
        blur_radius: lerp_pixels(from.blur_radius, to.blur_radius, t),
        spread_radius: lerp_pixels(from.spread_radius, to.spread_radius, t),
        // `inset` is not interpolatable; keep it if either end uses it.
        inset: from.inset || to.inset,
    }
}

pub fn lerp_shadows(from: &[BoxShadow], to: &[BoxShadow], t: f32) -> SmallVec<[BoxShadow; 2]> {
    let max_len = from.len().max(to.len());
    let mut result = SmallVec::new();
    let empty = BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.0),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(0.0),
        inset: false,
    };
    for i in 0..max_len {
        let f = from.get(i).unwrap_or(&empty);
        let t_shadow = to.get(i).unwrap_or(&empty);
        result.push(lerp_shadow(f, t_shadow, t));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{easings, lerp_color, lerp_shadow};
    use gpui::{point, px, BoxShadow, Hsla};

    #[test]
    fn spring_starts_at_zero_and_settles_at_one() {
        assert_eq!(easings::spring(0.0), 0.0);
        assert_eq!(easings::spring(1.0), 1.0);
        assert!(easings::spring(0.5).is_finite());
    }

    #[test]
    fn overshoot_easings_are_not_clamped() {
        assert!(easings::ease_out_back(0.63) > 1.0);
        assert!(easings::spring(1.0 / 3.0) > 1.0);
    }

    #[test]
    fn lerp_color_takes_shortest_hue_path() {
        let from = Hsla {
            h: 0.9,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let to = Hsla {
            h: 0.1,
            s: 1.0,
            l: 0.5,
            a: 1.0,
        };
        let mid = lerp_color(from, to, 0.5);
        // Shortest path crosses 1.0/0.0, not 0.5.
        assert!(mid.h > 0.9 || mid.h < 0.1, "mid hue was {}", mid.h);
        let end = lerp_color(from, to, 1.0);
        assert!((end.h - to.h).abs() < 1e-5);
    }

    #[test]
    fn lerp_shadow_preserves_inset() {
        let base = || BoxShadow {
            color: Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.0,
                a: 0.5,
            },
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(4.0),
            spread_radius: px(0.0),
            inset: false,
        };
        let mut inset_shadow = base();
        inset_shadow.inset = true;

        assert!(lerp_shadow(&base(), &inset_shadow, 0.5).inset);
        assert!(lerp_shadow(&inset_shadow, &base(), 0.5).inset);
        assert!(!lerp_shadow(&base(), &base(), 0.5).inset);
    }
}
