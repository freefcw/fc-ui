use crate::capabilities::foundation::theme::use_theme;
use gpui::{prelude::FluentBuilder as _, *};
use std::time::Duration;

// Concentric 90° arc matched to `stroke_width = size * 0.15` (3.6 in a 24x24 box).
const SPINNER_ARC_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><path d="M12 1.8A10.2 10.2 0 0 1 22.2 12" fill="none" stroke="black" stroke-width="3.6" stroke-linecap="round"/></svg>"#;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpinnerSize {
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

impl SpinnerSize {
    fn to_pixels(self) -> Pixels {
        match self {
            SpinnerSize::Xs => px(16.0),
            SpinnerSize::Sm => px(20.0),
            SpinnerSize::Md => px(24.0),
            SpinnerSize::Lg => px(32.0),
            SpinnerSize::Xl => px(48.0),
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpinnerVariant {
    Default,
    Primary,
    Secondary,
    Muted,
}

#[derive(IntoElement)]
pub struct Spinner {
    size: SpinnerSize,
    variant: SpinnerVariant,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: SpinnerSize::Md,
            variant: SpinnerVariant::Default,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn size(mut self, size: SpinnerSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: SpinnerVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Spinner {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = use_theme(cx);
        let user_style = self.style;
        let size_px = self.size.to_pixels();
        let stroke_width = size_px * 0.15;

        let color = match self.variant {
            SpinnerVariant::Default => theme.tokens.foreground,
            SpinnerVariant::Primary => theme.tokens.primary,
            SpinnerVariant::Secondary => theme.tokens.secondary,
            SpinnerVariant::Muted => theme.tokens.muted_foreground,
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.0))
            .map(|mut this| {
                this.style().refine(&user_style);
                this
            })
            .child(
                div()
                    .size(size_px)
                    .relative()
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .border(stroke_width)
                            .border_color(theme.tokens.muted)
                            .rounded(px(9999.0)),
                    )
                    .child(
                        svg()
                            .absolute()
                            .inset_0()
                            .size_full()
                            .data(SPINNER_ARC_SVG)
                            .text_color(color)
                            .with_timed_transformation(TimedTransformation::rotation(
                                Duration::from_millis(700),
                                Transformation::default(),
                            )),
                    ),
            )
            .when_some(self.label, |d, label| {
                d.child(
                    div()
                        .text_size(px(12.0))
                        .text_color(theme.tokens.muted_foreground)
                        .font_family(theme.tokens.font_family.clone())
                        .child(label),
                )
            })
    }
}
