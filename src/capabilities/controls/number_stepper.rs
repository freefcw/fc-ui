//! Stateless numeric stepper: `[-] label [+]`.
//!
//! The label is caller-formatted (`"5%"`, `"Off"`, a muted inherited value).
//! This is not the wizard [`Stepper`](super::stepper::Stepper), and it does
//! not own an `f64` the way [`NumberInput`](super::number_input::NumberInput)
//! does.

use crate::capabilities::foundation::theme::{use_theme, ThemeTokens};
use gpui::prelude::*;
use gpui::{
    div, px, App, ClickEvent, Div, FocusHandle, FontWeight, Pixels, RenderOnce, Role, SharedString,
    Stateful, StyleRefinement, Window,
};
use std::rc::Rc;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum NumberStepperSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl NumberStepperSize {
    fn metrics(self) -> (Pixels, Pixels, Pixels, Pixels) {
        match self {
            Self::Sm => (px(32.0), px(28.0), px(12.0), px(36.0)),
            Self::Md => (px(36.0), px(32.0), px(13.0), px(44.0)),
            Self::Lg => (px(40.0), px(36.0), px(14.0), px(52.0)),
        }
    }
}

type StepHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Compact `[-] label [+]` control. The host owns the value and the label.
#[derive(IntoElement)]
pub struct NumberStepper {
    id: SharedString,
    label: SharedString,
    /// Accessible name of the whole control. Falls back to `label`.
    aria_label: Option<SharedString>,
    muted: bool,
    can_decrement: bool,
    can_increment: bool,
    disabled: bool,
    size: NumberStepperSize,
    on_decrement: Option<StepHandler>,
    on_increment: Option<StepHandler>,
    style: StyleRefinement,
}

impl NumberStepper {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            aria_label: None,
            muted: false,
            can_decrement: true,
            can_increment: true,
            disabled: false,
            size: NumberStepperSize::Md,
            on_decrement: None,
            on_increment: None,
            style: StyleRefinement::default(),
        }
    }

    /// Name the whole control for assistive technology.
    ///
    /// The visible value stays `label`. Without this, a screen reader uses
    /// that value (`"5%"`, `"Off"`) as the control's name.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Draw the label with the muted foreground. Used for an inherited value.
    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn can_decrement(mut self, can_decrement: bool) -> Self {
        self.can_decrement = can_decrement;
        self
    }

    pub fn can_increment(mut self, can_increment: bool) -> Self {
        self.can_increment = can_increment;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn size(mut self, size: NumberStepperSize) -> Self {
        self.size = size;
        self
    }

    pub fn on_decrement(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_decrement = Some(Rc::new(handler));
        self
    }

    pub fn on_increment(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_increment = Some(Rc::new(handler));
        self
    }
}

impl Styled for NumberStepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NumberStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = use_theme(cx);
        let (height, button_width, text_size, value_min_width) = self.size.metrics();
        let user_style = self.style;
        let label_color = if self.muted || self.disabled {
            theme.tokens.muted_foreground
        } else {
            theme.tokens.foreground
        };
        let border = theme.tokens.border;
        let background = theme.tokens.background;
        let radius = theme.tokens.radius_md;
        let group_name = self
            .aria_label
            .clone()
            .unwrap_or_else(|| self.label.clone());

        div()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(group_name)
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(height)
            .bg(background)
            .border_1()
            .border_color(border)
            .rounded(radius)
            .overflow_hidden()
            .map(|mut this| {
                this.style().refine(&user_style);
                this
            })
            .child(step_button(
                StepButton {
                    id: format!("{}-decrement", self.id).into(),
                    selector: "number-stepper-decrement",
                    glyph: "−",
                    aria_label: "Decrement",
                    width: button_width,
                    text_size,
                    enabled: self.can_decrement && !self.disabled,
                    on_click: self.on_decrement,
                },
                &theme.tokens,
                window,
                cx,
            ))
            .child(
                div()
                    .id("value")
                    .role(Role::Label)
                    .aria_label(self.label.clone())
                    .h_full()
                    .min_w(value_min_width)
                    .px(px(8.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_l_1()
                    .border_r_1()
                    .border_color(border)
                    .text_size(text_size)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(label_color)
                    .child(self.label),
            )
            .child(step_button(
                StepButton {
                    id: format!("{}-increment", self.id).into(),
                    selector: "number-stepper-increment",
                    glyph: "+",
                    aria_label: "Increment",
                    width: button_width,
                    text_size,
                    enabled: self.can_increment && !self.disabled,
                    on_click: self.on_increment,
                },
                &theme.tokens,
                window,
                cx,
            ))
    }
}

struct StepButton {
    id: SharedString,
    selector: &'static str,
    glyph: &'static str,
    aria_label: &'static str,
    width: Pixels,
    text_size: Pixels,
    enabled: bool,
    on_click: Option<StepHandler>,
}

fn step_button(
    config: StepButton,
    tokens: &ThemeTokens,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let StepButton {
        id,
        selector,
        glyph,
        aria_label,
        width,
        text_size,
        enabled,
        on_click,
    } = config;
    let focus_handle = step_focus_handle(id.clone(), window, cx);
    let hover_bg = tokens.accent;
    let ring = tokens.ring;
    div()
        .id(id)
        .debug_selector(move || selector.to_string())
        .role(Role::Button)
        .aria_label(aria_label)
        .aria_disabled(!enabled)
        .when(enabled, |button| {
            button.track_focus(&focus_handle.tab_index(0).tab_stop(true))
        })
        .flex()
        .items_center()
        .justify_center()
        .w(width)
        .h_full()
        // Reserve an inner border so focus neither shifts layout nor gets
        // clipped by the group's overflow_hidden, unlike an outer ring.
        .border_2()
        .border_color(gpui::transparent_black())
        .text_size(text_size)
        .font_weight(FontWeight::MEDIUM)
        .text_color(if enabled {
            tokens.foreground
        } else {
            tokens.muted_foreground
        })
        .when(enabled, |button| {
            button
                .cursor_pointer()
                .hover(move |style| style.bg(hover_bg.opacity(0.5)))
                .focus(move |style| style.bg(hover_bg).border_color(ring))
        })
        .when(enabled, |button| {
            button.when_some(on_click, |button, handler| {
                button.on_click(move |event, window, cx| handler(event, window, cx))
            })
        })
        .child(glyph)
}

fn step_focus_handle(id: SharedString, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

#[cfg(test)]
mod tests {
    use super::{step_button, step_focus_handle, NumberStepper, StepButton};
    use crate::capabilities::foundation::theme::{install_theme, use_theme, Theme};
    use gpui::{prelude::*, FocusHandle, TestApp, Window};

    struct Host {
        can_decrement: bool,
        can_increment: bool,
    }

    impl Render for Host {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            NumberStepper::new("quota", "5%")
                .aria_label("Refresh interval")
                .can_decrement(self.can_decrement)
                .can_increment(self.can_increment)
                .on_decrement(|_, _, _| {})
                .on_increment(|_, _, _| {})
        }
    }

    fn open(
        app: &mut TestApp,
        can_decrement: bool,
        can_increment: bool,
    ) -> gpui::TestAppWindow<Host> {
        app.open_window(|_, _| Host {
            can_decrement,
            can_increment,
        })
    }

    fn tab_stops(window: &mut gpui::TestAppWindow<Host>) -> Vec<FocusHandle> {
        window.draw();
        let mut stops = Vec::new();
        window.update(|_, window, cx| loop {
            window.focus_next();
            let Some(focused) = window.focused(cx) else {
                break;
            };
            if stops.iter().any(|stop| stop == &focused) {
                break;
            }
            stops.push(focused);
            if stops.len() > 4 {
                break;
            }
        });
        stops
    }

    #[gpui::test]
    fn focused_buttons_resolve_to_an_inner_theme_ring_without_layout_shift() {
        struct StyleProbe;
        impl Render for StyleProbe {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                let theme = use_theme(cx);
                let config = |enabled| StepButton {
                    id: "style-probe".into(),
                    selector: "style-probe",
                    glyph: "+",
                    aria_label: "Increment",
                    width: gpui::px(32.0),
                    text_size: gpui::px(13.0),
                    enabled,
                    on_click: None,
                };
                let mut button = step_button(config(true), &theme.tokens, window, cx);
                let focus = step_focus_handle("style-probe".into(), window, cx);
                window.blur(cx);
                let unfocused = button.interactivity().compute_style(None, None, window, cx);
                window.focus(&focus);
                let focused = button.interactivity().compute_style(None, None, window, cx);
                let mut disabled = step_button(config(false), &theme.tokens, window, cx);
                let disabled = disabled
                    .interactivity()
                    .compute_style(None, None, window, cx);

                assert_eq!(unfocused.border_color, Some(gpui::transparent_black()));
                assert_eq!(focused.border_color, Some(theme.tokens.ring));
                assert_eq!(focused.background, Some(theme.tokens.accent.into()));
                assert_eq!(focused.border_widths, unfocused.border_widths);
                assert_eq!(focused.border_widths.top, gpui::px(2.0).into());
                assert_eq!(focused.border_widths.right, gpui::px(2.0).into());
                assert_eq!(focused.border_widths.bottom, gpui::px(2.0).into());
                assert_eq!(focused.border_widths.left, gpui::px(2.0).into());
                assert_eq!(focused.size, unfocused.size);
                assert!(focused.box_shadow.is_empty(), "no clipped outer focus ring");
                assert_eq!(disabled.border_color, unfocused.border_color);
                assert_eq!(disabled.background, unfocused.background);
                button
            }
        }

        let mut app = TestApp::new();
        for mut theme in [Theme::light(), Theme::dark()] {
            // A distinctive host color ensures the indicator uses the theme token.
            theme.tokens.ring = gpui::rgb(0xd12cab).into();
            app.update(|cx| install_theme(cx, theme));
            let mut window = app.open_window(|_, _| StyleProbe);
            window.draw();
        }
    }

    #[gpui::test]
    fn enabled_buttons_are_tab_stops_and_disabled_ones_are_skipped() {
        let mut app = TestApp::new();
        app.update(|cx| install_theme(cx, Theme::light()));

        let mut both = open(&mut app, true, true);
        let both_stops = tab_stops(&mut both);
        assert_eq!(both_stops.len(), 2, "both step buttons accept Tab");

        let mut increment_only = open(&mut app, false, true);
        let increment_stops = tab_stops(&mut increment_only);
        assert_eq!(
            increment_stops.len(),
            1,
            "a disabled decrement is not a tab stop"
        );

        let mut neither = open(&mut app, false, false);
        assert!(
            tab_stops(&mut neither).is_empty(),
            "a fully disabled stepper adds no tab stop"
        );
    }
}
