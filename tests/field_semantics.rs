use fc_ui::components::{
    input::{Input, InputState, InputType, ValidationError},
    input_state::{apply_field_semantics, input_field_semantics, wire_actions as wire_input},
    textarea::Textarea,
    textarea_state::{textarea_field_semantics, wire_actions as wire_textarea, TextareaState},
};
use gpui::{
    prelude::*, px, Context, Entity, Modifiers, SharedString, TestAppContext, VisualTestContext,
    Window,
};
use serde_json::Value;

struct InputShell {
    state: Entity<InputState>,
    custom: bool,
    password: bool,
    error: bool,
    label: Option<SharedString>,
}

impl Render for InputShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.custom {
            let state = self.state.read(cx);
            let semantics = input_field_semantics(
                state,
                self.label.as_deref(),
                self.error || state.validation_error().is_some(),
            );
            apply_field_semantics(wire_input(&self.state, window, cx), semantics)
                .w(px(320.0))
                .h(px(36.0))
                .child(self.state.clone())
                .into_any_element()
        } else {
            Input::new(&self.state)
                .w(px(320.0))
                .password(self.password)
                .error(self.error)
                .when_some(self.label.clone(), |input, label| input.aria_label(label))
                .into_any_element()
        }
    }
}

struct TextareaShell {
    state: Entity<TextareaState>,
    custom: bool,
    error: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
}

impl Render for TextareaShell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.custom {
            let state = self.state.read(cx);
            let semantics = textarea_field_semantics(
                state,
                self.label.clone(),
                self.description.clone(),
                self.error || state.validation_error.is_some(),
            );
            apply_field_semantics(wire_textarea(&self.state, window, cx), semantics)
                .w(px(320.0))
                .h(px(96.0))
                .child(self.state.clone())
                .into_any_element()
        } else {
            Textarea::new(&self.state)
                .w(px(320.0))
                .error(self.error)
                .when_some(self.label.clone(), |textarea, label| {
                    textarea.aria_label(label)
                })
                .when_some(self.description.clone(), |textarea, description| {
                    textarea.aria_description(description)
                })
                .into_any_element()
        }
    }
}

fn field_aria(cx: &mut VisualTestContext, role: &str) -> Value {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility should be active");
    let tree: Value = serde_json::from_str(&tree).unwrap();
    tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .find(|node| node["aria"]["role"] == role)
        .unwrap_or_else(|| panic!("missing {role} node"))["aria"]
        .clone()
}

#[gpui::test]
fn custom_input_shell_matches_official_semantics(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);
    for (disabled, required, host_error, stored_error) in [
        (false, false, false, false),
        (true, true, false, false),
        (false, true, true, false),
        (false, false, false, true),
    ] {
        let (host, cx) = cx.add_window_view(|_, cx| InputShell {
            state: cx.new(|cx| {
                let mut state = InputState::new(cx)
                    .value("hello 世界")
                    .placeholder("Enter a name")
                    .disabled(disabled)
                    .required(required);
                state.aria_label = Some("State label".into());
                state.aria_description = Some("State description".into());
                if stored_error {
                    state.validation_error = Some(ValidationError::custom("Host validation"));
                }
                state
            }),
            custom: false,
            password: false,
            error: host_error,
            label: Some("Host label".into()),
        });
        cx.simulate_accessibility_activation();
        let official = field_aria(cx, "TextInput");
        assert_eq!(official["label"], "Host label");
        assert_eq!(official["description"], "State description");
        assert_eq!(official["value"], "hello 世界");
        assert_eq!(official["placeholder"], "Enter a name");
        // Official gpui 0.3 does not yet expose aria_disabled / aria_required / aria_invalid;
        // verify FieldSemantics derives them accurately and official vs. custom shells stay identical.
        let derived = host.read_with(cx, |host, cx| {
            input_field_semantics(
                host.state.read(cx),
                Some("Host label"),
                host_error || stored_error,
            )
        });
        assert_eq!(derived.disabled, disabled);
        assert_eq!(derived.required, required);
        assert_eq!(derived.invalid, host_error || stored_error);

        host.update(cx, |host, cx| {
            host.custom = true;
            cx.notify();
        });
        assert_eq!(field_aria(cx, "TextInput"), official);

        host.update(cx, |host, cx| {
            host.error = false;
            host.state.update(cx, |state, cx| {
                state.validation_error = None;
                state.disabled = false;
                cx.notify();
            });
            cx.notify();
        });
        let cleared = host.read_with(cx, |host, cx| {
            input_field_semantics(host.state.read(cx), Some("Host label"), false)
        });
        assert!(!cleared.invalid);
        assert!(!cleared.disabled);
    }
}

#[gpui::test]
fn custom_textarea_shell_matches_official_semantics(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);
    for (disabled, required, host_error, stored_error) in [
        (false, false, false, false),
        (true, true, false, false),
        (false, true, true, false),
        (false, false, false, true),
    ] {
        let (host, cx) = cx.add_window_view(|_, cx| TextareaShell {
            state: cx.new(|cx| {
                let mut state = TextareaState::new(cx)
                    .value("hello\n世界")
                    .placeholder("Write a biography")
                    .disabled(disabled)
                    .required(required);
                if stored_error {
                    state.validation_error = Some(ValidationError::custom("Host validation"));
                }
                state
            }),
            custom: false,
            error: host_error,
            label: Some("Biography".into()),
            description: Some("Tell us about yourself".into()),
        });
        cx.simulate_accessibility_activation();
        let official = field_aria(cx, "MultilineTextInput");
        assert_eq!(official["label"], "Biography");
        assert_eq!(official["description"], "Tell us about yourself");
        assert_eq!(official["value"], "hello\n世界");
        assert_eq!(official["placeholder"], "Write a biography");
        let derived = host.read_with(cx, |host, cx| {
            textarea_field_semantics(
                host.state.read(cx),
                Some("Biography".into()),
                Some("Tell us about yourself".into()),
                host_error || stored_error,
            )
        });
        assert_eq!(derived.disabled, disabled);
        assert_eq!(derived.required, required);
        assert_eq!(derived.invalid, host_error || stored_error);

        host.update(cx, |host, cx| {
            host.custom = true;
            cx.notify();
        });
        assert_eq!(field_aria(cx, "MultilineTextInput"), official);

        host.update(cx, |host, cx| {
            host.error = false;
            host.label = None;
            host.description = None;
            host.state.update(cx, |state, cx| {
                state.validation_error = None;
                state.disabled = false;
                cx.notify();
            });
            cx.notify();
        });
        let cleared = field_aria(cx, "MultilineTextInput");
        assert!(cleared["label"].is_null());
        assert!(cleared["description"].is_null());
    }
}

#[gpui::test]
fn password_visibility_toggle_never_exposes_plaintext_semantics(cx: &mut TestAppContext) {
    cx.update(fc_ui::init);
    let (host, cx) = cx.add_window_view(|_, cx| InputShell {
        state: cx.new(|cx| {
            InputState::new(cx)
                .input_type(InputType::Password)
                .value("密钥🔑é")
        }),
        custom: false,
        password: true,
        error: false,
        label: Some("API token".into()),
    });
    cx.simulate_accessibility_activation();
    let initial = field_aria(cx, "PasswordInput");
    assert_eq!(initial["value"], "••••");

    for masked in [false, true, false] {
        let toggle = cx
            .debug_bounds("input-password-toggle")
            .expect("password visibility toggle");
        cx.simulate_click(toggle.center(), Modifiers::default());
        assert_eq!(field_aria(cx, "PasswordInput"), initial);
        host.read_with(cx, |host, cx| {
            let state = host.state.read(cx);
            assert_eq!(state.masked(), masked, "visual visibility still toggles");
            assert_eq!(
                state.content(),
                "密钥🔑é",
                "the editable value is unchanged"
            );
        });
    }

    host.update(cx, |host, cx| {
        host.custom = true;
        cx.notify();
    });
    assert_eq!(field_aria(cx, "PasswordInput"), initial);
}
