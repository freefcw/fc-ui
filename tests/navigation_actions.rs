use std::{cell::Cell, rc::Rc};

use fc_ui::navigation::{
    menu::{MenuBar, MenuBarItem, MenuItem},
    toolbar::{Toolbar, ToolbarButton, ToolbarGroup},
};
use gpui::{
    actions, div, point, px, size, AppContext as _, Context, Entity, FocusHandle,
    InteractiveElement as _, IntoElement, Modifiers, MouseButton, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window,
};

actions!(
    navigation_action_tests,
    [ScopedAction, FocusedAction, GlobalAction, UnboundAction]
);

fn debug_bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug bounds for {selector}"))
}

#[gpui::test]
fn persistent_toolbar_and_menubar_actions_track_live_focus_and_dispatch(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    let scoped_runs = Rc::new(Cell::new(0usize));
    let focused_runs = Rc::new(Cell::new(0usize));
    let global_runs = Rc::new(Cell::new(0usize));
    cx.update({
        let global_runs = global_runs.clone();
        move |app| {
            app.on_action(move |_: &GlobalAction, _| {
                global_runs.set(global_runs.get() + 1);
            });
        }
    });

    struct ActionBindingView {
        scoped_focus: FocusHandle,
        editor_focus: FocusHandle,
        sidebar_focus: FocusHandle,
        scoped_runs: Rc<Cell<usize>>,
        focused_runs: Rc<Cell<usize>>,
        toolbar: Entity<Toolbar>,
        menubar: Entity<MenuBar>,
    }

    impl Render for ActionBindingView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let scoped_runs = self.scoped_runs.clone();
            let focused_runs = self.focused_runs.clone();
            div()
                .size_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .debug_selector(|| "action-menubar".into())
                        .child(self.menubar.clone()),
                )
                .child(
                    div()
                        .debug_selector(|| "action-toolbar".into())
                        .child(self.toolbar.clone()),
                )
                .child(
                    div()
                        .track_focus(&self.scoped_focus)
                        .on_action(move |_: &ScopedAction, _, _| {
                            scoped_runs.set(scoped_runs.get() + 1);
                        })
                        .h(px(24.0))
                        .child("Scoped target"),
                )
                .child(
                    div()
                        .track_focus(&self.editor_focus)
                        .on_action(move |_: &FocusedAction, _, _| {
                            focused_runs.set(focused_runs.get() + 1);
                        })
                        .h(px(24.0))
                        .child("Editor pane"),
                )
                .child(
                    div()
                        .track_focus(&self.sidebar_focus)
                        .h(px(24.0))
                        .child("Sidebar pane"),
                )
        }
    }

    let (view, cx) = cx.add_window_view({
        let scoped_runs = scoped_runs.clone();
        let focused_runs = focused_runs.clone();
        move |_, cx| {
            let scoped_focus = cx.focus_handle();
            let editor_focus = cx.focus_handle();
            let sidebar_focus = cx.focus_handle();

            // Built ONCE at view initialization (like real applications do),
            // never recreated in `render()`.
            let toolbar = cx.new(|_| {
                Toolbar::new().group(
                    ToolbarGroup::new()
                        .button(
                            ToolbarButton::new("tb-scoped", "check")
                                .action(ScopedAction, Some(&scoped_focus)),
                        )
                        .button(
                            ToolbarButton::new("tb-focused", "check").action(FocusedAction, None),
                        )
                        .button(ToolbarButton::new("tb-global", "check").action(GlobalAction, None))
                        .button(
                            ToolbarButton::new("tb-unbound", "check")
                                .action(UnboundAction, Some(&scoped_focus)),
                        ),
                )
            });
            let menubar = cx.new(|_| {
                MenuBar::new(vec![MenuBarItem::new("file", "File").with_items(vec![
                    MenuItem::new("menu-focused", "Run Focused").action(FocusedAction, None),
                    MenuItem::new("menu-unbound", "Unbound").action(UnboundAction, None),
                ])])
            });

            ActionBindingView {
                scoped_focus,
                editor_focus,
                sidebar_focus,
                scoped_runs,
                focused_runs,
                toolbar,
                menubar,
            }
        }
    });
    cx.simulate_resize(size(px(400.0), px(320.0)));
    // Frame 0 populates GPUI's dispatch tree and schedules a next-frame refresh;
    // pumping next-frame + drawing frame 1 activates live availability on the
    // persistent Toolbar / MenuBar without panicking on frame 0.
    cx.update(|window, app| window.draw(app).clear(app));
    cx.update(|window, app| {
        window.simulate_next_frame(app);
    });
    cx.update(|window, app| window.draw(app).clear(app));

    let toolbar = debug_bounds(cx, "action-toolbar");
    let button_x = |index: usize| toolbar.left() + px(8.0 + 18.0 + index as f32 * 40.0);

    // Scoped + Global work immediately; Unbound does nothing; Focused is not yet focused.
    cx.simulate_click(point(button_x(0), toolbar.center().y), Modifiers::default());
    cx.simulate_click(point(button_x(1), toolbar.center().y), Modifiers::default());
    cx.simulate_click(point(button_x(2), toolbar.center().y), Modifiers::default());
    cx.simulate_click(point(button_x(3), toolbar.center().y), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(scoped_runs.get(), 1);
    assert_eq!(focused_runs.get(), 0);
    assert_eq!(global_runs.get(), 1);

    // Focus the editor pane: the SAME persistent toolbar button becomes live.
    let editor_focus = view.read_with(cx, |view, _| view.editor_focus.clone());
    cx.update(|window, cx| window.focus(&editor_focus, cx));
    cx.update(|window, app| window.draw(app).clear(app));

    cx.simulate_click(point(button_x(1), toolbar.center().y), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(focused_runs.get(), 1);

    // Open MenuBar while focused on the editor pane: MenuBar steals focus for
    // Escape dismissal, yet clicking "Run Focused" still targets the editor pane!
    let menubar = debug_bounds(cx, "action-menubar");
    cx.simulate_mouse_down(
        point(menubar.left() + px(24.0), menubar.center().y),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.update(|window, app| window.draw(app).clear(app));
    cx.simulate_mouse_down(
        point(menubar.left() + px(40.0), menubar.bottom() + px(20.0)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert_eq!(focused_runs.get(), 2);

    // Move focus to the sidebar pane (no FocusedAction handler): the SAME
    // persistent toolbar button automatically disables again.
    let sidebar_focus = view.read_with(cx, |view, _| view.sidebar_focus.clone());
    cx.update(|window, cx| window.focus(&sidebar_focus, cx));
    cx.update(|window, app| window.draw(app).clear(app));

    cx.simulate_click(point(button_x(1), toolbar.center().y), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(focused_runs.get(), 2);
}
