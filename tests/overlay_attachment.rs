use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{Arc, Mutex},
};

use fc_ui::{
    components::{
        combobox::{Combobox, ComboboxState},
        select::{Select, SelectOption},
    },
    navigation::menu::{MenuBar, MenuBarItem, MenuItem},
    overlays::{
        hover_card::{HoverCard, HoverCardPosition},
        popover::{Popover, PopoverContent},
    },
};
use gpui::{
    div, point, px, size, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    Modifiers, MouseButton, ParentElement as _, Render, Styled as _, TestAppContext,
    VisualTestContext, Window,
};

fn debug_bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug bounds for {selector}"))
}

#[gpui::test]
fn popover_flips_above_trigger_without_overlapping_at_bottom_edge(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct PopoverBottomEdgeView;

    impl Render for PopoverBottomEdgeView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(16.0))
                .child(
                    Popover::new("bottom-edge-popover")
                        .trigger(
                            div()
                                .debug_selector(|| "popover-trigger".into())
                                .w(px(120.0))
                                .h(px(36.0))
                                .child("Open"),
                        )
                        .content(|window, cx| {
                            cx.new(|cx| {
                                PopoverContent::new(window, cx, |_, _| {
                                    div()
                                        .debug_selector(|| "popover-panel".into())
                                        .w(px(200.0))
                                        .h(px(140.0))
                                        .into_any_element()
                                })
                            })
                        }),
                )
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| PopoverBottomEdgeView);
    cx.simulate_resize(size(px(400.0), px(300.0)));
    cx.update(|window, app| window.draw(app).clear(app));

    let trigger = debug_bounds(cx, "popover-trigger");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, app| window.draw(app).clear(app));

    let panel = debug_bounds(cx, "popover-panel");
    assert!(
        panel.bottom() <= trigger.top(),
        "expected flipped popover panel ({panel:?}) to stay above trigger ({trigger:?})"
    );
}

#[gpui::test]
fn select_dropdown_flips_above_trigger_at_bottom_edge(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct SelectBottomEdgeView {
        select: Entity<Select<usize>>,
    }

    impl Render for SelectBottomEdgeView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(16.0))
                .child(
                    div()
                        .debug_selector(|| "select-host".into())
                        .w(px(220.0))
                        .child(self.select.clone()),
                )
        }
    }

    let selected = Arc::new(Mutex::new(None::<usize>));
    let (_, cx) = cx.add_window_view({
        let selected = selected.clone();
        move |_, cx| {
            let options = (0..8)
                .map(|i| SelectOption::new(i, format!("Option {i}")))
                .collect();
            let select = cx.new(|cx| {
                Select::new(cx)
                    .options(options)
                    .on_change(move |val, _, _| {
                        *selected.lock().unwrap() = Some(*val);
                    })
            });
            SelectBottomEdgeView { select }
        }
    });
    cx.simulate_resize(size(px(400.0), px(320.0)));
    cx.update(|window, app| window.draw(app).clear(app));

    let trigger = debug_bounds(cx, "select-host");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, app| window.draw(app).clear(app));

    // Clicking above the bottom-docked trigger selects an option from the
    // flipped dropdown, proving it opened cleanly above the trigger.
    cx.simulate_click(
        point(trigger.left() + px(32.0), trigger.top() - px(24.0)),
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(
        selected.lock().unwrap().is_some(),
        "expected select dropdown to flip above trigger ({trigger:?}) and accept clicks"
    );
}

#[gpui::test]
fn combobox_dropdown_flips_above_trigger_at_bottom_edge(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct ComboboxBottomEdgeView {
        combobox: Entity<Combobox<String>>,
    }

    impl Render for ComboboxBottomEdgeView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(16.0))
                .child(
                    div()
                        .debug_selector(|| "combobox-host".into())
                        .w(px(220.0))
                        .child(self.combobox.clone()),
                )
        }
    }

    let picked = Rc::new(RefCell::new(None::<String>));
    let (_, cx) = cx.add_window_view({
        let picked = picked.clone();
        move |_, cx| {
            let state = cx.new(|_| ComboboxState::new());
            let items: Vec<String> = (0..8).map(|i| format!("Choice {i}")).collect();
            let combobox = cx.new(|cx| {
                Combobox::new(items, &state, cx).on_select(move |val: &String, _, _| {
                    *picked.borrow_mut() = Some(val.clone());
                })
            });
            ComboboxBottomEdgeView { combobox }
        }
    });
    cx.simulate_resize(size(px(400.0), px(320.0)));
    cx.update(|window, app| window.draw(app).clear(app));

    let trigger = debug_bounds(cx, "combobox-host");
    cx.simulate_click(trigger.center(), Modifiers::default());
    cx.update(|window, app| window.draw(app).clear(app));

    cx.simulate_click(
        point(trigger.left() + px(32.0), trigger.top() - px(24.0)),
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(
        picked.borrow().is_some(),
        "expected combobox dropdown to flip above trigger ({trigger:?}) and accept clicks"
    );
}

#[gpui::test]
fn menubar_dropdown_flips_above_trigger_at_bottom_edge(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct MenuBarBottomEdgeView {
        bar: Entity<MenuBar>,
    }

    impl Render for MenuBarBottomEdgeView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().flex().flex_col().justify_end().child(
                div()
                    .debug_selector(|| "menubar-host".into())
                    .child(self.bar.clone()),
            )
        }
    }

    let clicked = Rc::new(Cell::new(0usize));
    let (_, cx) = cx.add_window_view({
        let clicked = clicked.clone();
        move |_, cx| {
            let items = (0..6)
                .map(|i| {
                    let clicked = clicked.clone();
                    MenuItem::new(format!("item-{i}"), format!("Action {i}")).on_click(
                        move |_, _| {
                            clicked.set(clicked.get() + 1);
                        },
                    )
                })
                .collect();
            let bar =
                cx.new(|_| MenuBar::new(vec![MenuBarItem::new("file", "File").with_items(items)]));
            MenuBarBottomEdgeView { bar }
        }
    });
    cx.simulate_resize(size(px(400.0), px(300.0)));
    cx.update(|window, app| window.draw(app).clear(app));

    let bar_bounds = debug_bounds(cx, "menubar-host");
    cx.simulate_mouse_down(
        point(bar_bounds.left() + px(24.0), bar_bounds.center().y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, app| window.draw(app).clear(app));

    // Clicking above the bottom-docked bar must hit an item in the flipped
    // dropdown menu, proving it rendered above the trigger without overlapping.
    cx.simulate_mouse_down(
        point(bar_bounds.left() + px(40.0), bar_bounds.top() - px(24.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert_eq!(
        clicked.get(),
        1,
        "expected flipped MenuBar dropdown to receive click above bar ({bar_bounds:?})"
    );
}

#[gpui::test]
fn hover_card_flips_above_trigger_when_positioned_at_bottom_edge(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct HoverCardBottomEdgeView {
        open: bool,
    }

    impl Render for HoverCardBottomEdgeView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(16.0))
                .child(
                    HoverCard::new()
                        .id("bottom-hover-card")
                        .position(HoverCardPosition::Bottom)
                        .is_open(self.open)
                        .trigger(
                            div()
                                .debug_selector(|| "hover-trigger".into())
                                .w(px(120.0))
                                .h(px(32.0))
                                .child("Hover me"),
                        )
                        .content(
                            div()
                                .debug_selector(|| "hover-content".into())
                                .w(px(200.0))
                                .h(px(120.0))
                                .child("Details"),
                        ),
                )
        }
    }

    let (view, cx) = cx.add_window_view(|_, _| HoverCardBottomEdgeView { open: false });
    cx.simulate_resize(size(px(400.0), px(300.0)));
    // First draw measures trigger_bounds into HoverCardState.
    cx.update(|window, app| window.draw(app).clear(app));

    view.update(cx, |view, cx| {
        view.open = true;
        cx.notify();
    });
    cx.update(|window, app| window.draw(app).clear(app));

    let trigger = debug_bounds(cx, "hover-trigger");
    let card = debug_bounds(cx, "hover-content");
    assert!(
        card.bottom() <= trigger.top(),
        "expected hover card ({card:?}) to flip above trigger ({trigger:?})"
    );
}

#[gpui::test]
fn hover_card_mounted_already_open_flips_after_initial_bounds_measure(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct InitiallyOpenHoverCardView;

    impl Render for InitiallyOpenHoverCardView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .justify_end()
                .p(px(16.0))
                .child(
                    HoverCard::new()
                        .id("initial-open-hover-card")
                        .position(HoverCardPosition::Bottom)
                        .is_open(true)
                        .trigger(
                            div()
                                .debug_selector(|| "initial-hover-trigger".into())
                                .w(px(120.0))
                                .h(px(32.0))
                                .child("Guide"),
                        )
                        .content(
                            div()
                                .debug_selector(|| "initial-hover-content".into())
                                .w(px(200.0))
                                .h(px(120.0))
                                .child("Onboarding tip"),
                        ),
                )
        }
    }

    let (_, cx) = cx.add_window_view(|_, _| InitiallyOpenHoverCardView);
    cx.simulate_resize(size(px(400.0), px(300.0)));
    cx.update(|window, app| window.draw(app).clear(app));
    cx.run_until_parked();
    cx.update(|window, app| window.draw(app).clear(app));

    let trigger = debug_bounds(cx, "initial-hover-trigger");
    let card = debug_bounds(cx, "initial-hover-content");
    assert!(
        card.bottom() <= trigger.top(),
        "expected initially open hover card ({card:?}) to flip above trigger ({trigger:?})"
    );
}
