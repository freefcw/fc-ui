//! Accessibility semantics for a custom text-field shell.
//!
//! `Input` and `Textarea` apply these attributes themselves. A host that draws
//! its own chrome around [`InputState`](super::input_state::InputState) or
//! [`TextareaState`](super::textarea_state::TextareaState) uses
//! [`apply_field_semantics`] on the div returned by `wire_actions`, so the
//! shell does not have to re-derive role, masked value, or invalid state.

use gpui::prelude::FluentBuilder as _;
use gpui::{accesskit::Invalid, Div, Role, SharedString, Stateful, StatefulInteractiveElement};

/// AccessKit attributes for one text field shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSemantics {
    pub role: Role,
    pub label: Option<SharedString>,
    pub description: Option<SharedString>,
    pub value: SharedString,
    pub placeholder: SharedString,
    pub disabled: bool,
    pub required: bool,
    pub invalid: bool,
}

/// Attach [`FieldSemantics`] to a custom field container.
pub fn apply_field_semantics(el: Stateful<Div>, semantics: FieldSemantics) -> Stateful<Div> {
    let el = el
        .role(semantics.role)
        .aria_value(semantics.value)
        .aria_placeholder(semantics.placeholder)
        .aria_disabled(semantics.disabled)
        .aria_required(semantics.required)
        .when_some(semantics.label, |this, label| this.aria_label(label))
        .when_some(semantics.description, |this, description| {
            this.aria_description(description)
        });
    if semantics.invalid {
        el.aria_invalid(Invalid::True)
    } else {
        el
    }
}
