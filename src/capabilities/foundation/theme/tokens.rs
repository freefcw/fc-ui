use gpui::*;
use std::time::Duration;

use crate::capabilities::foundation::fonts::{UI_FONT_FAMILY, UI_MONO_FONT_FAMILY};

/// Shadcn-inspired semantic color and layout tokens
#[derive(Clone, Debug)]
pub struct ThemeTokens {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub popover: Hsla,
    pub popover_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,

    pub radius_sm: Pixels,
    pub radius_md: Pixels,
    pub radius_lg: Pixels,
    pub radius_xl: Pixels,

    pub shadow_xs: BoxShadow,
    pub shadow_sm: BoxShadow,
    pub shadow_md: BoxShadow,
    pub shadow_lg: BoxShadow,
    pub shadow_xl: BoxShadow,

    pub ring_offset: Pixels,

    pub transition_fast: Duration,
    pub transition_base: Duration,
    pub transition_slow: Duration,

    pub font_family: SharedString,
    pub font_mono: SharedString,

    pub spacing_1: Pixels,
    pub spacing_2: Pixels,
    pub spacing_3: Pixels,
    pub spacing_4: Pixels,
    pub spacing_5: Pixels,
    pub spacing_6: Pixels,
    pub spacing_8: Pixels,
    pub spacing_10: Pixels,
    pub spacing_12: Pixels,
    pub spacing_16: Pixels,

    pub duration_fastest: Duration,
    pub duration_faster: Duration,
    pub duration_fast: Duration,
    pub duration_normal: Duration,
    pub duration_slow: Duration,
    pub duration_slower: Duration,
    pub duration_slowest: Duration,

    pub z_dropdown: u32,
    pub z_sticky: u32,
    pub z_modal: u32,
    pub z_popover: u32,
    pub z_tooltip: u32,

    // Typography scale (font sizes)
    pub text_xs: Pixels,
    pub text_sm: Pixels,
    pub text_base: Pixels,
    pub text_lg: Pixels,
    pub text_xl: Pixels,
    pub text_2xl: Pixels,
    pub text_3xl: Pixels,
    pub text_4xl: Pixels,
    pub text_5xl: Pixels,

    // Line-height multipliers (unitless, applied via `relative(...)`)
    pub leading_none: f32,
    pub leading_tight: f32,
    pub leading_snug: f32,
    pub leading_normal: f32,
    pub leading_relaxed: f32,
    pub leading_loose: f32,
}

impl Default for ThemeTokens {
    /// The light theme's tokens. Custom themes can start from here and
    /// override individual fields via struct update syntax, e.g.
    /// `ThemeTokens { primary: my_brand_color.into(), ..Default::default() }`.
    fn default() -> Self {
        Self::light()
    }
}

/// The per-theme semantic palette: the color fields are the only values that
/// actually differ between the built-in presets. All shared layout
/// boilerplate (radius scale, shadow geometry, ring offset, transition
/// durations, fonts, spacing/typography scales) lives in
/// [`ThemeTokens::from_colors`].
#[derive(Clone, Debug)]
struct ThemeColors {
    background: Hsla,
    foreground: Hsla,
    card: Hsla,
    card_foreground: Hsla,
    popover: Hsla,
    popover_foreground: Hsla,
    muted: Hsla,
    muted_foreground: Hsla,
    accent: Hsla,
    accent_foreground: Hsla,
    primary: Hsla,
    primary_foreground: Hsla,
    secondary: Hsla,
    secondary_foreground: Hsla,
    destructive: Hsla,
    destructive_foreground: Hsla,
    border: Hsla,
    input: Hsla,
    ring: Hsla,
}

impl ThemeTokens {
    fn standard_spacing_duration_z() -> (
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Pixels,
        Duration,
        Duration,
        Duration,
        Duration,
        Duration,
        Duration,
        Duration,
        u32,
        u32,
        u32,
        u32,
        u32,
    ) {
        (
            px(4.0),
            px(8.0),
            px(12.0),
            px(16.0),
            px(20.0),
            px(24.0),
            px(32.0),
            px(40.0),
            px(48.0),
            px(64.0),
            Duration::from_millis(50),
            Duration::from_millis(100),
            Duration::from_millis(150),
            Duration::from_millis(200),
            Duration::from_millis(300),
            Duration::from_millis(400),
            Duration::from_millis(500),
            // z_dropdown: menus/popovers must render above sticky content
            1000,
            // z_sticky: sticky headers stay below dropdowns
            900,
            1300,
            1400,
            1500,
        )
    }

    fn apply_standard(mut self) -> Self {
        let (
            s1,
            s2,
            s3,
            s4,
            s5,
            s6,
            s8,
            s10,
            s12,
            s16,
            df,
            dfr,
            dfa,
            dn,
            ds,
            dsr,
            dst,
            zd,
            zs,
            zm,
            zp,
            zt,
        ) = Self::standard_spacing_duration_z();
        self.spacing_1 = s1;
        self.spacing_2 = s2;
        self.spacing_3 = s3;
        self.spacing_4 = s4;
        self.spacing_5 = s5;
        self.spacing_6 = s6;
        self.spacing_8 = s8;
        self.spacing_10 = s10;
        self.spacing_12 = s12;
        self.spacing_16 = s16;
        self.duration_fastest = df;
        self.duration_faster = dfr;
        self.duration_fast = dfa;
        self.duration_normal = dn;
        self.duration_slow = ds;
        self.duration_slower = dsr;
        self.duration_slowest = dst;
        self.z_dropdown = zd;
        self.z_sticky = zs;
        self.z_modal = zm;
        self.z_popover = zp;
        self.z_tooltip = zt;

        self.text_xs = px(12.0);
        self.text_sm = px(14.0);
        self.text_base = px(16.0);
        self.text_lg = px(18.0);
        self.text_xl = px(20.0);
        self.text_2xl = px(24.0);
        self.text_3xl = px(30.0);
        self.text_4xl = px(36.0);
        self.text_5xl = px(48.0);

        self.leading_none = 1.0;
        self.leading_tight = 1.25;
        self.leading_snug = 1.375;
        self.leading_normal = 1.5;
        self.leading_relaxed = 1.625;
        self.leading_loose = 2.0;
        self
    }

    /// Assemble a theme from its palette, carrying every piece of layout
    /// boilerplate shared by all built-in presets: the default radius scale
    /// (4/6/8/12), the shared shadow geometry with the standard alpha ramp
    /// (0.15/0.2/0.15/0.15/0.15), ring offset, transition durations, fonts,
    /// and the standard spacing/duration/z-index/typography scales via
    /// `apply_standard`.
    ///
    /// The standard-scale fields are zero-filled rather than filled via
    /// `..Default::default()` because `Default` routes through `light()`,
    /// which itself goes through this constructor (a struct-update tail
    /// would recurse infinitely). `apply_standard` overwrites every zeroed
    /// field afterwards, so the resulting values are identical.
    fn from_colors(colors: ThemeColors) -> Self {
        Self {
            background: colors.background,
            foreground: colors.foreground,
            card: colors.card,
            card_foreground: colors.card_foreground,
            popover: colors.popover,
            popover_foreground: colors.popover_foreground,
            muted: colors.muted,
            muted_foreground: colors.muted_foreground,
            accent: colors.accent,
            accent_foreground: colors.accent_foreground,
            primary: colors.primary,
            primary_foreground: colors.primary_foreground,
            secondary: colors.secondary,
            secondary_foreground: colors.secondary_foreground,
            destructive: colors.destructive,
            destructive_foreground: colors.destructive_foreground,
            border: colors.border,
            input: colors.input,
            ring: colors.ring,

            radius_sm: px(4.0),
            radius_md: px(6.0),
            radius_lg: px(8.0),
            radius_xl: px(12.0),

            shadow_xs: BoxShadow {
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(2.0),
                spread_radius: px(0.0),
                inset: false,
                color: hsla(0.0, 0.0, 0.0, 0.15),
            },
            shadow_sm: BoxShadow {
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(3.0),
                spread_radius: px(0.0),
                inset: false,
                color: hsla(0.0, 0.0, 0.0, 0.2),
            },
            shadow_md: BoxShadow {
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(6.0),
                spread_radius: px(-1.0),
                inset: false,
                color: hsla(0.0, 0.0, 0.0, 0.15),
            },
            shadow_lg: BoxShadow {
                offset: point(px(0.0), px(10.0)),
                blur_radius: px(15.0),
                spread_radius: px(-3.0),
                inset: false,
                color: hsla(0.0, 0.0, 0.0, 0.15),
            },
            shadow_xl: BoxShadow {
                offset: point(px(0.0), px(20.0)),
                blur_radius: px(25.0),
                spread_radius: px(-5.0),
                inset: false,
                color: hsla(0.0, 0.0, 0.0, 0.15),
            },

            ring_offset: px(2.0),
            transition_fast: Duration::from_millis(150),
            transition_base: Duration::from_millis(200),
            transition_slow: Duration::from_millis(300),
            font_family: UI_FONT_FAMILY.into(),
            font_mono: UI_MONO_FONT_FAMILY.into(),

            spacing_1: px(0.0),
            spacing_2: px(0.0),
            spacing_3: px(0.0),
            spacing_4: px(0.0),
            spacing_5: px(0.0),
            spacing_6: px(0.0),
            spacing_8: px(0.0),
            spacing_10: px(0.0),
            spacing_12: px(0.0),
            spacing_16: px(0.0),
            duration_fastest: Duration::ZERO,
            duration_faster: Duration::ZERO,
            duration_fast: Duration::ZERO,
            duration_normal: Duration::ZERO,
            duration_slow: Duration::ZERO,
            duration_slower: Duration::ZERO,
            duration_slowest: Duration::ZERO,
            z_dropdown: 0,
            z_sticky: 0,
            z_modal: 0,
            z_popover: 0,
            z_tooltip: 0,
            text_xs: px(0.0),
            text_sm: px(0.0),
            text_base: px(0.0),
            text_lg: px(0.0),
            text_xl: px(0.0),
            text_2xl: px(0.0),
            text_3xl: px(0.0),
            text_4xl: px(0.0),
            text_5xl: px(0.0),
            leading_none: 0.0,
            leading_tight: 0.0,
            leading_snug: 0.0,
            leading_normal: 0.0,
            leading_relaxed: 0.0,
            leading_loose: 0.0,
        }
        .apply_standard()
    }

    /// Override the default radius scale (the pastel themes round their
    /// corners more than the default 4/6/8/12 scale).
    fn with_radius_scale(mut self, sm: f32, md: f32, lg: f32, xl: f32) -> Self {
        self.radius_sm = px(sm);
        self.radius_md = px(md);
        self.radius_lg = px(lg);
        self.radius_xl = px(xl);
        self
    }

    /// Override the shared shadow alpha ramp (`light` and `dark` deviate
    /// from the standard 0.15/0.2/0.15/0.15/0.15 ramp).
    fn with_shadow_alphas(mut self, xs: f32, sm: f32, md: f32, lg: f32, xl: f32) -> Self {
        self.shadow_xs.color = hsla(0.0, 0.0, 0.0, xs);
        self.shadow_sm.color = hsla(0.0, 0.0, 0.0, sm);
        self.shadow_md.color = hsla(0.0, 0.0, 0.0, md);
        self.shadow_lg.color = hsla(0.0, 0.0, 0.0, lg);
        self.shadow_xl.color = hsla(0.0, 0.0, 0.0, xl);
        self
    }

    pub fn light() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xffffff).into(),
            foreground: rgb(0x0a0a0a).into(),
            card: rgb(0xffffff).into(),
            card_foreground: rgb(0x0a0a0a).into(),
            popover: rgb(0xffffff).into(),
            popover_foreground: rgb(0x0a0a0a).into(),
            muted: rgb(0xf5f5f5).into(),
            muted_foreground: rgb(0x737373).into(),
            accent: rgb(0xf5f5f5).into(),
            accent_foreground: rgb(0x0a0a0a).into(),
            primary: rgb(0x000000).into(),
            primary_foreground: rgb(0xffffff).into(),
            secondary: rgb(0xf5f5f5).into(),
            secondary_foreground: rgb(0x0a0a0a).into(),
            destructive: rgb(0xef4444).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0xe5e5e5).into(),
            input: rgb(0xe5e5e5).into(),
            ring: rgb(0xd4d4d8).into(),
        })
        // Light keeps much softer shadows than the shared ramp.
        .with_shadow_alphas(0.05, 0.1, 0.1, 0.1, 0.1)
    }

    pub fn dark() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x000000).into(),
            foreground: rgb(0xf5f5f5).into(),
            card: rgb(0x0a0a0a).into(),
            card_foreground: rgb(0xf5f5f5).into(),
            popover: rgb(0x0a0a0a).into(),
            popover_foreground: rgb(0xf5f5f5).into(),
            muted: rgb(0x1a1a1a).into(),
            muted_foreground: rgb(0x737373).into(),
            accent: rgb(0x262626).into(),
            accent_foreground: rgb(0xffffff).into(),
            primary: rgb(0xffffff).into(),
            primary_foreground: rgb(0x000000).into(),
            secondary: rgb(0x262626).into(),
            secondary_foreground: rgb(0xf5f5f5).into(),
            destructive: rgb(0xff4444).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0x333333).into(),
            input: rgb(0x333333).into(),
            ring: rgb(0xffffff).into(),
        })
        // Dark deepens shadow alphas progressively for stronger depth.
        .with_shadow_alphas(0.5, 0.6, 0.7, 0.8, 0.9)
    }

    pub fn midnight_blue() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x0a0f14).into(), // Darker for better contrast
            foreground: rgb(0xe6edf3).into(),
            card: rgb(0x0f1419).into(),
            card_foreground: rgb(0xe6edf3).into(),
            popover: rgb(0x0f1419).into(),
            popover_foreground: rgb(0xe6edf3).into(),
            muted: rgb(0x161b22).into(),
            muted_foreground: rgb(0x6e7681).into(),
            accent: rgb(0x1e3a8a).into(),
            accent_foreground: rgb(0x60a5fa).into(),
            primary: rgb(0x60a5fa).into(), // Brighter blue for better visibility
            primary_foreground: rgb(0x0a0f14).into(),
            secondary: rgb(0x1e293b).into(),
            secondary_foreground: rgb(0xe2e8f0).into(),
            destructive: rgb(0xef4444).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0x21262d).into(),
            input: rgb(0x21262d).into(),
            ring: rgb(0x60a5fa).into(),
        })
    }

    pub fn forest_grove() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x0a0e0b).into(), // Darker for contrast
            foreground: rgb(0xd4e5d4).into(),
            card: rgb(0x0f1410).into(),
            card_foreground: rgb(0xd4e5d4).into(),
            popover: rgb(0x0f1410).into(),
            popover_foreground: rgb(0xd4e5d4).into(),
            muted: rgb(0x141a15).into(),
            muted_foreground: rgb(0x6b7a6b).into(),
            accent: rgb(0x14532d).into(),
            accent_foreground: rgb(0x4ade80).into(),
            primary: rgb(0x4ade80).into(), // Brighter green for pop
            primary_foreground: rgb(0x0a0e0b).into(),
            secondary: rgb(0x1e3a26).into(),
            secondary_foreground: rgb(0xbbf7d0).into(),
            destructive: rgb(0xf87171).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0x1a2520).into(),
            input: rgb(0x1a2520).into(),
            ring: rgb(0x4ade80).into(),
        })
    }

    pub fn sunset_amber() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x140a05).into(), // Much darker for contrast
            foreground: rgb(0xfef3c7).into(),
            card: rgb(0x1c0f08).into(),
            card_foreground: rgb(0xfef3c7).into(),
            popover: rgb(0x1c0f08).into(),
            popover_foreground: rgb(0xfef3c7).into(),
            muted: rgb(0x2a1810).into(),
            muted_foreground: rgb(0x9d7c5a).into(),
            accent: rgb(0x7c2d12).into(),
            accent_foreground: rgb(0xfbbf24).into(),
            primary: rgb(0xfbbf24).into(), // Brighter amber for better pop
            primary_foreground: rgb(0x140a05).into(),
            secondary: rgb(0x4c1d95).into(),
            secondary_foreground: rgb(0xe9d5ff).into(),
            destructive: rgb(0xef4444).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0x3a2415).into(),
            input: rgb(0x3a2415).into(),
            ring: rgb(0xfbbf24).into(),
        })
    }

    pub fn ocean_breeze() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x051018).into(), // Darker ocean depth
            foreground: rgb(0xe3f2fd).into(),
            card: rgb(0x0a1929).into(),
            card_foreground: rgb(0xe3f2fd).into(),
            popover: rgb(0x0a1929).into(),
            popover_foreground: rgb(0xe3f2fd).into(),
            muted: rgb(0x0f2638).into(),
            muted_foreground: rgb(0x67a3b8).into(),
            accent: rgb(0x0e7490).into(),
            accent_foreground: rgb(0x22d3ee).into(),
            primary: rgb(0x22d3ee).into(), // Brighter cyan for visibility
            primary_foreground: rgb(0x051018).into(),
            secondary: rgb(0x0284c7).into(),
            secondary_foreground: rgb(0xe0f2fe).into(),
            destructive: rgb(0xf87171).into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: rgb(0x0f2638).into(),
            input: rgb(0x0f2638).into(),
            ring: rgb(0x22d3ee).into(),
        })
    }

    pub fn dracula() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x1e1f29).into(), // Darker Dracula
            foreground: rgb(0xf8f8f2).into(),
            card: rgb(0x282a36).into(),
            card_foreground: rgb(0xf8f8f2).into(),
            popover: rgb(0x282a36).into(),
            popover_foreground: rgb(0xf8f8f2).into(),
            muted: rgb(0x44475a).into(),
            muted_foreground: rgb(0x6272a4).into(),
            accent: rgb(0x44475a).into(),
            accent_foreground: rgb(0xf8f8f2).into(),
            primary: rgb(0xc9a9ff).into(), // Brighter purple for more pop
            primary_foreground: rgb(0x1e1f29).into(),
            secondary: rgb(0x44475a).into(),
            secondary_foreground: rgb(0xf8f8f2).into(),
            destructive: rgb(0xff6e6e).into(),
            destructive_foreground: rgb(0xf8f8f2).into(),
            border: rgb(0x3a3c4e).into(),
            input: rgb(0x3a3c4e).into(),
            ring: rgb(0xc9a9ff).into(),
        })
    }

    pub fn nord() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x242933).into(), // Darker Nord
            foreground: rgb(0xeceff4).into(),
            card: rgb(0x2e3440).into(),
            card_foreground: rgb(0xeceff4).into(),
            popover: rgb(0x2e3440).into(),
            popover_foreground: rgb(0xeceff4).into(),
            muted: rgb(0x3b4252).into(),
            muted_foreground: rgb(0x81a1c1).into(),
            accent: rgb(0x434c5e).into(),
            accent_foreground: rgb(0x8fbcbb).into(),
            primary: rgb(0x8fbcbb).into(), // Brighter frost cyan
            primary_foreground: rgb(0x242933).into(),
            secondary: rgb(0x5e81ac).into(),
            secondary_foreground: rgb(0xeceff4).into(),
            destructive: rgb(0xbf616a).into(),
            destructive_foreground: rgb(0xeceff4).into(),
            border: rgb(0x3b4252).into(),
            input: rgb(0x3b4252).into(),
            ring: rgb(0x8fbcbb).into(),
        })
    }

    pub fn monokai_pro() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x221f22).into(), // Darker Monokai
            foreground: rgb(0xfcfcfa).into(),
            card: rgb(0x2d2a2e).into(),
            card_foreground: rgb(0xfcfcfa).into(),
            popover: rgb(0x2d2a2e).into(),
            popover_foreground: rgb(0xfcfcfa).into(),
            muted: rgb(0x403e41).into(),
            muted_foreground: rgb(0x939293).into(),
            accent: rgb(0x5b595c).into(),
            accent_foreground: rgb(0xfcfcfa).into(),
            primary: rgb(0xffe66d).into(), // Brighter yellow for more pop
            primary_foreground: rgb(0x221f22).into(),
            secondary: rgb(0x5b595c).into(),
            secondary_foreground: rgb(0xfcfcfa).into(),
            destructive: rgb(0xff6e97).into(),
            destructive_foreground: rgb(0xfcfcfa).into(),
            border: rgb(0x403e41).into(),
            input: rgb(0x403e41).into(),
            ring: rgb(0xffe66d).into(),
        })
    }

    pub fn tokyo_night() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x16161e).into(), // Darker Tokyo Night
            foreground: rgb(0xc0caf5).into(),
            card: rgb(0x1a1b26).into(),
            card_foreground: rgb(0xc0caf5).into(),
            popover: rgb(0x1a1b26).into(),
            popover_foreground: rgb(0xc0caf5).into(),
            muted: rgb(0x1f2335).into(),
            muted_foreground: rgb(0x565f89).into(),
            accent: rgb(0x292e42).into(),
            accent_foreground: rgb(0x7aa2f7).into(),
            primary: rgb(0x7dcfff).into(), // Brighter blue for Tokyo Night
            primary_foreground: rgb(0x16161e).into(),
            secondary: rgb(0x292e42).into(),
            secondary_foreground: rgb(0xc0caf5).into(),
            destructive: rgb(0xf7768e).into(),
            destructive_foreground: rgb(0xc0caf5).into(),
            border: rgb(0x292e42).into(),
            input: rgb(0x292e42).into(),
            ring: rgb(0x7dcfff).into(),
        })
    }

    pub fn catppuccin_mocha() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x181825).into(), // Darker Catppuccin
            foreground: rgb(0xcdd6f4).into(),
            card: rgb(0x1e1e2e).into(),
            card_foreground: rgb(0xcdd6f4).into(),
            popover: rgb(0x1e1e2e).into(),
            popover_foreground: rgb(0xcdd6f4).into(),
            muted: rgb(0x313244).into(),
            muted_foreground: rgb(0x7f849c).into(),
            accent: rgb(0x45475a).into(),
            accent_foreground: rgb(0x89b4fa).into(),
            primary: rgb(0x89b4fa).into(), // Brighter lavender blue
            primary_foreground: rgb(0x181825).into(),
            secondary: rgb(0x585b70).into(),
            secondary_foreground: rgb(0xcdd6f4).into(),
            destructive: rgb(0xf38ba8).into(),
            destructive_foreground: rgb(0xcdd6f4).into(),
            border: rgb(0x313244).into(),
            input: rgb(0x313244).into(),
            ring: rgb(0x89b4fa).into(),
        })
    }

    pub fn rose_pine() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0x131019).into(), // Darker Rose Pine
            foreground: rgb(0xe0def4).into(),
            card: rgb(0x191724).into(),
            card_foreground: rgb(0xe0def4).into(),
            popover: rgb(0x191724).into(),
            popover_foreground: rgb(0xe0def4).into(),
            muted: rgb(0x1f1d2e).into(),
            muted_foreground: rgb(0x6e6a86).into(),
            accent: rgb(0x26233a).into(),
            accent_foreground: rgb(0xc4a7e7).into(),
            primary: rgb(0xc4a7e7).into(), // Beautiful iris purple
            primary_foreground: rgb(0x131019).into(),
            secondary: rgb(0x2a273f).into(),
            secondary_foreground: rgb(0xe0def4).into(),
            destructive: rgb(0xeb6f92).into(),
            destructive_foreground: rgb(0xe0def4).into(),
            border: rgb(0x26233a).into(),
            input: rgb(0x26233a).into(),
            ring: rgb(0xc4a7e7).into(),
        })
    }

    pub fn coral_reef() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xFFFBF8).into(), // Soft cream background
            foreground: rgb(0x2D3748).into(), // Dark slate text
            card: rgb(0xFFFFFF).into(),       // Pure white cards
            card_foreground: rgb(0x2D3748).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x2D3748).into(),
            muted: rgb(0xFFF5F0).into(),            // Light coral tint
            muted_foreground: rgb(0x718096).into(), // Medium gray
            accent: rgb(0xFFE4D6).into(),           // Peach accent
            accent_foreground: rgb(0x2D3748).into(),
            primary: rgb(0xFF6B6B).into(), // Vibrant coral
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0x4FD1C5).into(), // Turquoise
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xF56565).into(), // Bright red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0xFFD4C2).into(), // Soft coral border
            input: rgb(0xFFE4D6).into(),
            ring: rgb(0xFF6B6B).into(), // Coral ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }

    pub fn lavender_dreams() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xF8F7FF).into(), // Soft lavender white
            foreground: rgb(0x2D2A3D).into(), // Deep purple-gray
            card: rgb(0xFFFFFF).into(),       // Pure white
            card_foreground: rgb(0x2D2A3D).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x2D2A3D).into(),
            muted: rgb(0xF0EDFF).into(),            // Light lavender
            muted_foreground: rgb(0x6B6880).into(), // Purple-gray
            accent: rgb(0xE8E3FF).into(),           // Soft purple
            accent_foreground: rgb(0x2D2A3D).into(),
            primary: rgb(0x9F7AEA).into(), // Vibrant lavender
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0xB794F6).into(), // Light purple
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xE53E3E).into(), // Red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0xD6CEFF).into(), // Lavender border
            input: rgb(0xE8E3FF).into(),
            ring: rgb(0x9F7AEA).into(), // Lavender ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }

    pub fn mint_fresh() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xF7FDFB).into(), // Mint-tinted white
            foreground: rgb(0x1A4D3C).into(), // Forest green text
            card: rgb(0xFFFFFF).into(),       // Pure white
            card_foreground: rgb(0x1A4D3C).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x1A4D3C).into(),
            muted: rgb(0xE6F9F3).into(),            // Soft mint
            muted_foreground: rgb(0x4A7C69).into(), // Medium green
            accent: rgb(0xD4F4E8).into(),           // Light mint
            accent_foreground: rgb(0x1A4D3C).into(),
            primary: rgb(0x38B2AC).into(), // Teal/turquoise
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0x48BB78).into(), // Fresh green
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xF56565).into(), // Red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0xB8EBD9).into(), // Mint border
            input: rgb(0xD4F4E8).into(),
            ring: rgb(0x38B2AC).into(), // Teal ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }

    pub fn peachy_keen() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xFFFAF5).into(), // Warm cream
            foreground: rgb(0x3D2817).into(), // Dark brown
            card: rgb(0xFFFFFF).into(),       // Pure white
            card_foreground: rgb(0x3D2817).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x3D2817).into(),
            muted: rgb(0xFFF0E0).into(),            // Soft peach
            muted_foreground: rgb(0x8B6B47).into(), // Warm brown
            accent: rgb(0xFFE4CC).into(),           // Light peach
            accent_foreground: rgb(0x3D2817).into(),
            primary: rgb(0xFF9966).into(), // Vibrant peach
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0xFFB84D).into(), // Warm orange
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xE53E3E).into(), // Red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0xFFD9B3).into(), // Peach border
            input: rgb(0xFFE4CC).into(),
            ring: rgb(0xFF9966).into(), // Peach ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }

    pub fn sky_blue() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xF7FAFD).into(), // Sky-tinted white
            foreground: rgb(0x1E3A5F).into(), // Deep blue text
            card: rgb(0xFFFFFF).into(),       // Pure white
            card_foreground: rgb(0x1E3A5F).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x1E3A5F).into(),
            muted: rgb(0xE3F2FD).into(),            // Light blue
            muted_foreground: rgb(0x5B7C99).into(), // Steel blue
            accent: rgb(0xBBDEFB).into(),           // Sky blue accent
            accent_foreground: rgb(0x1E3A5F).into(),
            primary: rgb(0x2196F3).into(), // Bright blue
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0x42A5F5).into(), // Light bright blue
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xF44336).into(), // Red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0x90CAF9).into(), // Sky blue border
            input: rgb(0xBBDEFB).into(),
            ring: rgb(0x2196F3).into(), // Blue ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }

    pub fn cherry_blossom() -> Self {
        Self::from_colors(ThemeColors {
            background: rgb(0xFFF8FB).into(), // Soft pink-white
            foreground: rgb(0x4A1942).into(), // Deep magenta text
            card: rgb(0xFFFFFF).into(),       // Pure white
            card_foreground: rgb(0x4A1942).into(),
            popover: rgb(0xFFFFFF).into(),
            popover_foreground: rgb(0x4A1942).into(),
            muted: rgb(0xFFE8F5).into(),            // Light pink
            muted_foreground: rgb(0x9B4F96).into(), // Mauve
            accent: rgb(0xFFD6ED).into(),           // Soft pink accent
            accent_foreground: rgb(0x4A1942).into(),
            primary: rgb(0xE91E63).into(), // Vibrant pink/magenta
            primary_foreground: rgb(0xFFFFFF).into(),
            secondary: rgb(0xF06292).into(), // Cherry pink
            secondary_foreground: rgb(0xFFFFFF).into(),
            destructive: rgb(0xE53935).into(), // Red
            destructive_foreground: rgb(0xFFFFFF).into(),
            border: rgb(0xFFB3D9).into(), // Pink border
            input: rgb(0xFFD6ED).into(),
            ring: rgb(0xE91E63).into(), // Pink ring
        })
        // Pastel themes use a rounder radius scale than the default 4/6/8/12.
        .with_radius_scale(6.0, 8.0, 12.0, 12.0)
    }
}

impl ThemeTokens {
    pub fn gradient_primary(&self) -> gpui::Background {
        let c = self.primary;
        let darkened = hsla(c.h, c.s, (c.l - 0.08).max(0.0), c.a);
        gpui::linear_gradient(
            180.0,
            gpui::linear_color_stop(c, 0.0),
            gpui::linear_color_stop(darkened, 1.0),
        )
    }

    pub fn gradient_surface(&self) -> gpui::Background {
        let c = self.card;
        let lightened = hsla(c.h, c.s, (c.l + 0.02).min(1.0), c.a);
        gpui::linear_gradient(
            135.0,
            gpui::linear_color_stop(c, 0.0),
            gpui::linear_color_stop(lightened, 1.0),
        )
    }

    pub fn gradient_accent(&self) -> gpui::Background {
        let c = self.accent;
        let darkened = hsla(c.h, c.s, (c.l - 0.06).max(0.0), c.a);
        gpui::linear_gradient(
            180.0,
            gpui::linear_color_stop(c, 0.0),
            gpui::linear_color_stop(darkened, 1.0),
        )
    }

    pub fn gradient_destructive(&self) -> gpui::Background {
        let c = self.destructive;
        let darkened = hsla(c.h, c.s, (c.l - 0.08).max(0.0), c.a);
        gpui::linear_gradient(
            180.0,
            gpui::linear_color_stop(c, 0.0),
            gpui::linear_color_stop(darkened, 1.0),
        )
    }

    pub fn glow_shadow(&self, color: Hsla, intensity: f32) -> BoxShadow {
        BoxShadow {
            color: color.opacity(0.4 * intensity),
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(20.0 * intensity),
            spread_radius: px(2.0),
            inset: false,
        }
    }

    pub fn colored_shadow(&self, color: Hsla, size: f32) -> BoxShadow {
        BoxShadow {
            color: color.opacity(0.25),
            offset: point(px(0.0), px(2.0 * size)),
            blur_radius: px(8.0 * size),
            spread_radius: px(0.0),
            inset: false,
        }
    }

    pub fn focus_ring_animated(&self, progress: f32) -> BoxShadow {
        BoxShadow {
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(3.0 * progress),
            inset: false,
            color: self.ring.opacity(0.5 * progress),
        }
    }

    /// Create a focus ring shadow (3px spread with opacity)
    pub fn focus_ring(&self, opacity: f32) -> BoxShadow {
        BoxShadow {
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(3.0),
            inset: false,
            color: self.ring.opacity(opacity),
        }
    }

    /// Create a focus ring for light backgrounds
    pub fn focus_ring_light(&self) -> BoxShadow {
        self.focus_ring(0.5)
    }

    /// Create a focus ring for dark backgrounds
    pub fn focus_ring_dark(&self) -> BoxShadow {
        self.focus_ring(0.4)
    }

    /// Create a validation error ring
    pub fn error_ring(&self) -> BoxShadow {
        BoxShadow {
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(3.0),
            inset: false,
            color: self.destructive.opacity(0.2),
        }
    }

    /// Create a success ring (for validated inputs)
    pub fn success_ring(&self) -> BoxShadow {
        let success_color = hsla(0.33, 0.70, 0.50, 1.0);
        BoxShadow {
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(3.0),
            inset: false,
            color: success_color.opacity(0.2),
        }
    }

    pub fn inset_shadow_top(&self, intensity: f32) -> BoxShadow {
        BoxShadow {
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(4.0),
            spread_radius: px(-1.0),
            inset: true,
            color: hsla(0.0, 0.0, 0.0, 0.08 * intensity),
        }
    }

    pub fn inset_shadow_bottom(&self, intensity: f32) -> BoxShadow {
        BoxShadow {
            offset: point(px(0.0), px(-2.0)),
            blur_radius: px(4.0),
            spread_radius: px(-1.0),
            inset: true,
            color: hsla(0.0, 0.0, 0.0, 0.08 * intensity),
        }
    }

    pub fn inset_shadow_both(&self, intensity: f32) -> Vec<BoxShadow> {
        vec![
            self.inset_shadow_top(intensity),
            self.inset_shadow_bottom(intensity),
        ]
    }

    pub fn elevation_shadow(&self, level: u8) -> Vec<BoxShadow> {
        match level {
            0 => vec![],
            1 => vec![self.shadow_xs.clone()],
            2 => vec![self.shadow_sm.clone()],
            3 => vec![self.shadow_md.clone()],
            4 => vec![self.shadow_lg.clone()],
            _ => vec![self.shadow_xl.clone()],
        }
    }

    pub fn layered_gradient(&self, angle: f32, colors: &[Hsla]) -> Vec<gpui::Background> {
        if colors.len() < 2 {
            return vec![];
        }

        let mut layers = Vec::new();
        for window in colors.windows(2) {
            layers.push(gpui::linear_gradient(
                angle,
                gpui::linear_color_stop(window[0], 0.0),
                gpui::linear_color_stop(window[1], 1.0),
            ));
        }
        layers
    }

    /// Copy these tokens and replace only the colors present in `overrides`.
    /// Radius, spacing, type, and shadow geometry stay on the preset.
    pub fn with_overrides(&self, overrides: &TokenOverrides) -> Self {
        let mut tokens = self.clone();
        apply_color_overrides(&mut tokens, overrides);
        tokens
    }
}

/// Partial semantic-color replacement for a host palette.
///
/// Install it with [`crate::theme::install_token_overrides`] so every component
/// that calls [`crate::theme::use_theme`] sees the host colors on top of the
/// active preset. Switching presets with `install_theme` keeps the overrides.
#[derive(Clone, Debug, Default)]
pub struct TokenOverrides {
    pub background: Option<Hsla>,
    pub foreground: Option<Hsla>,
    pub card: Option<Hsla>,
    pub card_foreground: Option<Hsla>,
    pub popover: Option<Hsla>,
    pub popover_foreground: Option<Hsla>,
    pub muted: Option<Hsla>,
    pub muted_foreground: Option<Hsla>,
    pub accent: Option<Hsla>,
    pub accent_foreground: Option<Hsla>,
    pub primary: Option<Hsla>,
    pub primary_foreground: Option<Hsla>,
    pub secondary: Option<Hsla>,
    pub secondary_foreground: Option<Hsla>,
    pub destructive: Option<Hsla>,
    pub destructive_foreground: Option<Hsla>,
    pub border: Option<Hsla>,
    pub input: Option<Hsla>,
    pub ring: Option<Hsla>,
}

impl TokenOverrides {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.background.is_none()
            && self.foreground.is_none()
            && self.card.is_none()
            && self.card_foreground.is_none()
            && self.popover.is_none()
            && self.popover_foreground.is_none()
            && self.muted.is_none()
            && self.muted_foreground.is_none()
            && self.accent.is_none()
            && self.accent_foreground.is_none()
            && self.primary.is_none()
            && self.primary_foreground.is_none()
            && self.secondary.is_none()
            && self.secondary_foreground.is_none()
            && self.destructive.is_none()
            && self.destructive_foreground.is_none()
            && self.border.is_none()
            && self.input.is_none()
            && self.ring.is_none()
    }

    pub fn background(mut self, color: impl Into<Hsla>) -> Self {
        self.background = Some(color.into());
        self
    }

    pub fn foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    pub fn card(mut self, color: impl Into<Hsla>) -> Self {
        self.card = Some(color.into());
        self
    }

    pub fn card_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.card_foreground = Some(color.into());
        self
    }

    pub fn popover(mut self, color: impl Into<Hsla>) -> Self {
        self.popover = Some(color.into());
        self
    }

    pub fn popover_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.popover_foreground = Some(color.into());
        self
    }

    pub fn muted(mut self, color: impl Into<Hsla>) -> Self {
        self.muted = Some(color.into());
        self
    }

    pub fn muted_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.muted_foreground = Some(color.into());
        self
    }

    pub fn accent(mut self, color: impl Into<Hsla>) -> Self {
        self.accent = Some(color.into());
        self
    }

    pub fn accent_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.accent_foreground = Some(color.into());
        self
    }

    pub fn primary(mut self, color: impl Into<Hsla>) -> Self {
        self.primary = Some(color.into());
        self
    }

    pub fn primary_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.primary_foreground = Some(color.into());
        self
    }

    pub fn secondary(mut self, color: impl Into<Hsla>) -> Self {
        self.secondary = Some(color.into());
        self
    }

    pub fn secondary_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.secondary_foreground = Some(color.into());
        self
    }

    pub fn destructive(mut self, color: impl Into<Hsla>) -> Self {
        self.destructive = Some(color.into());
        self
    }

    pub fn destructive_foreground(mut self, color: impl Into<Hsla>) -> Self {
        self.destructive_foreground = Some(color.into());
        self
    }

    pub fn border(mut self, color: impl Into<Hsla>) -> Self {
        self.border = Some(color.into());
        self
    }

    pub fn input(mut self, color: impl Into<Hsla>) -> Self {
        self.input = Some(color.into());
        self
    }

    pub fn ring(mut self, color: impl Into<Hsla>) -> Self {
        self.ring = Some(color.into());
        self
    }
}

fn apply_color_overrides(tokens: &mut ThemeTokens, overrides: &TokenOverrides) {
    if let Some(color) = overrides.background {
        tokens.background = color;
    }
    if let Some(color) = overrides.foreground {
        tokens.foreground = color;
    }
    if let Some(color) = overrides.card {
        tokens.card = color;
    }
    if let Some(color) = overrides.card_foreground {
        tokens.card_foreground = color;
    }
    if let Some(color) = overrides.popover {
        tokens.popover = color;
    }
    if let Some(color) = overrides.popover_foreground {
        tokens.popover_foreground = color;
    }
    if let Some(color) = overrides.muted {
        tokens.muted = color;
    }
    if let Some(color) = overrides.muted_foreground {
        tokens.muted_foreground = color;
    }
    if let Some(color) = overrides.accent {
        tokens.accent = color;
    }
    if let Some(color) = overrides.accent_foreground {
        tokens.accent_foreground = color;
    }
    if let Some(color) = overrides.primary {
        tokens.primary = color;
    }
    if let Some(color) = overrides.primary_foreground {
        tokens.primary_foreground = color;
    }
    if let Some(color) = overrides.secondary {
        tokens.secondary = color;
    }
    if let Some(color) = overrides.secondary_foreground {
        tokens.secondary_foreground = color;
    }
    if let Some(color) = overrides.destructive {
        tokens.destructive = color;
    }
    if let Some(color) = overrides.destructive_foreground {
        tokens.destructive_foreground = color;
    }
    if let Some(color) = overrides.border {
        tokens.border = color;
    }
    if let Some(color) = overrides.input {
        tokens.input = color;
    }
    if let Some(color) = overrides.ring {
        tokens.ring = color;
    }
}

#[cfg(test)]
mod tests {
    // Precise imports instead of `super::*`: the parent module glob-imports
    // gpui, whose `test` attribute would clash with the built-in `#[test]`.
    use super::{ThemeTokens, TokenOverrides};
    use gpui::{hsla, point, px, rgb, BoxShadow};
    use std::hash::{DefaultHasher, Hash, Hasher};
    use std::time::Duration;

    fn all_presets() -> Vec<(&'static str, ThemeTokens)> {
        vec![
            ("light", ThemeTokens::light()),
            ("dark", ThemeTokens::dark()),
            ("midnight_blue", ThemeTokens::midnight_blue()),
            ("forest_grove", ThemeTokens::forest_grove()),
            ("sunset_amber", ThemeTokens::sunset_amber()),
            ("ocean_breeze", ThemeTokens::ocean_breeze()),
            ("dracula", ThemeTokens::dracula()),
            ("nord", ThemeTokens::nord()),
            ("monokai_pro", ThemeTokens::monokai_pro()),
            ("tokyo_night", ThemeTokens::tokyo_night()),
            ("catppuccin_mocha", ThemeTokens::catppuccin_mocha()),
            ("rose_pine", ThemeTokens::rose_pine()),
            ("coral_reef", ThemeTokens::coral_reef()),
            ("lavender_dreams", ThemeTokens::lavender_dreams()),
            ("mint_fresh", ThemeTokens::mint_fresh()),
            ("peachy_keen", ThemeTokens::peachy_keen()),
            ("sky_blue", ThemeTokens::sky_blue()),
            ("cherry_blossom", ThemeTokens::cherry_blossom()),
        ]
    }

    /// Snapshot pin for every built-in preset: the hash of each preset's full
    /// `Debug` dump, captured from the original hand-written implementations
    /// before the `ThemeColors`/`from_colors` deduplication. Any unintended
    /// value change (colors, radii, shadows, fonts, standard scales) flips
    /// these hashes.
    #[test]
    fn builtin_presets_match_pre_dedup_snapshot() {
        let expected: &[(&str, u64)] = &[
            ("light", 10332611607488849183),
            ("dark", 5292556231501101943),
            ("midnight_blue", 1299918561640074158),
            ("forest_grove", 4492600042825894696),
            ("sunset_amber", 6052826615392090877),
            ("ocean_breeze", 480155831503056798),
            ("dracula", 3659614463361202870),
            ("nord", 2668927535458295308),
            ("monokai_pro", 2640563079791418118),
            ("tokyo_night", 2524486969009423554),
            ("catppuccin_mocha", 10629814852853691613),
            ("rose_pine", 17883578870390264051),
            ("coral_reef", 11386974270970871980),
            ("lavender_dreams", 5558545154672473516),
            ("mint_fresh", 2007125707747193118),
            ("peachy_keen", 14576202147330036692),
            ("sky_blue", 2603255951079263824),
            ("cherry_blossom", 4200224002738398383),
        ];

        for ((name, tokens), (expected_name, expected_hash)) in
            all_presets().into_iter().zip(expected)
        {
            assert_eq!(name, *expected_name);
            let mut hasher = DefaultHasher::new();
            format!("{:?}", tokens).hash(&mut hasher);
            assert_eq!(hasher.finish(), *expected_hash, "preset {name} changed");
        }
    }

    /// Human-readable pin of the distinguishing non-color layout values:
    /// `light`/`dark` keep the compact 4/6/8 radius scale while the pastel
    /// themes use 6/8/12, and each of the three shadow-alpha ramps appears
    /// in at least one asserted preset.
    #[test]
    fn preset_layout_overrides_match_originals() {
        let light = ThemeTokens::light();
        assert_eq!(light.primary, rgb(0x000000).into());
        assert_eq!(light.radius_sm, px(4.0));
        assert_eq!(light.radius_md, px(6.0));
        assert_eq!(light.radius_lg, px(8.0));
        assert_eq!(light.radius_xl, px(12.0));
        assert_eq!(light.shadow_xs.color, hsla(0.0, 0.0, 0.0, 0.05));
        assert_eq!(light.shadow_sm.color, hsla(0.0, 0.0, 0.0, 0.1));
        assert_eq!(light.shadow_xl.color, hsla(0.0, 0.0, 0.0, 0.1));
        assert_eq!(light.shadow_xl.blur_radius, px(25.0));
        assert_eq!(light.ring_offset, px(2.0));
        assert_eq!(light.transition_slow, Duration::from_millis(300));

        let dark = ThemeTokens::dark();
        assert_eq!(dark.primary, rgb(0xffffff).into());
        assert_eq!(dark.radius_lg, px(8.0));
        assert_eq!(dark.shadow_xs.color, hsla(0.0, 0.0, 0.0, 0.5));
        assert_eq!(dark.shadow_sm.color, hsla(0.0, 0.0, 0.0, 0.6));
        assert_eq!(dark.shadow_md.color, hsla(0.0, 0.0, 0.0, 0.7));
        assert_eq!(dark.shadow_lg.color, hsla(0.0, 0.0, 0.0, 0.8));
        assert_eq!(dark.shadow_xl.color, hsla(0.0, 0.0, 0.0, 0.9));

        let coral = ThemeTokens::coral_reef();
        assert_eq!(coral.primary, rgb(0xFF6B6B).into());
        assert_eq!(coral.radius_sm, px(6.0));
        assert_eq!(coral.radius_md, px(8.0));
        assert_eq!(coral.radius_lg, px(12.0));
        assert_eq!(coral.radius_xl, px(12.0));
        assert_eq!(coral.shadow_xs.color, hsla(0.0, 0.0, 0.0, 0.15));
        assert_eq!(coral.shadow_sm.color, hsla(0.0, 0.0, 0.0, 0.2));
        assert_eq!(coral.shadow_md.color, hsla(0.0, 0.0, 0.0, 0.15));
    }

    #[test]
    fn standard_tokens_match_shared_scale() {
        let themes = [
            ThemeTokens::light(),
            ThemeTokens::dark(),
            ThemeTokens::midnight_blue(),
            ThemeTokens::forest_grove(),
            ThemeTokens::sunset_amber(),
            ThemeTokens::ocean_breeze(),
            ThemeTokens::dracula(),
            ThemeTokens::nord(),
            ThemeTokens::monokai_pro(),
            ThemeTokens::tokyo_night(),
            ThemeTokens::catppuccin_mocha(),
            ThemeTokens::rose_pine(),
            ThemeTokens::coral_reef(),
            ThemeTokens::lavender_dreams(),
            ThemeTokens::mint_fresh(),
            ThemeTokens::peachy_keen(),
            ThemeTokens::sky_blue(),
            ThemeTokens::cherry_blossom(),
        ];

        for tokens in themes {
            // Standard groups every built-in theme must inherit from
            // `apply_standard` (guards against a new token silently falling
            // back to `Default` values).
            assert_eq!(tokens.spacing_1, px(4.0));
            assert_eq!(tokens.spacing_4, px(16.0));
            assert_eq!(tokens.spacing_16, px(64.0));
            assert_eq!(tokens.duration_fastest, Duration::from_millis(50));
            assert_eq!(tokens.duration_normal, Duration::from_millis(200));
            assert_eq!(tokens.duration_slowest, Duration::from_millis(500));
            assert_eq!(tokens.z_dropdown, 1000);
            assert_eq!(tokens.z_sticky, 900);
            assert_eq!(tokens.z_modal, 1300);
            assert_eq!(tokens.z_popover, 1400);
            assert_eq!(tokens.z_tooltip, 1500);

            assert_eq!(tokens.text_xs, px(12.0));
            assert_eq!(tokens.text_sm, px(14.0));
            assert_eq!(tokens.text_base, px(16.0));
            assert_eq!(tokens.text_lg, px(18.0));
            assert_eq!(tokens.text_xl, px(20.0));
            assert_eq!(tokens.text_2xl, px(24.0));
            assert_eq!(tokens.text_3xl, px(30.0));
            assert_eq!(tokens.text_4xl, px(36.0));
            assert_eq!(tokens.text_5xl, px(48.0));

            assert_eq!(tokens.leading_none, 1.0);
            assert_eq!(tokens.leading_tight, 1.25);
            assert_eq!(tokens.leading_snug, 1.375);
            assert_eq!(tokens.leading_normal, 1.5);
            assert_eq!(tokens.leading_relaxed, 1.625);
            assert_eq!(tokens.leading_loose, 2.0);
        }
    }
    #[test]
    fn overrides_apply_each_semantic_color_to_its_matching_token() {
        let colors = [
            hsla(0.01, 0.8, 0.5, 1.0),
            hsla(0.02, 0.8, 0.5, 1.0),
            hsla(0.03, 0.8, 0.5, 1.0),
            hsla(0.04, 0.8, 0.5, 1.0),
            hsla(0.05, 0.8, 0.5, 1.0),
            hsla(0.06, 0.8, 0.5, 1.0),
            hsla(0.07, 0.8, 0.5, 1.0),
            hsla(0.08, 0.8, 0.5, 1.0),
            hsla(0.09, 0.8, 0.5, 1.0),
            hsla(0.10, 0.8, 0.5, 1.0),
            hsla(0.11, 0.8, 0.5, 1.0),
            hsla(0.12, 0.8, 0.5, 1.0),
            hsla(0.13, 0.8, 0.5, 1.0),
            hsla(0.14, 0.8, 0.5, 1.0),
            hsla(0.15, 0.8, 0.5, 1.0),
            hsla(0.16, 0.8, 0.5, 1.0),
            hsla(0.17, 0.8, 0.5, 1.0),
            hsla(0.18, 0.8, 0.5, 1.0),
            hsla(0.19, 0.8, 0.5, 1.0),
        ];
        let overrides = TokenOverrides::new()
            .background(colors[0])
            .foreground(colors[1])
            .card(colors[2])
            .card_foreground(colors[3])
            .popover(colors[4])
            .popover_foreground(colors[5])
            .muted(colors[6])
            .muted_foreground(colors[7])
            .accent(colors[8])
            .accent_foreground(colors[9])
            .primary(colors[10])
            .primary_foreground(colors[11])
            .secondary(colors[12])
            .secondary_foreground(colors[13])
            .destructive(colors[14])
            .destructive_foreground(colors[15])
            .border(colors[16])
            .input(colors[17])
            .ring(colors[18]);

        assert!(!overrides.is_empty());
        let applied = ThemeTokens::light().with_overrides(&overrides);
        assert_eq!(applied.background, colors[0]);
        assert_eq!(applied.foreground, colors[1]);
        assert_eq!(applied.card, colors[2]);
        assert_eq!(applied.card_foreground, colors[3]);
        assert_eq!(applied.popover, colors[4]);
        assert_eq!(applied.popover_foreground, colors[5]);
        assert_eq!(applied.muted, colors[6]);
        assert_eq!(applied.muted_foreground, colors[7]);
        assert_eq!(applied.accent, colors[8]);
        assert_eq!(applied.accent_foreground, colors[9]);
        assert_eq!(applied.primary, colors[10]);
        assert_eq!(applied.primary_foreground, colors[11]);
        assert_eq!(applied.secondary, colors[12]);
        assert_eq!(applied.secondary_foreground, colors[13]);
        assert_eq!(applied.destructive, colors[14]);
        assert_eq!(applied.destructive_foreground, colors[15]);
        assert_eq!(applied.border, colors[16]);
        assert_eq!(applied.input, colors[17]);
        assert_eq!(applied.ring, colors[18]);
    }

    #[test]
    fn individual_overrides_preserve_other_colors_and_custom_layout() {
        let shadow = BoxShadow {
            offset: point(px(71.0), px(72.0)),
            blur_radius: px(73.0),
            spread_radius: px(74.0),
            inset: true,
            color: hsla(0.7, 0.8, 0.9, 0.6),
        };
        let base = ThemeTokens {
            radius_sm: px(81.0),
            radius_md: px(82.0),
            radius_lg: px(83.0),
            radius_xl: px(84.0),
            shadow_xs: shadow.clone(),
            shadow_sm: shadow.clone(),
            shadow_md: shadow.clone(),
            shadow_lg: shadow.clone(),
            shadow_xl: shadow,
            ring_offset: px(85.0),
            transition_fast: Duration::from_millis(801),
            transition_base: Duration::from_millis(802),
            transition_slow: Duration::from_millis(803),
            font_family: "sentinel-ui".into(),
            font_mono: "sentinel-mono".into(),
            spacing_1: px(101.0),
            spacing_2: px(102.0),
            spacing_3: px(103.0),
            spacing_4: px(104.0),
            spacing_5: px(105.0),
            spacing_6: px(106.0),
            spacing_8: px(108.0),
            spacing_10: px(110.0),
            spacing_12: px(112.0),
            spacing_16: px(116.0),
            duration_fastest: Duration::from_millis(901),
            duration_faster: Duration::from_millis(902),
            duration_fast: Duration::from_millis(903),
            duration_normal: Duration::from_millis(904),
            duration_slow: Duration::from_millis(905),
            duration_slower: Duration::from_millis(906),
            duration_slowest: Duration::from_millis(907),
            z_dropdown: 2001,
            z_sticky: 2002,
            z_modal: 2003,
            z_popover: 2004,
            z_tooltip: 2005,
            text_xs: px(51.0),
            text_sm: px(52.0),
            text_base: px(53.0),
            text_lg: px(54.0),
            text_xl: px(55.0),
            text_2xl: px(56.0),
            text_3xl: px(57.0),
            text_4xl: px(58.0),
            text_5xl: px(59.0),
            leading_none: 2.1,
            leading_tight: 2.2,
            leading_snug: 2.3,
            leading_normal: 2.4,
            leading_relaxed: 2.5,
            leading_loose: 2.6,
            ..ThemeTokens::light()
        };

        assert!(TokenOverrides::new().is_empty());
        assert!(TokenOverrides::default().is_empty());
        assert_eq!(
            format!("{:?}", base.with_overrides(&TokenOverrides::default())),
            format!("{base:?}")
        );

        // Test one field at a time so no other populated field can hide an
        // omission in is_empty, a swapped builder, or an unintended mutation.
        macro_rules! assert_single_override {
            ($field:ident, $hue:literal) => {{
                let color = hsla($hue, 0.8, 0.5, 1.0);
                let overrides = TokenOverrides::new().$field(color);
                assert_eq!(overrides.$field, Some(color), stringify!($field));
                assert!(!overrides.is_empty(), stringify!($field));
                let mut expected = base.clone();
                expected.$field = color;
                // ThemeTokens has no PartialEq; compare its complete Debug
                // representation, as the existing preset snapshot test does.
                assert_eq!(
                    format!("{:?}", base.with_overrides(&overrides)),
                    format!("{expected:?}"),
                    stringify!($field)
                );
            }};
        }

        assert_single_override!(background, 0.01);
        assert_single_override!(foreground, 0.02);
        assert_single_override!(card, 0.03);
        assert_single_override!(card_foreground, 0.04);
        assert_single_override!(popover, 0.05);
        assert_single_override!(popover_foreground, 0.06);
        assert_single_override!(muted, 0.07);
        assert_single_override!(muted_foreground, 0.08);
        assert_single_override!(accent, 0.09);
        assert_single_override!(accent_foreground, 0.10);
        assert_single_override!(primary, 0.11);
        assert_single_override!(primary_foreground, 0.12);
        assert_single_override!(secondary, 0.13);
        assert_single_override!(secondary_foreground, 0.14);
        assert_single_override!(destructive, 0.15);
        assert_single_override!(destructive_foreground, 0.16);
        assert_single_override!(border, 0.17);
        assert_single_override!(input, 0.18);
        assert_single_override!(ring, 0.19);
    }
}
