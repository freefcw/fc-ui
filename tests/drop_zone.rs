use std::{cell::RefCell, rc::Rc};

use fc_ui::components::drag_drop::{DragData, Draggable, DropZone};
use gpui::{
    div, px, size, Context, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window,
};

fn debug_bounds(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("missing debug bounds for {selector}"))
}

#[gpui::test]
fn nested_drop_zone_can_drop_false_preserves_drag_for_ancestor(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct NestedDropView {
        inner_drops: Rc<RefCell<Vec<String>>>,
        outer_drops: Rc<RefCell<Vec<String>>>,
    }

    impl Render for NestedDropView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let inner_drops = self.inner_drops.clone();
            let outer_drops = self.outer_drops.clone();

            div()
                .size_full()
                .flex()
                .flex_row()
                .gap(px(16.0))
                .p(px(16.0))
                .child(
                    div()
                        .debug_selector(|| "drag-source".into())
                        .w(px(80.0))
                        .h(px(40.0))
                        .child(
                            Draggable::new("drag-source", DragData::new("outer-only".to_string()))
                                .w(px(80.0))
                                .h(px(40.0))
                                .child("Drag"),
                        ),
                )
                .child(
                    DropZone::<String>::new("outer-zone")
                        .debug_selector(|| "outer-zone".into())
                        .w(px(200.0))
                        .h(px(160.0))
                        .can_drop(|data, _, _| data.data == "outer-only")
                        .on_drop(move |data, _, _| {
                            outer_drops.borrow_mut().push(data.data.clone());
                        })
                        .child(
                            DropZone::<String>::new("inner-zone")
                                .debug_selector(|| "inner-zone".into())
                                .w(px(120.0))
                                .h(px(80.0))
                                .can_drop(|data, _, _| data.data == "inner-only")
                                .on_drop(move |data, _, _| {
                                    inner_drops.borrow_mut().push(data.data.clone());
                                }),
                        ),
                )
        }
    }

    let inner_drops = Rc::new(RefCell::new(Vec::new()));
    let outer_drops = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let inner_drops = inner_drops.clone();
        let outer_drops = outer_drops.clone();
        move |_, _| NestedDropView {
            inner_drops,
            outer_drops,
        }
    });
    cx.simulate_resize(size(px(400.0), px(240.0)));
    cx.update(|window, app| window.draw(app).clear());

    let source = debug_bounds(cx, "drag-source");
    let inner = debug_bounds(cx, "inner-zone");

    cx.simulate_mouse_down(source.center(), MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(
        inner.center(),
        Some(MouseButton::Left),
        Modifiers::default(),
    );
    cx.simulate_mouse_up(inner.center(), MouseButton::Left, Modifiers::default());
    cx.run_until_parked();

    assert!(inner_drops.borrow().is_empty());
    assert_eq!(outer_drops.borrow().as_slice(), ["outer-only"]);
}
