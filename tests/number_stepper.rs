use fc_ui::prelude::NumberStepper;
use gpui::{
    div, Context, Entity, FocusHandle, IntoElement, KeyUpEvent, Keystroke, ParentElement,
    PlatformInput, Render, TestAppContext, VisualTestContext, Window,
};
use std::{cell::Cell, rc::Rc};

const DECREMENT: &str = "number-stepper-decrement";
const INCREMENT: &str = "number-stepper-increment";

struct Host {
    label: &'static str,
    name: Option<&'static str>,
    muted: bool,
    disabled: bool,
    can_decrement: bool,
    can_increment: bool,
    decrements: Rc<Cell<usize>>,
    increments: Rc<Cell<usize>>,
}

impl Default for Host {
    fn default() -> Self {
        Self {
            label: "5%",
            name: Some("Refresh interval"),
            muted: false,
            disabled: false,
            can_decrement: true,
            can_increment: true,
            decrements: Rc::default(),
            increments: Rc::default(),
        }
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let decrements = self.decrements.clone();
        let increments = self.increments.clone();
        let mut stepper = NumberStepper::new("quota", self.label)
            .muted(self.muted)
            .disabled(self.disabled)
            .can_decrement(self.can_decrement)
            .can_increment(self.can_increment)
            .on_decrement(move |_, _, _| decrements.set(decrements.get() + 1))
            .on_increment(move |_, _, _| increments.set(increments.get() + 1));
        if let Some(name) = self.name {
            stepper = stepper.aria_label(name);
        }
        div().child(stepper)
    }
}

fn open(cx: &mut TestAppContext) -> (Entity<Host>, &mut VisualTestContext) {
    cx.update(fc_ui::init);
    let (host, cx) = cx.add_window_view(|_, _| Host::default());
    draw(cx);
    (host, cx)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn counts(host: &Entity<Host>, cx: &mut VisualTestContext) -> (usize, usize) {
    host.read_with(cx, |host, _| (host.decrements.get(), host.increments.get()))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let point = cx.debug_bounds(selector).expect("button bounds").center();
    cx.simulate_click(point, gpui::Modifiers::default());
    draw(cx);
}

fn key_down(cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    draw(cx);
}

fn key_up(cx: &mut VisualTestContext, key: &'static str) {
    // simulate_keystrokes dispatches only KeyDown. GPUI's native button click
    // synthesis happens on KeyUp, so exercise the real release event as well.
    let keystroke = Keystroke::parse(key).unwrap();
    cx.update(|window, cx| {
        window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    });
    draw(cx);
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    key_down(cx, key);
    key_up(cx, key);
}

fn next_tab_stop(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    // Tab traversal is a host policy in GPUI; use the same traversal primitive
    // as the host's Tab binding rather than installing component key handlers.
    cx.update(|window, cx| window.focus_next(cx));
    draw(cx);
    cx.update(|window, cx| window.focused(cx))
}

#[gpui::test]
fn mouse_enter_and_space_each_invoke_only_the_target_callback_once(cx: &mut TestAppContext) {
    let (host, cx) = open(cx);
    click(cx, DECREMENT);
    assert_eq!(counts(&host, cx), (1, 0));
    click(cx, INCREMENT);
    assert_eq!(counts(&host, cx), (1, 1));

    cx.update(|window, cx| window.blur(cx));
    next_tab_stop(cx).expect("decrement is a tab stop");
    for (index, key) in ["enter", "space"].into_iter().enumerate() {
        key_down(cx, key);
        assert_eq!(counts(&host, cx), (index + 1, 1), "not on key down");
        key_up(cx, key);
        assert_eq!(counts(&host, cx), (index + 2, 1));
    }
    next_tab_stop(cx).expect("increment is a tab stop");
    for (index, key) in ["enter", "space"].into_iter().enumerate() {
        key_down(cx, key);
        assert_eq!(counts(&host, cx), (3, index + 1), "not on key down");
        key_up(cx, key);
        assert_eq!(counts(&host, cx), (3, index + 2));
    }
    assert_eq!(
        host.read_with(cx, |host, _| host.label),
        "5%",
        "caller owns the label"
    );
}

#[gpui::test]
fn tab_order_and_focus_survive_caller_label_updates(cx: &mut TestAppContext) {
    let (host, cx) = open(cx);
    let decrement = next_tab_stop(cx).unwrap();
    let increment = next_tab_stop(cx).unwrap();
    assert_ne!(decrement, increment);
    assert_eq!(next_tab_stop(cx), Some(decrement.clone()));
    cx.update(|window, cx| window.focus_prev(cx));
    draw(cx);
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        Some(increment.clone())
    );

    host.update(cx, |host, cx| {
        host.label = "Off";
        host.muted = true;
        cx.notify();
    });
    draw(cx);
    assert_eq!(
        cx.update(|window, cx| window.focused(cx)),
        Some(increment.clone())
    );
    press(cx, "enter");
    assert_eq!(counts(&host, cx), (0, 1));
    assert_eq!(next_tab_stop(cx), Some(decrement));
    assert_eq!(next_tab_stop(cx), Some(increment));
}

#[gpui::test]
fn disabled_transitions_block_mouse_keyboard_and_tab_then_restore_interaction(
    cx: &mut TestAppContext,
) {
    for (disabled, can_decrement, can_increment) in [
        (true, true, true),
        (false, false, true),
        (false, true, false),
        (false, false, false),
    ] {
        let (host, cx) = open(cx);
        let decrement = next_tab_stop(cx).unwrap();
        let increment = next_tab_stop(cx).unwrap();
        // Disable a button while it owns focus, not only before the first draw.
        let stale_focus = if !can_increment || disabled {
            &increment
        } else {
            &decrement
        };
        cx.update(|window, cx| stale_focus.focus(window, cx));
        host.update(cx, |host, cx| {
            host.disabled = disabled;
            host.can_decrement = can_decrement;
            host.can_increment = can_increment;
            cx.notify();
        });
        draw(cx);
        press(cx, "enter");
        press(cx, "space");
        assert_eq!(
            counts(&host, cx),
            (0, 0),
            "disabled focused button cannot activate"
        );
        click(cx, DECREMENT);
        click(cx, INCREMENT);
        let expected = (
            usize::from(!disabled && can_decrement),
            usize::from(!disabled && can_increment),
        );
        assert_eq!(counts(&host, cx), expected);

        cx.update(|window, cx| window.blur(cx));
        let stop = next_tab_stop(cx);
        match expected {
            (0, 0) => assert_eq!(stop, None),
            (1, 0) => {
                assert_eq!(stop, Some(decrement.clone()));
                assert_eq!(next_tab_stop(cx), Some(decrement.clone()));
                press(cx, "enter");
                press(cx, "space");
                assert_eq!(counts(&host, cx), (3, 0));
            }
            (0, 1) => {
                assert_eq!(stop, Some(increment.clone()));
                assert_eq!(next_tab_stop(cx), Some(increment.clone()));
                press(cx, "enter");
                press(cx, "space");
                assert_eq!(counts(&host, cx), (0, 3));
            }
            _ => unreachable!(),
        }

        let before = counts(&host, cx);
        host.update(cx, |host, cx| {
            host.disabled = false;
            host.can_decrement = true;
            host.can_increment = true;
            cx.notify();
        });
        draw(cx);
        cx.update(|window, cx| window.blur(cx));
        assert_eq!(next_tab_stop(cx), Some(decrement));
        press(cx, "enter");
        press(cx, "space");
        assert_eq!(next_tab_stop(cx), Some(increment));
        press(cx, "enter");
        press(cx, "space");
        click(cx, DECREMENT);
        click(cx, INCREMENT);
        assert_eq!(counts(&host, cx), (before.0 + 3, before.1 + 3));
    }
}

#[cfg(feature = "accessibility")]
#[gpui::test]
fn group_names_and_button_semantics_follow_labels_and_disabled_state(cx: &mut TestAppContext) {
    let (host, cx) = open(cx);
    cx.simulate_accessibility_activation();
    for (label, name, muted, disabled, can_decrement, can_increment) in [
        ("5%", Some("Refresh interval"), false, false, true, true),
        ("Off", Some("Refresh interval"), true, false, false, true),
        ("5%", None, false, false, true, false),
        ("Off", None, true, true, true, true),
    ] {
        host.update(cx, |host, cx| {
            host.label = label;
            host.name = name;
            host.muted = muted;
            host.disabled = disabled;
            host.can_decrement = can_decrement;
            host.can_increment = can_increment;
            cx.notify();
        });
        draw(cx);
        let json = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let nodes: Vec<_> = tree["nodes"].as_object().unwrap().values().collect();
        let group = nodes
            .iter()
            .find(|node| node["aria"]["role"] == "Group")
            .unwrap();
        assert_eq!(group["aria"]["label"], name.unwrap_or(label));
        assert!(
            nodes
                .iter()
                .any(|node| node["aria"]["role"] == "Label" && node["aria"]["label"] == label),
            "visible caller label must be preserved: {json}"
        );
        let buttons: Vec<_> = nodes
            .iter()
            .filter(|node| node["aria"]["role"] == "Button")
            .collect();
        assert_eq!(buttons.len(), 2);
        for (label, _can_step) in [("Decrement", can_decrement), ("Increment", can_increment)] {
            let button = buttons
                .iter()
                .find(|button| button["aria"]["label"] == label)
                .unwrap();
            // Official gpui 0.3 does not yet expose aria_disabled on StatefulInteractiveElement;
            // keyboard/mouse/tab blocking for disabled steps is verified in the interaction test.
            assert_eq!(button["aria"]["role"], "Button");
        }
    }
}
