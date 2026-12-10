//! Toolbar component with icon buttons and grouping.

use crate::capabilities::foundation::theme::{use_theme, Theme};
use crate::capabilities::primitives::icon::Icon;
use crate::capabilities::primitives::icon_source::IconSource;
use gpui::{prelude::FluentBuilder as _, *};
use std::rc::Rc;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToolbarButtonVariant {
    Default,
    Toggle,
    Dropdown,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToolbarSize {
    Sm,
    Md,
    Lg,
}

impl ToolbarSize {
    fn button_size(&self) -> Pixels {
        match self {
            Self::Sm => px(32.0),
            Self::Md => px(36.0),
            Self::Lg => px(40.0),
        }
    }

    fn icon_size(&self) -> Pixels {
        match self {
            Self::Sm => px(14.0),
            Self::Md => px(16.0),
            Self::Lg => px(18.0),
        }
    }
}

#[derive(Clone)]
pub struct ToolbarButton {
    pub id: SharedString,
    pub icon: IconSource,
    /// Never rendered: tooltips require the overlays capability, which sits
    /// outside navigation's dependency boundary.
    #[deprecated(
        note = "never rendered; tooltips require overlays support outside navigation's dependency boundary; removal in 0.10"
    )]
    pub tooltip: Option<SharedString>,
    pub variant: ToolbarButtonVariant,
    pub pressed: bool,
    pub disabled: bool,
    pub on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    action_binding: Option<crate::capabilities::navigation::ActionBinding>,
}

impl ToolbarButton {
    pub fn new(id: impl Into<SharedString>, icon: impl Into<IconSource>) -> Self {
        #[allow(deprecated)]
        Self {
            id: id.into(),
            icon: icon.into(),
            tooltip: None,
            variant: ToolbarButtonVariant::Default,
            pressed: false,
            disabled: false,
            on_click: None,
            action_binding: None,
        }
    }

    #[deprecated(
        note = "never rendered; tooltips require overlays support outside navigation's dependency boundary; removal in 0.10"
    )]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        #[allow(deprecated)]
        {
            self.tooltip = Some(tooltip.into());
        }
        self
    }

    pub fn variant(mut self, variant: ToolbarButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click<F>(mut self, handler: F) -> Self
    where
        F: Fn(&mut Window, &mut App) + 'static,
    {
        self.on_click = Some(Rc::new(handler));
        self.action_binding = None;
        self
    }

    /// Bind this button to a GPUI [`Action`]. Availability is evaluated on each
    /// render (automatically disabling the button when no matching listener is
    /// in scope) and clicking dispatches the action to `focus_handle` or the
    /// active window focus.
    pub fn action(mut self, action: impl Action, focus_handle: Option<&FocusHandle>) -> Self {
        self.action_binding = Some(crate::capabilities::navigation::ActionBinding::new(
            action,
            focus_handle.cloned(),
        ));
        self.on_click = None;
        self
    }
}

#[derive(Clone)]
pub enum ToolbarItem {
    Button(ToolbarButton),
    Separator,
    Spacer,
}

#[derive(Clone)]
pub struct ToolbarGroup {
    pub items: Vec<ToolbarItem>,
}

impl ToolbarGroup {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn button(mut self, button: ToolbarButton) -> Self {
        self.items.push(ToolbarItem::Button(button));
        self
    }

    pub fn separator(mut self) -> Self {
        self.items.push(ToolbarItem::Separator);
        self
    }

    pub fn spacer(mut self) -> Self {
        self.items.push(ToolbarItem::Spacer);
        self
    }

    pub fn buttons(mut self, buttons: Vec<ToolbarButton>) -> Self {
        for button in buttons {
            self.items.push(ToolbarItem::Button(button));
        }
        self
    }
}

impl Default for ToolbarGroup {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Toolbar {
    groups: Vec<ToolbarGroup>,
    size: ToolbarSize,
    style: StyleRefinement,
}

impl Toolbar {
    pub fn new() -> Self {
        Self {
            groups: Vec::new(),
            size: ToolbarSize::Md,
            style: StyleRefinement::default(),
        }
    }

    pub fn size(mut self, size: ToolbarSize) -> Self {
        self.size = size;
        self
    }

    pub fn group(mut self, group: ToolbarGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn groups(mut self, groups: Vec<ToolbarGroup>) -> Self {
        self.groups.extend(groups);
        self
    }
}

impl Default for Toolbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Toolbar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for Toolbar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme(cx);
        let button_size = self.size.button_size();
        let icon_size = self.size.icon_size();
        let user_style = self.style.clone();

        let group_count = self.groups.len();
        let group_elements: Vec<AnyElement> = self
            .groups
            .iter()
            .enumerate()
            .map(|(group_idx, group)| {
                let is_last_group = group_idx + 1 == group_count;
                let item_elements: Vec<AnyElement> = group
                    .items
                    .iter()
                    .map(|item| match item {
                        ToolbarItem::Button(button) => render_toolbar_button(
                            button.clone(),
                            button_size,
                            icon_size,
                            theme.clone(),
                            window,
                            cx,
                        )
                        .into_any_element(),
                        ToolbarItem::Separator => div()
                            .w(px(1.0))
                            .h(button_size * 0.6)
                            .bg(theme.tokens.border)
                            .mx(px(4.0))
                            .into_any_element(),
                        ToolbarItem::Spacer => div().flex_1().into_any_element(),
                    })
                    .collect();

                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .children(item_elements)
                    .when(!is_last_group, |this| {
                        this.child(
                            div()
                                .w(px(1.0))
                                .h(button_size * 0.6)
                                .bg(theme.tokens.border)
                                .mx(px(4.0)),
                        )
                    })
                    .into_any_element()
            })
            .collect();

        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(8.0))
            .py(px(6.0))
            .bg(theme.tokens.background)
            .border_b_1()
            .border_color(theme.tokens.border)
            .children(group_elements)
            .map(|this| {
                let mut div = this;
                div.style().refine(&user_style);
                div
            })
    }
}

fn render_toolbar_button(
    button: ToolbarButton,
    button_size: Pixels,
    icon_size: Pixels,
    theme: Theme,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let action_available = button
        .action_binding
        .as_ref()
        .is_none_or(|binding| binding.is_available(None, window, cx));
    let disabled = button.disabled || !action_available;
    let on_click = button.on_click.or_else(|| {
        button
            .action_binding
            .as_ref()
            .map(|binding| binding.dispatch_handler(None))
    });

    div()
        .size(button_size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.tokens.radius_sm)
        .cursor(if disabled {
            CursorStyle::Arrow
        } else {
            CursorStyle::PointingHand
        })
        .when(disabled, |div| div.opacity(0.5))
        .when(button.pressed && !disabled, |div| {
            div.bg(theme.tokens.accent)
        })
        .when(!disabled, |div| {
            div.hover(|style| {
                if button.pressed {
                    style.bg(theme.tokens.accent.opacity(0.8))
                } else {
                    style.bg(theme.tokens.muted)
                }
            })
        })
        .when_some(on_click.filter(|_| !disabled), |div, handler| {
            div.on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                handler(window, cx);
            })
        })
        .child(Icon::new(button.icon).size(icon_size).color(if disabled {
            theme.tokens.muted_foreground
        } else {
            theme.tokens.foreground
        }))
        .children((button.variant == ToolbarButtonVariant::Dropdown).then(|| {
            div()
                .absolute()
                .bottom(px(2.0))
                .right(px(2.0))
                .child(
                    Icon::new("chevron-down")
                        .size(px(10.0))
                        .color(theme.tokens.foreground),
                )
                .into_any_element()
        }))
}
