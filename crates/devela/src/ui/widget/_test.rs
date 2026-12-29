use super::*;
use crate::{UiAction, UiFrame, UiKey, UiRole};

#[test]
fn response_new_is_empty() {
    let id = crate::UiId::new(7);
    let response = UiResponse::new(id);

    assert_eq!(response.id(), id);
    assert!(response.is_empty());
    assert!(!response.is_activated());
}

#[test]
fn response_flags_mark_activation() {
    let response = UiResponse::new(crate::UiId::new(8)).focused().activate();

    assert!(response.is_focused());
    assert!(response.is_activated());
    assert!(!response.is_changed());
}

#[test]
fn button_emits_semantic_entry_and_text() {
    let frame = UiFrame::new();
    let button = UiButton::new(UiKey::new(9), "Save").with_description("Save the current document");
    let id = frame.id(button.key());

    let entry = button.entry(id);
    let text = button.text(id);

    assert_eq!(entry.id(), id);
    assert_eq!(entry.role(), UiRole::Button);
    assert!(entry.actions().has(UiAction::Activate.to_set()));

    assert_eq!(text.id(), id);
    assert_eq!(text.label(), Some("Save"));
    assert_eq!(text.description(), Some("Save the current document"));
}

const OPTIONS: [&str; 4] = ["a", "b", "c", "d"];
const CHOICE: UiChoice<'_> = UiChoice::new(UiKey::new(3), "Letter", &OPTIONS, 3);

#[test]
fn choice_skips_disabled_options() {
    let choice = const { CHOICE.with_enabled(0, false).with_enabled(2, false) };
    assert_eq!((choice.index(), choice.value()), (3, "d"));
    assert_eq!((choice.next().value(), choice.next().next().value()), ("b", "d"));
    assert_eq!((choice.prev().value(), choice.prev().prev().value()), ("b", "d"));
    assert_eq!([0, 1, 2, 3, 4].map(|i| choice.is_enabled(i)), [false, true, false, true, false]);
    assert_eq!(choice.with_enabled(0, true).next().value(), "a");

    // the chosen one can be disabled, until it changes
    let choice = CHOICE.with_enabled(3, false);
    assert_eq!((choice.value(), choice.next().value()), ("d", "a"));
    assert_eq!(choice.next().prev().value(), "c");
    // without any other it doesn't change
    let choice = UiChoice::new(UiKey::ROOT, "", &["a", "b"], 0).with_enabled(1, false);
    assert_eq!((choice.next(), choice.prev()), (choice, choice));
}
#[test]
fn choice_limits() {
    assert_eq!(CHOICE.with_index(9).value(), "d");
    assert_eq!((CHOICE.position("c"), CHOICE.position("e")), (Some(2), None));
    let none = UiChoice::new(UiKey::ROOT, "", &[], 5);
    assert_eq!((none.value(), none.next(), none.prev()), ("", none, none));
    // only the first ones can be disabled
    let many = UiChoice::new(UiKey::ROOT, "", &["x"; 40], 31);
    let some = many.with_enabled(32, false).with_enabled(usize::MAX, false);
    assert_eq!((some, some.next().index()), (many, 32));
    let last = many.with_enabled(31, false).with_index(32);
    assert_eq!((last.prev().index(), last.with_index(39).next().index()), (30, 0));
}
#[test]
fn choice_emits_semantic_entry_and_text() {
    let id = UiFrame::new().id(CHOICE.key());
    let entry = CHOICE.entry(id);
    assert_eq!((entry.id(), entry.role()), (id, UiRole::Radio));
    for action in [UiAction::Increment, UiAction::Decrement] {
        assert!(entry.actions().has(action.to_set()));
    }
    assert_eq!(CHOICE.text(id).label(), Some("Letter"));
}
