//! Button component with multiple variants and sizes.

use crate::capabilities::foundation::icon_config::resolve_icon_path;
use crate::capabilities::foundation::theme::use_theme;
use crate::capabilities::primitives::icon_source::IconSource;
use crate::capabilities::primitives::ripple::Ripple;
use crate::capabilities::primitives::text::{Text, TextVariant};
use gpui::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

/// Keep explicit trait-level focus settings until the enabled state is known.
/// GPUI's Interactivity does not expose its tracked handle or tab policy.
#[derive(Default)]
pub(super) struct ButtonFocus {
    pub handle: Option<FocusHandle>,
    pub tab_index: Option<isize>,
    pub tab_stop: Option<bool>,
}

impl ButtonFocus {
    pub fn resolve(self, id: ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
        let mut handle = self.handle.unwrap_or_else(|| {
            window
                .use_keyed_state(id, cx, |_, cx| {
                    cx.focus_handle().tab_index(0).tab_stop(true)
                })
                .read(cx)
                .clone()
        });
        if let Some(index) = self.tab_index {
            handle = handle.tab_index(index);
        }
        if let Some(stop) = self.tab_stop {
            handle = handle.tab_stop(stop);
        }
        handle
    }
}

/// Render an icon from IconSource
fn render_icon(icon_src: IconSource, size: Pixels, color: Hsla) -> impl IntoElement {
    let svg_path = match icon_src {
        IconSource::FilePath(path) => path,
        IconSource::Named(name) => SharedString::from(resolve_icon_path(&name)),
    };

    svg().path(svg_path).size(size).text_color(color)
}

/// Render a loading spinner using a retained-scene GPU SVG rotation so loading
/// buttons animate smoothly without per-frame view re-renders.
fn render_loading_spinner(size: Pixels, color: Hsla) -> impl IntoElement {
    div().size(size).child(
        svg()
            .path(resolve_icon_path("loader"))
            .size(size)
            .text_color(color)
            .with_timed_transformation(TimedTransformation::rotation(
                std::time::Duration::from_secs(1),
                Transformation::default(),
            )),
    )
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    Md,
    Lg,
    Icon,
}
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    base: Stateful<Div>,
    label: SharedString,
    aria_label: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    selected: bool,
    loading: bool,
    icon: Option<IconSource>,
    icon_position: IconPosition,
    tooltip: Option<SharedString>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    ripple_enabled: bool,
    style: StyleRefinement,
    focus: ButtonFocus,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IconPosition {
    Start,
    End,
}

impl Button {
    /// Create a new button with a unique ID and label.
    ///
    /// # Example
    /// ```rust,ignore
    /// Button::new("my-button", "Click me")
    /// ```
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        let id = id.into();
        let label = label.into();

        Self {
            id: id.clone(),
            base: div().flex_shrink_0().id(id),
            label,
            aria_label: None,
            variant: ButtonVariant::Default,
            size: ButtonSize::Md,
            disabled: false,
            selected: false,
            loading: false,
            icon: None,
            icon_position: IconPosition::Start,
            tooltip: None,
            on_click: None,
            ripple_enabled: false,

            style: StyleRefinement::default(),
            focus: ButtonFocus::default(),
        }
    }

    /// Override the visible label with a clearer name for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Store a tooltip string. Never rendered: the button primitive is not
    /// allowed to depend on the overlays capability, so nothing displays it.
    #[deprecated(
        note = "use overlays::tooltip to wrap the button; primitives cannot depend on overlays"
    )]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn ripple(mut self, enabled: bool) -> Self {
        self.ripple_enabled = enabled;
        self
    }

    fn clickable(&self) -> bool {
        !self.disabled && !self.loading && self.on_click.is_some()
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl InteractiveElement for Button {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }

    fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus.handle = Some(handle.clone());
        self
    }

    fn tab_index(mut self, index: isize) -> Self {
        self.focus.tab_index = Some(index);
        self.focus.tab_stop = Some(true);
        self
    }

    fn tab_stop(mut self, stop: bool) -> Self {
        self.focus.tab_stop = Some(stop);
        self
    }
}

impl StatefulInteractiveElement for Button {}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = use_theme(cx);

        let (height, px_h, text_size) = match self.size {
            ButtonSize::Sm => (px(36.0), px(12.0), px(13.0)),
            ButtonSize::Md => (px(40.0), px(16.0), px(14.0)),
            ButtonSize::Lg => (px(44.0), px(20.0), px(15.0)),
            ButtonSize::Icon => (px(40.0), px(10.0), px(14.0)),
        };

        let (bg, fg, border, hover_bg, hover_fg, has_shadow) = match self.variant {
            ButtonVariant::Default => (
                theme.tokens.primary,
                theme.tokens.primary_foreground,
                theme.tokens.primary,
                theme.tokens.primary.opacity(0.9),
                theme.tokens.primary_foreground,
                true,
            ),
            ButtonVariant::Secondary => (
                theme.tokens.secondary,
                theme.tokens.secondary_foreground,
                theme.tokens.secondary,
                theme.tokens.secondary.opacity(0.8),
                theme.tokens.secondary_foreground,
                true,
            ),
            ButtonVariant::Destructive => (
                theme.tokens.destructive,
                theme.tokens.destructive_foreground,
                theme.tokens.destructive,
                theme.tokens.destructive.opacity(0.9),
                theme.tokens.destructive_foreground,
                true,
            ),
            ButtonVariant::Outline => (
                gpui::transparent_black(),
                theme.tokens.foreground,
                theme.tokens.border,
                theme.tokens.accent,
                theme.tokens.accent_foreground,
                false,
            ),
            ButtonVariant::Ghost => (
                gpui::transparent_black(),
                theme.tokens.foreground,
                gpui::transparent_black(),
                theme.tokens.accent,
                theme.tokens.accent_foreground,
                false,
            ),
            ButtonVariant::Link => (
                gpui::transparent_black(),
                theme.tokens.primary,
                gpui::transparent_black(),
                gpui::transparent_black(),
                theme.tokens.primary.opacity(0.8),
                false,
            ),
        };

        let clickable = self.clickable();
        let handler = self.on_click.clone();
        let ripple_enabled = self.ripple_enabled && clickable;
        let ripple_id = ElementId::Name(format!("{}-ripple", self.id).into());
        let ripple_color = fg;

        let focus_handle = self.focus.resolve(self.id.clone(), window, cx);

        let label_text = Text::new(self.label.clone())
            .variant(TextVariant::Custom)
            .size(text_size)
            .weight(FontWeight::MEDIUM)
            .font(theme.tokens.font_family.clone())
            .color(fg);
        let aria_label = self
            .aria_label
            .clone()
            .unwrap_or_else(|| self.label.clone());

        let icon_size = text_size * 1.2;
        let icon = self.icon.clone();
        let icon_pos = self.icon_position;
        let is_loading = self.loading;
        let is_selected = self.selected;
        let user_style = self.style;

        self.base
            .role(Role::Button)
            .aria_label(aria_label)
            .aria_disabled(self.disabled || is_loading)
            .when(!self.disabled && !is_loading, |this| {
                this.track_focus(&focus_handle)
            })
            .relative()
            .overflow_hidden()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .h(height)
            .px(px_h)
            .rounded(theme.tokens.radius_md)
            .text_color(fg)
            .bg(bg)
            .when(has_shadow, |this| {
                this.shadow(smallvec::smallvec![theme.tokens.shadow_xs])
            })
            .when(self.variant == ButtonVariant::Outline, |this| {
                this.border_1().border_color(border)
            })
            .when(is_selected && !self.disabled, |this| {
                this.bg(theme.tokens.accent)
                    .text_color(theme.tokens.accent_foreground)
                    .border_color(theme.tokens.accent)
            })
            .when(is_loading, |this| {
                this.opacity(0.7).cursor(CursorStyle::Arrow)
            })
            .when(self.disabled && !is_loading, |this| {
                this.opacity(0.5).cursor(CursorStyle::Arrow)
            })
            .when(!self.disabled && !is_loading, |this| {
                let shadow_sm = theme.tokens.shadow_sm;
                this.cursor(CursorStyle::PointingHand)
                    .hover(move |style| {
                        let hover_style = style.bg(hover_bg).text_color(hover_fg);
                        if has_shadow {
                            hover_style.shadow(smallvec::smallvec![shadow_sm])
                        } else {
                            hover_style
                        }
                    })
                    .active(|style| style.opacity(0.9))
            })
            .map(|this| {
                let mut div = this;
                div.style().refine(&user_style);
                div
            })
            .on_mouse_down(MouseButton::Left, move |_event, window, _| {
                window.prevent_default();
                if ripple_enabled {
                    window.refresh();
                }
            })
            .when_some(handler.filter(|_| clickable), |this, on_click| {
                this.on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    (on_click)(event, window, cx);
                })
            })
            .when(self.ripple_enabled && clickable, |this| {
                let size = height;
                this.child(
                    Ripple::new(ripple_id, point(size / 2.0, size / 2.0), ripple_color)
                        .max_size(size * 2.5),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(icon_pos == IconPosition::Start && !is_loading, |this| {
                        this.when_some(icon.clone(), |this, icon_src| {
                            this.child(render_icon(icon_src, icon_size, fg))
                        })
                    })
                    .when(is_loading && icon_pos == IconPosition::Start, |this| {
                        this.child(render_loading_spinner(icon_size, fg))
                    })
                    .child(
                        div()
                            .when(self.variant == ButtonVariant::Link, |this| this.underline())
                            .child(label_text),
                    )
                    .when(icon_pos == IconPosition::End && !is_loading, |this| {
                        this.when_some(icon.clone(), |this, icon_src| {
                            this.child(render_icon(icon_src, icon_size, fg))
                        })
                    })
                    .when(is_loading && icon_pos == IconPosition::End, |this| {
                        this.child(render_loading_spinner(icon_size, fg))
                    }),
            )
    }
}
