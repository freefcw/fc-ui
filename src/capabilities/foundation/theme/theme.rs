use gpui::*;

use crate::capabilities::foundation::theme::tokens::{ThemeTokens, TokenOverrides};

/// Theme variants
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ThemeVariant {
    /// Light theme
    Light,
    /// Dark theme
    Dark,
    /// Midnight Blue - Deep, calming dark blue tones
    MidnightBlue,
    /// Forest Grove - Natural greens with earthy accents
    ForestGrove,
    /// Sunset Amber - Warm oranges and deep purples
    SunsetAmber,
    /// Ocean Breeze - Cool blues and teals
    OceanBreeze,
    /// Dracula - Popular purple-based dark theme
    Dracula,
    /// Nord - Arctic, bluish color palette
    Nord,
    /// Monokai Pro - Vibrant syntax highlighting colors
    MonokaiPro,
    /// Tokyo Night - Modern dark theme with purple accents
    TokyoNight,
    /// Catppuccin Mocha - Pastel dark theme
    CatppuccinMocha,
    /// Rose Pine - Muted, natural tones
    RosePine,
    /// Coral Reef - Vibrant coral and turquoise
    CoralReef,
    /// Lavender Dreams - Soft purples and pastels
    LavenderDreams,
    /// Mint Fresh - Cool mint greens with clean whites
    MintFresh,
    /// Peachy Keen - Warm peach and orange tones
    PeachyKeen,
    /// Sky Blue - Bright blues inspired by clear skies
    SkyBlue,
    /// Cherry Blossom - Pink and magenta spring colors
    CherryBlossom,
}

impl ThemeVariant {
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::MidnightBlue => "Midnight Blue",
            Self::ForestGrove => "Forest Grove",
            Self::SunsetAmber => "Sunset Amber",
            Self::OceanBreeze => "Ocean Breeze",
            Self::Dracula => "Dracula",
            Self::Nord => "Nord",
            Self::MonokaiPro => "Monokai Pro",
            Self::TokyoNight => "Tokyo Night",
            Self::CatppuccinMocha => "Catppuccin Mocha",
            Self::RosePine => "Rose Pine",
            Self::CoralReef => "Coral Reef",
            Self::LavenderDreams => "Lavender Dreams",
            Self::MintFresh => "Mint Fresh",
            Self::PeachyKeen => "Peachy Keen",
            Self::SkyBlue => "Sky Blue",
            Self::CherryBlossom => "Cherry Blossom",
        }
    }
}

/// GPUI-accessible theme wrapper
#[derive(Clone, Debug)]
pub struct Theme {
    pub variant: ThemeVariant,
    pub tokens: ThemeTokens,
}

impl Theme {
    pub fn light() -> Self {
        Self {
            variant: ThemeVariant::Light,
            tokens: ThemeTokens::light(),
        }
    }
    pub fn dark() -> Self {
        Self {
            variant: ThemeVariant::Dark,
            tokens: ThemeTokens::dark(),
        }
    }
    pub fn midnight_blue() -> Self {
        Self {
            variant: ThemeVariant::MidnightBlue,
            tokens: ThemeTokens::midnight_blue(),
        }
    }
    pub fn forest_grove() -> Self {
        Self {
            variant: ThemeVariant::ForestGrove,
            tokens: ThemeTokens::forest_grove(),
        }
    }
    pub fn sunset_amber() -> Self {
        Self {
            variant: ThemeVariant::SunsetAmber,
            tokens: ThemeTokens::sunset_amber(),
        }
    }
    pub fn ocean_breeze() -> Self {
        Self {
            variant: ThemeVariant::OceanBreeze,
            tokens: ThemeTokens::ocean_breeze(),
        }
    }
    pub fn dracula() -> Self {
        Self {
            variant: ThemeVariant::Dracula,
            tokens: ThemeTokens::dracula(),
        }
    }
    pub fn nord() -> Self {
        Self {
            variant: ThemeVariant::Nord,
            tokens: ThemeTokens::nord(),
        }
    }
    pub fn monokai_pro() -> Self {
        Self {
            variant: ThemeVariant::MonokaiPro,
            tokens: ThemeTokens::monokai_pro(),
        }
    }
    pub fn tokyo_night() -> Self {
        Self {
            variant: ThemeVariant::TokyoNight,
            tokens: ThemeTokens::tokyo_night(),
        }
    }
    pub fn catppuccin_mocha() -> Self {
        Self {
            variant: ThemeVariant::CatppuccinMocha,
            tokens: ThemeTokens::catppuccin_mocha(),
        }
    }
    pub fn rose_pine() -> Self {
        Self {
            variant: ThemeVariant::RosePine,
            tokens: ThemeTokens::rose_pine(),
        }
    }
    pub fn coral_reef() -> Self {
        Self {
            variant: ThemeVariant::CoralReef,
            tokens: ThemeTokens::coral_reef(),
        }
    }
    pub fn lavender_dreams() -> Self {
        Self {
            variant: ThemeVariant::LavenderDreams,
            tokens: ThemeTokens::lavender_dreams(),
        }
    }
    pub fn mint_fresh() -> Self {
        Self {
            variant: ThemeVariant::MintFresh,
            tokens: ThemeTokens::mint_fresh(),
        }
    }
    pub fn peachy_keen() -> Self {
        Self {
            variant: ThemeVariant::PeachyKeen,
            tokens: ThemeTokens::peachy_keen(),
        }
    }
    pub fn sky_blue() -> Self {
        Self {
            variant: ThemeVariant::SkyBlue,
            tokens: ThemeTokens::sky_blue(),
        }
    }
    pub fn cherry_blossom() -> Self {
        Self {
            variant: ThemeVariant::CherryBlossom,
            tokens: ThemeTokens::cherry_blossom(),
        }
    }

    /// Preset plus a partial host palette. Layout tokens stay on this theme.
    pub fn with_overrides(&self, overrides: &TokenOverrides) -> Self {
        Self {
            variant: self.variant,
            tokens: self.tokens.with_overrides(overrides),
        }
    }

    pub fn all() -> Vec<Theme> {
        vec![
            Self::dark(),
            Self::light(),
            Self::midnight_blue(),
            Self::forest_grove(),
            Self::sunset_amber(),
            Self::ocean_breeze(),
            Self::dracula(),
            Self::nord(),
            Self::monokai_pro(),
            Self::tokyo_night(),
            Self::catppuccin_mocha(),
            Self::rose_pine(),
            Self::coral_reef(),
            Self::lavender_dreams(),
            Self::mint_fresh(),
            Self::peachy_keen(),
            Self::sky_blue(),
            Self::cherry_blossom(),
        ]
    }
}

struct ThemeState(Theme);

impl Global for ThemeState {}

struct TokenOverrideState(TokenOverrides);

impl Global for TokenOverrideState {}

/// Install a theme for this application. Call early during app startup.
///
/// Schedules a redraw of all windows so the new theme takes effect
/// immediately instead of waiting for the next frame. An already installed
/// [`TokenOverrides`](crate::theme::TokenOverrides)
/// stays in place, so hosts can switch light and dark presets without
/// re-applying their brand colors.
pub fn install_theme(cx: &mut App, theme: Theme) {
    cx.set_global(ThemeState(theme));
    cx.refresh_windows();
}

/// Merge host semantic colors onto the installed preset.
///
/// Components keep calling [`use_theme`]; they do not take a second theme
/// argument. Pass [`TokenOverrides::default`](crate::theme::TokenOverrides::default)
/// or [`clear_token_overrides`] to return to the preset palette.
pub fn install_token_overrides(cx: &mut App, overrides: TokenOverrides) {
    cx.set_global(TokenOverrideState(overrides));
    cx.refresh_windows();
}

/// Drop host color overrides so [`use_theme`] returns the installed preset.
pub fn clear_token_overrides(cx: &mut App) {
    if cx.try_global::<TokenOverrideState>().is_some() {
        cx.set_global(TokenOverrideState(TokenOverrides::default()));
        cx.refresh_windows();
    }
}

/// Access this application's current [`Theme`], falling back to `Theme::dark()`
/// when none has been installed.
///
/// Host overrides installed with [`install_token_overrides`] replace the
/// matching semantic colors. Radius, spacing, and type stay on the preset.
pub fn use_theme(cx: &App) -> Theme {
    let theme = cx
        .try_global::<ThemeState>()
        .map(|state| state.0.clone())
        .unwrap_or_else(Theme::dark);
    match cx.try_global::<TokenOverrideState>() {
        Some(state) if !state.0.is_empty() => theme.with_overrides(&state.0),
        _ => theme,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        clear_token_overrides, install_theme, install_token_overrides, use_theme, Theme,
        ThemeVariant,
    };
    use crate::capabilities::foundation::theme::tokens::TokenOverrides;
    use gpui::{rgb, TestApp};

    #[test]
    fn with_overrides_replaces_only_selected_colors() {
        let base = Theme::light();
        let brand = rgb(0x112233).into();
        let overridden = base.with_overrides(&TokenOverrides::new().primary(brand).ring(brand));

        assert_eq!(overridden.variant, ThemeVariant::Light);
        assert_eq!(overridden.tokens.primary, brand);
        assert_eq!(overridden.tokens.ring, brand);
        assert_eq!(overridden.tokens.background, base.tokens.background);
        assert_eq!(overridden.tokens.radius_md, base.tokens.radius_md);
        assert!(TokenOverrides::new().is_empty());
    }

    #[gpui::test]
    fn themes_are_isolated_between_apps() {
        let mut first = TestApp::new();
        let mut second = TestApp::new();

        first.update(|cx| install_theme(cx, Theme::light()));
        second.update(|cx| install_theme(cx, Theme::dark()));

        assert_eq!(first.read(|cx| use_theme(cx).variant), ThemeVariant::Light);
        assert_eq!(second.read(|cx| use_theme(cx).variant), ThemeVariant::Dark);
    }

    #[gpui::test]
    fn token_overrides_survive_preset_changes_and_clear_to_current_preset() {
        let mut app = TestApp::new();
        let brand: gpui::Hsla = rgb(0x3366ff).into();

        app.update(|cx| {
            install_theme(cx, Theme::light());
            install_token_overrides(cx, TokenOverrides::new().primary(brand));
        });
        let light = app.read(use_theme);
        assert_eq!(light.variant, ThemeVariant::Light);
        assert_eq!(light.tokens.primary, brand);
        assert_eq!(light.tokens.background, Theme::light().tokens.background);

        app.update(|cx| install_theme(cx, Theme::dark()));
        let dark = app.read(use_theme);
        assert_eq!(dark.variant, ThemeVariant::Dark);
        assert_eq!(dark.tokens.primary, brand);
        assert_ne!(dark.tokens.background, light.tokens.background);
        assert_eq!(dark.tokens.background, Theme::dark().tokens.background);

        app.update(clear_token_overrides);
        assert_eq!(
            app.read(|cx| format!("{:?}", use_theme(cx))),
            format!("{:?}", Theme::dark())
        );
    }

    #[gpui::test]
    fn overrides_installed_before_a_theme_apply_to_fallback_and_next_preset() {
        let mut app = TestApp::new();
        let brand: gpui::Hsla = rgb(0x3366ff).into();

        app.update(|cx| install_token_overrides(cx, TokenOverrides::new().primary(brand)));
        let fallback = app.read(use_theme);
        assert_eq!(fallback.variant, ThemeVariant::Dark);
        assert_eq!(fallback.tokens.primary, brand);
        assert_eq!(fallback.tokens.background, Theme::dark().tokens.background);

        app.update(|cx| install_theme(cx, Theme::light()));
        let installed = app.read(use_theme);
        assert_eq!(installed.variant, ThemeVariant::Light);
        assert_eq!(installed.tokens.primary, brand);
        assert_eq!(
            installed.tokens.background,
            Theme::light().tokens.background
        );
    }

    #[gpui::test]
    fn installing_overrides_replaces_previous_set_and_default_restores_preset() {
        let mut app = TestApp::new();
        let brand: gpui::Hsla = rgb(0x3366ff).into();
        let border = rgb(0x998877).into();

        app.update(|cx| {
            install_theme(cx, Theme::light());
            install_token_overrides(cx, TokenOverrides::new().primary(brand).ring(brand));
            install_token_overrides(cx, TokenOverrides::new().border(border));
        });
        let replaced = app.read(use_theme);
        assert_eq!(replaced.tokens.border, border);
        assert_eq!(replaced.tokens.primary, Theme::light().tokens.primary);
        assert_eq!(replaced.tokens.ring, Theme::light().tokens.ring);

        app.update(|cx| install_token_overrides(cx, TokenOverrides::default()));
        assert_eq!(
            app.read(|cx| format!("{:?}", use_theme(cx))),
            format!("{:?}", Theme::light())
        );
    }

    #[gpui::test]
    fn replacing_and_clearing_overrides_does_not_affect_another_app() {
        let mut first = TestApp::new();
        let mut second = TestApp::new();
        let first_brand = rgb(0x3366ff).into();
        let second_brand = rgb(0xff6633).into();

        first.update(|cx| {
            install_theme(cx, Theme::light());
            install_token_overrides(cx, TokenOverrides::new().primary(first_brand));
        });
        second.update(|cx| {
            install_theme(cx, Theme::dark());
            install_token_overrides(cx, TokenOverrides::new().primary(second_brand));
        });
        assert_eq!(first.read(|cx| use_theme(cx).tokens.primary), first_brand);
        assert_eq!(second.read(|cx| use_theme(cx).tokens.primary), second_brand);

        first.update(|cx| {
            install_token_overrides(cx, TokenOverrides::new().ring(first_brand));
            install_theme(cx, Theme::dark());
            clear_token_overrides(cx);
        });
        assert_eq!(
            first.read(|cx| use_theme(cx).tokens.primary),
            Theme::dark().tokens.primary
        );
        assert_eq!(second.read(|cx| use_theme(cx).tokens.primary), second_brand);
        assert_eq!(second.read(|cx| use_theme(cx).variant), ThemeVariant::Dark);

        second.update(|cx| install_theme(cx, Theme::light()));
        assert_eq!(second.read(|cx| use_theme(cx).tokens.primary), second_brand);
        assert_eq!(first.read(|cx| use_theme(cx).variant), ThemeVariant::Dark);
    }
}
