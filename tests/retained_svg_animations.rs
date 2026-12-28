use std::{cell::Cell, rc::Rc, time::Duration};

use fc_ui::components::{
    button::Button,
    icon::Icon,
    progress::{CircularProgress, SpinnerType},
    pulse_indicator::PulseIndicator,
    spinner::Spinner,
};
use gpui::{
    div, px, size, Context, IntoElement, ParentElement as _, Render, Styled as _, TestAppContext,
    Window,
};

#[gpui::test]
fn retained_scene_svg_animations_do_not_rerender_enclosing_view(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);

    struct AnimatedIndicatorsView {
        renders: Rc<Cell<usize>>,
    }

    impl Render for AnimatedIndicatorsView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            self.renders.set(self.renders.get() + 1);
            div()
                .size_full()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(Spinner::new())
                .child(CircularProgress::indeterminate().spinner_type(SpinnerType::Dot))
                .child(CircularProgress::indeterminate().spinner_type(SpinnerType::Arc))
                .child(CircularProgress::indeterminate().spinner_type(SpinnerType::ArcNoTrack))
                .child(CircularProgress::indeterminate().spinner_type(SpinnerType::GrowingCircle))
                .child(PulseIndicator::new("pulse-indicator-retained"))
                .child(Button::new("loading-btn", "Saving").loading(true))
                .child(Icon::new("loader").spin(Duration::from_secs(1)))
        }
    }

    let renders = Rc::new(Cell::new(0));
    let (_, cx) = cx.add_window_view({
        let renders = renders.clone();
        move |_, _| AnimatedIndicatorsView { renders }
    });
    cx.simulate_resize(size(px(480.0), px(120.0)));
    cx.update(|window, app| window.draw(app).clear(app));
    let initial_renders = renders.get();
    assert!(initial_renders >= 1);

    // Advancing the clock and pumping frames must not schedule view re-renders
    // for retained-scene SVG animations.
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(120));
        cx.update(|window, app| {
            window.simulate_next_frame(app);
        });
        cx.run_until_parked();
    }
    assert_eq!(renders.get(), initial_renders);
}
