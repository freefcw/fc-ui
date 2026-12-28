use fc_ui::components::{
    input_state::{
        InputEvent, InputState, InputType, ValidationCode, ValidationError, ValidationRules,
    },
    textarea_state::{TextareaEvent, TextareaState},
};
use gpui::TestApp;
use gpui::{div, AppContext as _, Context, IntoElement, Render, Window};
use std::{cell::RefCell, rc::Rc, sync::Arc};

struct ValidationCase {
    name: &'static str,
    value: &'static str,
    rules: ValidationRules,
    code: ValidationCode,
    message: &'static str,
    // Custom errors retain the validator's field, rather than inheriting the host's label.
    custom_field: Option<&'static str>,
}

fn text_cases() -> Vec<ValidationCase> {
    vec![
        ValidationCase {
            name: "required whitespace",
            value: " \n\t",
            rules: ValidationRules {
                required: true,
                ..Default::default()
            },
            code: ValidationCode::Required,
            message: "This field is required",
            custom_field: None,
        },
        ValidationCase {
            name: "minimum character count",
            value: "你",
            rules: ValidationRules {
                min_length: Some(2),
                ..Default::default()
            },
            code: ValidationCode::MinLength,
            message: "Must be at least 2 characters",
            custom_field: None,
        },
        ValidationCase {
            name: "maximum character count",
            value: "你好呀",
            rules: ValidationRules {
                max_length: Some(2),
                ..Default::default()
            },
            code: ValidationCode::MaxLength,
            message: "Must be no more than 2 characters",
            custom_field: None,
        },
        ValidationCase {
            name: "pattern mismatch",
            value: "12a",
            rules: ValidationRules {
                pattern: Some(r"^\d+$".into()),
                ..Default::default()
            },
            code: ValidationCode::Pattern,
            message: "Value does not match the required pattern",
            custom_field: None,
        },
        ValidationCase {
            name: "invalid pattern configuration",
            value: "123",
            rules: ValidationRules {
                pattern: Some("[".into()),
                ..Default::default()
            },
            code: ValidationCode::InvalidPattern,
            message: "Invalid validation pattern",
            custom_field: None,
        },
        ValidationCase {
            name: "custom without field",
            value: "rejected",
            rules: ValidationRules {
                custom_validator: Some(Arc::new(|_| {
                    Err(ValidationError::custom("Rejected by host"))
                })),
                ..Default::default()
            },
            code: ValidationCode::Custom,
            message: "Rejected by host",
            custom_field: None,
        },
        ValidationCase {
            name: "custom with its own field",
            value: "rejected",
            rules: ValidationRules {
                custom_validator: Some(Arc::new(|_| {
                    Err(ValidationError::custom("Rejected by host").with_field_name("Host field"))
                })),
                ..Default::default()
            },
            code: ValidationCode::Custom,
            message: "Rejected by host",
            custom_field: Some("Host field"),
        },
    ]
}

fn assert_input_case(app: &mut TestApp, input_type: InputType, case: &ValidationCase) {
    for label in [None, Some("Input field")] {
        let state = app.update(|cx| {
            cx.new(|cx| {
                let mut state = InputState::new(cx)
                    .input_type(input_type)
                    .validation_rules(case.rules.clone())
                    // Raw initialization deliberately bypasses filtering/truncation so invalid
                    // persisted values exercise validation, not the editing policy.
                    .value(case.value);
                state.aria_label = label.map(Into::into);
                state
            })
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let recorded = events.clone();
        let _subscription = app.update(|cx| {
            cx.subscribe(&state, move |state, event: &InputEvent, cx| {
                if let InputEvent::Validate(result) = event {
                    assert_eq!(state.read(cx).validation_error(), result.as_ref().err());
                    recorded.borrow_mut().push(result.clone());
                }
            })
        });
        let field_name = if case.code == ValidationCode::Custom {
            case.custom_field
        } else {
            label
        };
        let expected = Err(ValidationError::new(
            case.code,
            case.message,
            field_name.map(Into::into),
        ));
        let result = app.update(|cx| state.update(cx, |state, cx| state.validate(cx)));
        assert_eq!(
            result, expected,
            "{} ({input_type:?}, {label:?})",
            case.name
        );
        app.read(|cx| assert_eq!(state.read(cx).validation_error(), expected.as_ref().err()));
        assert_eq!(*events.borrow(), vec![expected], "{}", case.name);
    }
}

#[gpui::test]
fn input_text_rules_preserve_codes_messages_fields_and_validate_events() {
    let mut app = TestApp::new();
    for case in text_cases() {
        assert_input_case(&mut app, InputType::Text, &case);
    }
}

#[gpui::test]
fn textarea_text_rules_preserve_codes_messages_fields_and_validate_events() {
    let mut app = TestApp::new();
    for case in text_cases() {
        let state = app.update(|cx| {
            cx.new(|cx| {
                TextareaState::new(cx)
                    .validation_rules(case.rules)
                    .value(case.value)
            })
        });
        let events = Rc::new(RefCell::new(Vec::new()));
        let recorded = events.clone();
        let _subscription = app.update(|cx| {
            cx.subscribe(&state, move |state, event: &TextareaEvent, cx| {
                if let TextareaEvent::Validate(result) = event {
                    assert_eq!(
                        state.read(cx).validation_error.as_ref(),
                        result.as_ref().err()
                    );
                    recorded.borrow_mut().push(result.clone());
                }
            })
        });
        // Textarea has no field label; only a custom validator supplies a field name.
        let expected = Err(ValidationError::new(
            case.code,
            case.message,
            case.custom_field.map(Into::into),
        ));
        let result = app.update(|cx| state.update(cx, |state, cx| state.validate(cx)));
        assert_eq!(result, expected, "{}", case.name);
        app.read(|cx| {
            assert_eq!(
                state.read(cx).validation_error.as_ref(),
                expected.as_ref().err()
            )
        });
        assert_eq!(*events.borrow(), vec![expected], "{}", case.name);
    }
}

#[gpui::test]
fn input_typed_format_errors_preserve_exact_english_messages() {
    let mut app = TestApp::new();
    for (input_type, value, message) in [
        (
            InputType::Number,
            "not-a-number",
            "Please enter a valid number",
        ),
        (
            InputType::Email,
            "person@",
            "Please enter a valid email address",
        ),
        (
            InputType::Url,
            "example.com",
            "URL must start with http:// or https://",
        ),
        (
            InputType::Tel,
            "123",
            "Phone number must be at least 10 digits",
        ),
        (
            InputType::Date,
            "2026-01-02",
            "Date must be in MM/DD/YYYY format",
        ),
        (InputType::Date, "13/02/2026", "Invalid month"),
        (InputType::Date, "01/32/2026", "Invalid day"),
        (InputType::Date, "02/31/2026", "Invalid day"),
        (InputType::Date, "04/31/2026", "Invalid day"),
        (InputType::Date, "02/29/2026", "Invalid day"),
        (InputType::Date, "02/29/1900", "Invalid day"),
        (InputType::Date, "01/02/1899", "Invalid year"),
        (InputType::Time, "1234", "Time must be in HH:MM format"),
        (InputType::Time, "24:00", "Invalid hours (0-23)"),
        (InputType::Time, "12:60", "Invalid minutes (0-59)"),
        (InputType::CreditCard, "123", "Invalid credit card number"),
        (
            InputType::CreditCard,
            "41111111111111111111",
            "Invalid credit card number",
        ),
        (
            InputType::CreditCard,
            "4111111111111112",
            "Invalid credit card number",
        ),
    ] {
        assert_input_case(
            &mut app,
            input_type,
            &ValidationCase {
                name: value,
                value,
                rules: ValidationRules::default(),
                code: ValidationCode::Format,
                message,
                custom_field: None,
            },
        );
    }
}

#[gpui::test]
fn input_date_accepts_real_calendar_days() {
    let mut app = TestApp::new();
    for value in ["01/31/2026", "04/30/2026", "02/29/2024", "02/29/2000"] {
        let state = app
            .update(|cx| cx.new(|cx| InputState::new(cx).input_type(InputType::Date).value(value)));
        app.update(|cx| {
            assert_eq!(
                state.update(cx, |state, cx| state.validate(cx)),
                Ok(()),
                "{value}"
            );
        });
    }
}

#[gpui::test]
fn input_numeric_bounds_have_distinct_codes_and_preserve_messages() {
    let mut app = TestApp::new();
    let rules = ValidationRules {
        min_value: Some(-1.5),
        max_value: Some(2.5),
        ..Default::default()
    };
    for (value, code, message) in [
        ("-2", ValidationCode::MinValue, "Must be at least -1.5"),
        ("3", ValidationCode::MaxValue, "Must be no more than 2.5"),
    ] {
        assert_input_case(
            &mut app,
            InputType::Number,
            &ValidationCase {
                name: value,
                value,
                rules: rules.clone(),
                code,
                message,
                custom_field: None,
            },
        );
    }
    for value in ["-1.5", "0", "2.5"] {
        let state = app.update(|cx| {
            cx.new(|cx| {
                InputState::new(cx)
                    .input_type(InputType::Number)
                    .validation_rules(rules.clone())
                    .value(value)
            })
        });
        assert_eq!(
            app.update(|cx| state.update(cx, |state, cx| state.validate(cx))),
            Ok(())
        );
        app.read(|cx| assert_eq!(state.read(cx).validation_error(), None));
    }
}

struct EmptyView;

impl Render for EmptyView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui::test]
fn correcting_or_clearing_fields_emits_success_and_removes_stored_errors() {
    let mut app = TestApp::new();
    let mut window = app.open_window(|_, _| EmptyView);
    for corrected in ["valid", ""] {
        let input = app.update(|cx| cx.new(|cx| InputState::new(cx).min_length(2).value("x")));
        let textarea =
            app.update(|cx| cx.new(|cx| TextareaState::new(cx).min_length(2).value("x")));
        let input_events = Rc::new(RefCell::new(Vec::new()));
        let textarea_events = Rc::new(RefCell::new(Vec::new()));
        let recorded = input_events.clone();
        let _input_subscription = app.update(|cx| {
            cx.subscribe(&input, move |state, event: &InputEvent, cx| {
                if let InputEvent::Validate(result) = event {
                    assert_eq!(state.read(cx).validation_error(), result.as_ref().err());
                    recorded.borrow_mut().push(result.clone());
                }
            })
        });
        let recorded = textarea_events.clone();
        let _textarea_subscription = app.update(|cx| {
            cx.subscribe(&textarea, move |state, event: &TextareaEvent, cx| {
                if let TextareaEvent::Validate(result) = event {
                    assert_eq!(
                        state.read(cx).validation_error.as_ref(),
                        result.as_ref().err()
                    );
                    recorded.borrow_mut().push(result.clone());
                }
            })
        });
        let failure = Err(ValidationError::new(
            ValidationCode::MinLength,
            "Must be at least 2 characters",
            None,
        ));
        app.update(|cx| {
            assert_eq!(input.update(cx, |state, cx| state.validate(cx)), failure);
            assert_eq!(textarea.update(cx, |state, cx| state.validate(cx)), failure);
        });
        window.update(|_, window, cx| {
            input.update(cx, |state, cx| {
                state.set_value(corrected, window, cx);
                assert_eq!(state.validate(cx), Ok(()));
                assert_eq!(state.validation_error(), None);
            });
            textarea.update(cx, |state, cx| {
                state.set_value(corrected, window, cx);
                assert_eq!(state.validate(cx), Ok(()));
                assert_eq!(state.validation_error, None);
            });
        });
        assert_eq!(*input_events.borrow(), vec![failure.clone(), Ok(())]);
        assert_eq!(*textarea_events.borrow(), vec![failure, Ok(())]);
    }
}
