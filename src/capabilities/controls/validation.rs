//! Shared validation machinery for text-entry controls (`Input`, `Textarea`).
//!
//! Both `InputState` and `TextareaState` build on these primitives so that
//! validation rules, error reporting, and the footer row (error/success/
//! helper text plus character count) exist exactly once.

use gpui::{prelude::FluentBuilder as _, *};
use std::sync::Arc;

use crate::capabilities::foundation::theme::ThemeTokens;
use crate::capabilities::layout::HStack;

pub type ValidationCallback = Arc<dyn Fn(&str) -> Result<(), ValidationError>>;
pub type TextTransformer = Arc<dyn Fn(&str) -> String>;

/// Stable reason a built-in validation rule failed.
///
/// Hosts localize from this code. [`ValidationError::message`] stays the
/// English sentence the control footer already shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationCode {
    /// Required field was empty or whitespace.
    Required,
    /// Value is shorter than `min_length`.
    MinLength,
    /// Value is longer than `max_length`.
    MaxLength,
    /// Numeric value is below `min_value`.
    MinValue,
    /// Numeric value is above `max_value`.
    MaxValue,
    /// Value failed the configured regular expression.
    Pattern,
    /// The configured regular expression itself did not compile.
    InvalidPattern,
    /// A typed input (email, url, number, phone, date, time, card) was malformed.
    Format,
    /// A caller-supplied validator rejected the value.
    Custom,
}

/// Validation result with a stable code and an English message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub code: ValidationCode,
    pub message: SharedString,
    pub field_name: Option<SharedString>,
}

impl ValidationError {
    pub fn new(
        code: ValidationCode,
        message: impl Into<SharedString>,
        field_name: Option<SharedString>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            field_name,
        }
    }

    /// Caller-supplied validator failure. The message is already the text to show.
    pub fn custom(message: impl Into<SharedString>) -> Self {
        Self::new(ValidationCode::Custom, message, None)
    }

    pub fn with_field_name(mut self, field_name: impl Into<SharedString>) -> Self {
        self.field_name = Some(field_name.into());
        self
    }
}

/// Input validation rules
#[derive(Clone, Default)]
pub struct ValidationRules {
    /// Minimum length requirement
    pub min_length: Option<usize>,
    /// Maximum length requirement
    pub max_length: Option<usize>,
    /// For number inputs: minimum value
    pub min_value: Option<f64>,
    /// For number inputs: maximum value
    pub max_value: Option<f64>,
    /// Regex pattern to match
    pub pattern: Option<String>,
    /// Custom validation function
    pub custom_validator: Option<ValidationCallback>,
    /// Custom filter function for input
    pub custom_filter: Option<TextTransformer>,
    /// Custom formatter function for display
    pub custom_formatter: Option<TextTransformer>,
    /// Whether the field is required
    pub required: bool,
}

/// Text constraints accepted by multiline controls. Numeric bounds and input
/// filters/formatters belong to `Input` and are deliberately absent here.
#[derive(Clone, Default)]
pub struct TextValidationRules {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<String>,
    pub custom_validator: Option<ValidationCallback>,
    pub required: bool,
}

impl std::fmt::Debug for TextValidationRules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextValidationRules")
            .field("min_length", &self.min_length)
            .field("max_length", &self.max_length)
            .field("pattern", &self.pattern)
            .field("custom_validator", &self.custom_validator.is_some())
            .field("required", &self.required)
            .finish()
    }
}

/// Legacy-to-text projection. Numeric bounds and transformations are ignored;
/// converting a rule never adds filtering or formatting to a textarea.
impl From<ValidationRules> for TextValidationRules {
    fn from(rules: ValidationRules) -> Self {
        Self {
            min_length: rules.min_length,
            max_length: rules.max_length,
            pattern: rules.pattern,
            custom_validator: rules.custom_validator,
            required: rules.required,
        }
    }
}

impl From<&ValidationRules> for TextValidationRules {
    fn from(rules: &ValidationRules) -> Self {
        Self {
            min_length: rules.min_length,
            max_length: rules.max_length,
            pattern: rules.pattern.clone(),
            custom_validator: rules.custom_validator.clone(),
            required: rules.required,
        }
    }
}

impl From<TextValidationRules> for ValidationRules {
    fn from(rules: TextValidationRules) -> Self {
        Self {
            min_length: rules.min_length,
            max_length: rules.max_length,
            pattern: rules.pattern,
            custom_validator: rules.custom_validator,
            required: rules.required,
            ..Self::default()
        }
    }
}

/// Borrowed view used during editing and validation, so legacy public state
/// fields remain live without cloning regex strings or validator callbacks.
#[derive(Clone, Copy)]
pub(crate) struct TextConstraints<'a> {
    pub min_length: Option<usize>,
    pub max_length: Option<usize>,
    pub pattern: Option<&'a str>,
    pub custom_validator: Option<&'a ValidationCallback>,
    pub required: bool,
}

impl<'a> From<&'a ValidationRules> for TextConstraints<'a> {
    fn from(rules: &'a ValidationRules) -> Self {
        Self {
            min_length: rules.min_length,
            max_length: rules.max_length,
            pattern: rules.pattern.as_deref(),
            custom_validator: rules.custom_validator.as_ref(),
            required: rules.required,
        }
    }
}

impl TextConstraints<'_> {
    pub(crate) fn has_rules(self) -> bool {
        self.required
            || self.min_length.is_some()
            || self.max_length.is_some()
            || self.pattern.is_some()
            || self.custom_validator.is_some()
    }
}

impl std::fmt::Debug for ValidationRules {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValidationRules")
            .field("min_length", &self.min_length)
            .field("max_length", &self.max_length)
            .field("min_value", &self.min_value)
            .field("max_value", &self.max_value)
            .field("pattern", &self.pattern)
            .field("custom_validator", &self.custom_validator.is_some())
            .field("custom_filter", &self.custom_filter.is_some())
            .field("custom_formatter", &self.custom_formatter.is_some())
            .field("required", &self.required)
            .finish()
    }
}

impl ValidationRules {
    /// Validator closures compare by presence only: builders wrap them in a
    /// fresh `Arc` every render, so pointer identity would report a change on
    /// every frame and silently revalidate outside the blur/change policy.
    pub(crate) fn same_validation_as(&self, other: &Self) -> bool {
        self.required == other.required
            && self.min_length == other.min_length
            && self.max_length == other.max_length
            && self.min_value == other.min_value
            && self.max_value == other.max_value
            && self.pattern == other.pattern
            && self.custom_validator.is_some() == other.custom_validator.is_some()
    }
}

/// Empty-value gate shared by text-entry states.
///
/// Returns `Some(result)` when validation is already decided by the value
/// being empty: `Err` when the field is required, `Ok` when it is not (the
/// remaining constraints are skipped for optional empty values). Returns
/// `None` when the value is non-empty and constraint checks should continue.
pub(crate) fn check_required_empty(
    required: bool,
    value: &str,
    field_name: Option<SharedString>,
) -> Option<Result<(), ValidationError>> {
    if required && value.trim().is_empty() {
        return Some(Err(ValidationError::new(
            ValidationCode::Required,
            "This field is required",
            field_name,
        )));
    }
    if !required && value.trim().is_empty() {
        return Some(Ok(()));
    }
    None
}

/// Length, pattern, and custom-validator checks shared by text-entry states.
///
/// Assumes the empty-value gate has already run (see [`check_required_empty`]).
pub(crate) fn check_constraints(
    rules: &ValidationRules,
    value: &str,
    field_name: Option<SharedString>,
) -> Result<(), ValidationError> {
    check_text_constraints(rules.into(), value, field_name)
}

pub(crate) fn check_text_constraints(
    rules: TextConstraints<'_>,
    value: &str,
    field_name: Option<SharedString>,
) -> Result<(), ValidationError> {
    if let Some(min_length) = rules.min_length {
        if value.chars().count() < min_length {
            return Err(ValidationError::new(
                ValidationCode::MinLength,
                format!("Must be at least {} characters", min_length),
                field_name,
            ));
        }
    }

    if let Some(max_length) = rules.max_length {
        if value.chars().count() > max_length {
            return Err(ValidationError::new(
                ValidationCode::MaxLength,
                format!("Must be no more than {} characters", max_length),
                field_name,
            ));
        }
    }

    if let Some(pattern) = rules.pattern {
        match regex::Regex::new(pattern) {
            Ok(regex) if !regex.is_match(value) => {
                return Err(ValidationError::new(
                    ValidationCode::Pattern,
                    "Value does not match the required pattern",
                    field_name,
                ));
            }
            Err(_) => {
                return Err(ValidationError::new(
                    ValidationCode::InvalidPattern,
                    "Invalid validation pattern",
                    field_name,
                ));
            }
            Ok(_) => {}
        }
    }

    if let Some(validator) = rules.custom_validator {
        validator(value)?;
    }

    Ok(())
}

/// Character-count display state for [`validation_footer`].
pub(crate) struct CharacterCount {
    /// Committed characters (excludes in-flight IME composition).
    pub committed: usize,
    /// In-flight IME composition characters (0 when not composing).
    pub composing: usize,
    /// Configured maximum, if any.
    pub max: Option<usize>,
}

/// Format the character counter for text-entry footers.
///
/// Returns the counter text and whether it should render in the destructive
/// color. While an IME composition is in flight, its characters are shown
/// separately (`12+3/140`) because they are not committed yet; an impending
/// overflow already turns the counter red so the user sees the composition
/// will not fit before committing it.
pub(crate) fn format_character_count(
    committed: usize,
    composing: usize,
    max: Option<usize>,
) -> (String, bool) {
    let mut text = committed.to_string();
    if composing > 0 {
        text.push('+');
        text.push_str(&composing.to_string());
    }
    if let Some(max) = max {
        text.push('/');
        text.push_str(&max.to_string());
    }
    let over = max.is_some_and(|max| committed >= max || committed + composing > max);
    (text, over)
}

/// Message slot of [`validation_footer`]: at most one of error, success, or
/// helper text is shown, in this priority order.
pub(crate) enum FooterMessage<'a> {
    Error(&'a ValidationError),
    Success(&'a SharedString),
    Helper(&'a SharedString),
    /// Render an empty message slot (keeps layout height stable).
    Blank,
}

/// Footer row shared by `Input` and `Textarea`: error/success/helper text on
/// the left, optional character count on the right.
///
/// The counter turns destructive when the committed text reaches `max`, and
/// while composing also when the in-flight composition would overflow. Pass
/// `None` to hide the counter.
pub(crate) fn validation_footer(
    tokens: &ThemeTokens,
    message: FooterMessage,
    character_count: Option<CharacterCount>,
) -> impl IntoElement {
    let message_element = match message {
        FooterMessage::Error(error) => div()
            .text_color(tokens.destructive)
            .child(error.message.clone()),
        FooterMessage::Success(success) => div().text_color(tokens.primary).child(success.clone()),
        FooterMessage::Helper(helper) => div()
            .text_color(tokens.muted_foreground)
            .child(helper.clone()),
        FooterMessage::Blank => div(),
    };

    HStack::new()
        .w_full()
        .px(px(2.0))
        .child(
            div()
                .flex_1()
                .text_size(tokens.text_xs)
                .font_family(tokens.font_family.clone())
                .child(message_element),
        )
        .when_some(character_count, |h, count| {
            let (text, over) = format_character_count(count.committed, count.composing, count.max);
            h.child(
                div()
                    .text_size(tokens.text_xs)
                    .font_family(tokens.font_family.clone())
                    .text_color(if over {
                        tokens.destructive
                    } else {
                        tokens.muted_foreground
                    })
                    .child(text),
            )
        })
}

#[cfg(test)]
mod tests {
    // Precise imports instead of `super::*`: the parent module glob-imports
    // gpui, whose `test` attribute would clash with the built-in `#[test]`.
    use super::{
        check_constraints, check_required_empty, format_character_count, CharacterCount,
        TextValidationRules, ValidationCode, ValidationError, ValidationRules,
    };
    use std::sync::Arc;

    #[test]
    fn error_constructors_preserve_codes_messages_and_field_names() {
        for code in [
            ValidationCode::Required,
            ValidationCode::MinLength,
            ValidationCode::MaxLength,
            ValidationCode::MinValue,
            ValidationCode::MaxValue,
            ValidationCode::Pattern,
            ValidationCode::InvalidPattern,
            ValidationCode::Format,
            ValidationCode::Custom,
        ] {
            for field_name in [None, Some("Billing address".into())] {
                let error = ValidationError::new(code, "Original message", field_name.clone());
                assert_eq!(error.code, code);
                assert_eq!(error.message.as_ref(), "Original message");
                assert_eq!(error.field_name, field_name);

                let renamed = error.with_field_name("Shipping address");
                assert_eq!(renamed.code, code);
                assert_eq!(renamed.message.as_ref(), "Original message");
                assert_eq!(renamed.field_name.as_deref(), Some("Shipping address"));
            }
        }

        let custom = ValidationError::custom(String::from("Rejected by host"));
        assert_eq!(custom.code, ValidationCode::Custom);
        assert_eq!(custom.message.as_ref(), "Rejected by host");
        assert_eq!(custom.field_name, None);
        assert_eq!(
            custom.with_field_name("Account"),
            ValidationError::new(
                ValidationCode::Custom,
                "Rejected by host",
                Some("Account".into())
            )
        );
    }

    #[test]
    fn legacy_text_projection_preserves_constraints_and_drops_input_only_options() {
        let legacy = ValidationRules {
            min_length: Some(2),
            max_length: Some(4),
            min_value: Some(100.0),
            max_value: Some(200.0),
            pattern: Some("^[a-z]+$".into()),
            custom_validator: Some(Arc::new(|value| {
                if value == "bad" {
                    Err(ValidationError::custom("bad value"))
                } else {
                    Ok(())
                }
            })),
            custom_filter: Some(Arc::new(|_| panic!("text projection must ignore filters"))),
            custom_formatter: Some(Arc::new(|_| {
                panic!("text projection must ignore formatters")
            })),
            required: true,
        };
        let projected = ValidationRules::from(TextValidationRules::from(&legacy));
        assert!(projected.required);
        assert_eq!(projected.min_value, None);
        assert_eq!(projected.max_value, None);
        assert!(projected.custom_filter.is_none());
        assert!(projected.custom_formatter.is_none());
        assert!(check_constraints(&projected, "ok", None).is_ok());
        assert!(check_constraints(&projected, "a", None).is_err());
        assert!(check_constraints(&projected, "123", None).is_err());
        assert!(check_constraints(&projected, "bad", None).is_err());
    }

    #[test]
    fn required_empty_fails() {
        let result = check_required_empty(true, "  ", None);
        let Some(Err(error)) = result else {
            panic!("expected required error");
        };
        assert_eq!(error.code, ValidationCode::Required);
        assert_eq!(error.message.as_ref(), "This field is required");
    }

    #[test]
    fn optional_empty_passes_without_constraint_checks() {
        let rules = ValidationRules {
            min_length: Some(3),
            ..Default::default()
        };
        assert!(matches!(
            check_required_empty(false, "", None),
            Some(Ok(()))
        ));
        // The gate decides empty values; constraints never run for them.
        assert!(check_required_empty(rules.required, "", None).is_some());
    }

    #[test]
    fn constraints_enforce_lengths() {
        let rules = ValidationRules {
            min_length: Some(2),
            max_length: Some(4),
            ..Default::default()
        };
        assert_eq!(
            check_constraints(&rules, "a", None).unwrap_err().code,
            ValidationCode::MinLength
        );
        assert_eq!(
            check_constraints(&rules, "abcde", None).unwrap_err().code,
            ValidationCode::MaxLength
        );
        assert!(check_constraints(&rules, "abc", None).is_ok());
    }

    #[test]
    fn constraints_count_chars_not_bytes() {
        let rules = ValidationRules {
            max_length: Some(2),
            ..Default::default()
        };
        assert!(check_constraints(&rules, "你好", None).is_ok());
        assert!(check_constraints(&rules, "你好呀", None).is_err());
    }

    #[test]
    fn constraints_apply_pattern_and_custom_validator() {
        let rules = ValidationRules {
            pattern: Some(r"^\d+$".to_string()),
            ..Default::default()
        };
        assert!(check_constraints(&rules, "123", None).is_ok());
        assert!(check_constraints(&rules, "12a", None).is_err());

        let rules = ValidationRules {
            custom_validator: Some(Arc::new(|value| {
                if value.contains('x') {
                    Ok(())
                } else {
                    Err(ValidationError::custom("needs x"))
                }
            })),
            ..Default::default()
        };
        assert!(check_constraints(&rules, "oxo", None).is_ok());
        assert!(check_constraints(&rules, "ooo", None).is_err());
    }

    #[test]
    fn character_count_formats_plain_and_max() {
        assert_eq!(
            format_character_count(12, 0, None),
            ("12".to_string(), false)
        );
        assert_eq!(
            format_character_count(12, 0, Some(140)),
            ("12/140".to_string(), false)
        );
    }

    #[test]
    fn character_count_shows_composition_separately() {
        assert_eq!(
            format_character_count(12, 3, Some(140)),
            ("12+3/140".to_string(), false)
        );
    }

    #[test]
    fn character_count_flags_full_and_impending_overflow() {
        // Committed text reached the limit.
        assert_eq!(
            format_character_count(140, 0, Some(140)),
            ("140/140".to_string(), true)
        );
        // Composition has not committed yet but would not fit.
        assert_eq!(
            format_character_count(138, 5, Some(140)),
            ("138+5/140".to_string(), true)
        );
        // Composition fits exactly: no warning.
        assert_eq!(
            format_character_count(138, 2, Some(140)),
            ("138+2/140".to_string(), false)
        );
        // Without a limit there is nothing to overflow.
        assert_eq!(
            format_character_count(10, 50, None),
            ("10+50".to_string(), false)
        );
    }

    #[test]
    fn character_count_struct_is_what_footer_consumes() {
        let count = CharacterCount {
            committed: 3,
            composing: 2,
            max: Some(4),
        };
        let (_, over) = format_character_count(count.committed, count.composing, count.max);
        assert!(over);
    }
}
