//! Menu system for dropdown and context menus.

use crate::capabilities::foundation::theme::{use_theme, Theme};
use crate::capabilities::primitives::icon::Icon;
use crate::capabilities::primitives::icon_source::IconSource;
use crate::capabilities::primitives::text::{body, caption};
use gpui::{prelude::FluentBuilder as _, InteractiveElement, *};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub enum MenuItemKind {
    Action,
    Checkbox { checked: bool },
    Radio { checked: bool },
    Submenu,
    Separator,
}

#[derive(Clone)]
pub struct MenuItem {
    pub id: SharedString,
    pub label: SharedString,
    pub icon: Option<IconSource>,
    pub shortcut: Option<SharedString>,
    pub kind: MenuItemKind,
    pub disabled: bool,
    pub on_click: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    pub children: Vec<MenuItem>,
    action_binding: Option<crate::capabilities::navigation::ActionBinding>,
}

impl MenuItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            kind: MenuItemKind::Action,
            disabled: false,
            on_click: None,
            children: Vec::new(),
            action_binding: None,
        }
    }

    pub fn separator() -> Self {
        Self {
            id: SharedString::from("separator"),
            label: SharedString::from(""),
            icon: None,
            shortcut: None,
            kind: MenuItemKind::Separator,
            disabled: false,
            on_click: None,
            children: Vec::new(),
            action_binding: None,
        }
    }

    pub fn checkbox(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        checked: bool,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            kind: MenuItemKind::Checkbox { checked },
            disabled: false,
            on_click: None,
            children: Vec::new(),
            action_binding: None,
        }
    }

    pub fn submenu(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            shortcut: None,
            kind: MenuItemKind::Submenu,
            disabled: false,
            on_click: None,
            children: Vec::new(),
            action_binding: None,
        }
    }

    pub fn with_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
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

    /// Bind this menu item to a GPUI [`Action`]. Availability is evaluated on
    /// each render (automatically disabling the item when no matching listener
    /// is in scope) and clicking dispatches the action to `focus_handle`, the
    /// enclosing menu's target focus (e.g., the view focused before opening a
    /// [`MenuBar`]), or the active window focus.
    pub fn action(mut self, action: impl Action, focus_handle: Option<&FocusHandle>) -> Self {
        self.action_binding = Some(crate::capabilities::navigation::ActionBinding::new(
            action,
            focus_handle.cloned(),
        ));
        self.on_click = None;
        self
    }

    pub fn with_children(mut self, children: Vec<MenuItem>) -> Self {
        self.children = children;
        self
    }
}

#[derive(IntoElement)]
pub struct Menu {
    items: Vec<MenuItem>,
    min_width: Pixels,
    max_height: Option<Pixels>,
    action_focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl Menu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self {
            items,
            min_width: px(200.0),
            max_height: Some(px(400.0)),
            action_focus: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn min_width(mut self, width: Pixels) -> Self {
        self.min_width = width;
        self
    }

    pub fn max_height(mut self, height: Option<Pixels>) -> Self {
        self.max_height = height;
        self
    }

    /// Set the default focus target used to check availability and dispatch
    /// [`MenuItem::action`] items that do not specify an explicit focus handle.
    pub fn action_focus(mut self, focus_handle: FocusHandle) -> Self {
        self.action_focus = Some(focus_handle);
        self
    }
}

impl Styled for Menu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Menu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = use_theme(cx);
        let user_style = self.style;
        let action_focus = self.action_focus;
        let item_elements: Vec<AnyElement> = self
            .items
            .into_iter()
            .map(|item| {
                render_menu_item(item, theme.clone(), action_focus.as_ref(), window, cx)
                    .into_any_element()
            })
            .collect();

        div()
            .min_w(self.min_width)
            .when_some(self.max_height, |div, h| div.max_h(h))
            .flex()
            .flex_col()
            .bg(theme.tokens.popover)
            .border_1()
            .border_color(theme.tokens.border)
            .rounded(theme.tokens.radius_md)
            .shadow_lg()
            .p(px(4.0))
            .children(item_elements)
            .map(|this| {
                let mut div = this;
                div.style().refine(&user_style);
                div
            })
    }
}

fn render_menu_item(
    item: MenuItem,
    theme: Theme,
    fallback_focus: Option<&FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    match item.kind {
        MenuItemKind::Separator => div()
            .h(px(1.0))
            .bg(theme.tokens.border)
            .my(px(4.0))
            .mx(px(8.0)),
        _ => {
            let is_checked = matches!(
                item.kind,
                MenuItemKind::Checkbox { checked: true } | MenuItemKind::Radio { checked: true }
            );
            let has_submenu = matches!(item.kind, MenuItemKind::Submenu);
            let action_available = item
                .action_binding
                .as_ref()
                .is_none_or(|binding| binding.is_available(fallback_focus, window, cx));
            let disabled = item.disabled || !action_available;
            let on_click = item.on_click.or_else(|| {
                item.action_binding
                    .as_ref()
                    .map(|binding| binding.dispatch_handler(fallback_focus))
            });

            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .px(px(12.0))
                .py(px(8.0))
                .rounded(theme.tokens.radius_sm)
                .cursor(if disabled {
                    CursorStyle::Arrow
                } else {
                    CursorStyle::PointingHand
                })
                .when(disabled, |div| div.opacity(0.5))
                .when(!disabled, |div| {
                    div.hover(|style| style.bg(theme.tokens.accent))
                })
                .when_some(on_click.filter(|_| !disabled), |div, handler| {
                    div.on_mouse_down(MouseButton::Left, move |_event, window, cx| {
                        handler(window, cx);
                    })
                })
                .child(
                    div()
                        .w(px(16.0))
                        .h(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(is_checked, |div| {
                            div.child(
                                Icon::new("check")
                                    .size(px(12.0))
                                    .color(theme.tokens.foreground),
                            )
                        }),
                )
                .when_some(item.icon, |div, icon| {
                    div.child(Icon::new(icon).size(px(16.0)).color(if disabled {
                        theme.tokens.muted_foreground
                    } else {
                        theme.tokens.foreground
                    }))
                })
                .child(div().flex_1().child(body(item.label).color(if disabled {
                    theme.tokens.muted_foreground
                } else {
                    theme.tokens.foreground
                })))
                .when_some(item.shortcut, |div, shortcut| {
                    div.child(
                        caption(shortcut)
                            .color(theme.tokens.muted_foreground)
                            .no_wrap(),
                    )
                })
                .when(has_submenu, |div| {
                    div.child(
                        Icon::new("chevron-right")
                            .size(px(14.0))
                            .color(theme.tokens.muted_foreground),
                    )
                })
        }
    }
}

#[derive(Clone)]
pub struct MenuBarItem {
    pub id: SharedString,
    pub label: SharedString,
    pub menu_items: Vec<MenuItem>,
}

impl MenuBarItem {
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            menu_items: Vec::new(),
        }
    }

    pub fn with_items(mut self, items: Vec<MenuItem>) -> Self {
        self.menu_items = items;
        self
    }
}

actions!(menu, [DismissMenu]);

pub struct MenuBar {
    items: Vec<MenuBarItem>,
    active_menu: Option<usize>,
    item_bounds: Vec<Option<Bounds<Pixels>>>,
    focus_handle: Option<FocusHandle>,
    previous_focus: Option<FocusHandle>,
}

impl MenuBar {
    pub fn new(items: Vec<MenuBarItem>) -> Self {
        let item_bounds = items.iter().map(|_| None).collect();
        Self {
            items,
            active_menu: None,
            item_bounds,
            focus_handle: None,
            previous_focus: None,
        }
    }
}

impl Render for MenuBar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = use_theme(cx);
        let focus_handle = self
            .focus_handle
            .get_or_insert_with(|| cx.focus_handle())
            .clone();

        div()
            .key_context("MenuBar")
            .track_focus(&focus_handle)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                if this.active_menu.is_some() {
                    this.active_menu = None;
                    this.previous_focus = None;
                    cx.notify();
                }
            }))
            .when(self.active_menu.is_some(), |this| {
                this.on_action(cx.listener(|this, _: &DismissMenu, _window, cx| {
                    this.active_menu = None;
                    this.previous_focus = None;
                    cx.notify();
                }))
            })
            .flex()
            .items_center()
            .h(px(40.0))
            .px(px(8.0))
            .gap(px(2.0))
            .bg(theme.tokens.background)
            .border_b_1()
            .border_color(theme.tokens.border)
            .children(self.items.iter().enumerate().map(|(idx, item)| {
                let is_active = self.active_menu == Some(idx);
                let label = item.label.clone();
                let focus_handle = focus_handle.clone();
                let entity = cx.entity().clone();
                let previous_focus = self.previous_focus.clone();

                let dropdown = if is_active {
                    self.item_bounds.get(idx).copied().flatten().map(|bounds| {
                        let mut menu = Menu::new(item.menu_items.clone());
                        if let Some(target) = previous_focus {
                            menu = menu.action_focus(target);
                        }
                        deferred(
                            anchored()
                                .snap_to_window_with_margin(px(8.0))
                                .anchor(Corner::TopLeft)
                                .attach(bounds, Corner::BottomLeft)
                                .child(div().occlude().child(menu)),
                        )
                        .with_priority(1)
                        .into_any_element()
                    })
                } else {
                    None
                };

                div()
                    .relative()
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(theme.tokens.radius_sm)
                    .cursor(CursorStyle::PointingHand)
                    .when(is_active, |div| div.bg(theme.tokens.accent))
                    .when(!is_active, |div| {
                        div.hover(|style| style.bg(theme.tokens.muted))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _event, window, cx| {
                            let opening = this.active_menu != Some(idx);
                            if opening {
                                if this.active_menu.is_none() {
                                    this.previous_focus = window.focused(cx);
                                }
                                this.active_menu = Some(idx);
                                window.focus(&focus_handle);
                            } else {
                                this.active_menu = None;
                                this.previous_focus = None;
                            }
                            cx.notify();
                        }),
                    )
                    .child(body(label).color(theme.tokens.foreground))
                    .child(
                        canvas(
                            move |bounds, _window, cx| {
                                entity.update(cx, |this, _| {
                                    if let Some(slot) = this.item_bounds.get_mut(idx) {
                                        *slot = Some(bounds);
                                    }
                                });
                            },
                            |_bounds, _, _window, _cx| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .children(dropdown)
            }))
    }
}

pub fn init_menu_bar(cx: &mut App) {
    if !crate::capabilities::foundation::initialization::begin(cx, "menu-bar") {
        return;
    }
    cx.bind_keys([KeyBinding::new("escape", DismissMenu, Some("MenuBar"))]);
}

/// Legacy navigation-scoped context menu, retained only for source
/// compatibility.
///
/// It is superseded by the overlays-based `ContextMenu`
/// (`crate::overlays::context_menu`), which is the implementation the
/// prelude, facades, and demos actually use; unlike this struct, the overlays
/// version participates in focus management and dismissal handling.
///
/// The deprecation lives on `ContextMenu::new` rather than on the struct
/// itself so the prelude's re-export stays warning-free.
#[derive(IntoElement)]
pub struct ContextMenu {
    items: Vec<MenuItem>,
    position: Point<Pixels>,
}

impl ContextMenu {
    #[deprecated(note = "superseded by overlays::context_menu::ContextMenu; removal in 0.10")]
    pub fn new(items: Vec<MenuItem>, position: Point<Pixels>) -> Self {
        Self { items, position }
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = use_theme(cx);
        let item_elements: Vec<AnyElement> = self
            .items
            .into_iter()
            .map(|item| render_menu_item(item, theme.clone(), None, window, cx).into_any_element())
            .collect();

        anchored()
            .snap_to_window_with_margin(px(8.0))
            .anchor(Corner::TopLeft)
            .position(self.position)
            .child(
                div()
                    .min_w(px(200.0))
                    .max_h(px(400.0))
                    .flex()
                    .flex_col()
                    .bg(theme.tokens.popover)
                    .border_1()
                    .border_color(theme.tokens.border)
                    .rounded(theme.tokens.radius_md)
                    .shadow_lg()
                    .p(px(4.0))
                    .children(item_elements),
            )
    }
}
