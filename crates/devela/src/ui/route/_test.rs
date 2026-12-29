use super::*;
use crate::UiId;

#[test]
fn hot_state_can_be_empty_or_set() {
    let id = UiId::new(7);
    let hot = RouteHot::NONE;
    assert!(hot.is_none());
    assert!(!hot.is(id));
    let hot = RouteHot::some(id);
    assert!(hot.is_some());
    assert!(hot.is(id));
}
#[test]
fn active_focus_and_capture_store_identity() {
    let id = UiId::new(9);
    assert_eq!(RouteActive::some(id).id(), Some(id));
    assert_eq!(RouteFocus::some(id).id(), Some(id));
    assert_eq!(RouteCapture::some(id).id(), Some(id));
}

/* RouteList */

const IDS: [UiId; 8] = {
    let mut ids = [UiId::new(0); 8];
    crate::whilst! { i in 0..8; { ids[i] = UiId::new(i as u64 + 1); }}
    ids
};
/// Returns the position of the focused row, and of the first visible one.
fn at(list: RouteList) -> (Option<usize>, usize) {
    (list.position(&IDS), list.first())
}

#[test]
fn list_focus_scrolls_only_as_needed() {
    let mut list = RouteList::new();
    // the first step only shows where it is
    list.move_focus(&IDS, 1, 3);
    assert_eq!(at(list), (Some(0), 0));
    list.move_focus(&IDS, 10, 3);
    assert_eq!(at(list), (Some(7), 5));
    list.move_focus(&IDS, -2, 3);
    assert_eq!(at(list), (Some(5), 5));
    list.move_focus(&IDS, -1, 3);
    assert_eq!(at(list), (Some(4), 4));
    list.set_focus(&IDS, 6, 3);
    assert_eq!(at(list), (Some(6), 4));
    // a taller view doesn't leave empty rows at the end
    assert_eq!(list.visible(8, 7), 1..8);
    list.set_focus(&IDS, 6, 7);
    assert_eq!(at(list), (Some(6), 1));
    // a row that isn't there
    list.set_focus(&IDS, 8, 7);
    assert_eq!(at(list), (Some(6), 1));
}
#[test]
fn list_focus_cycles() {
    let mut list = RouteList::new();
    list.set_focus(&IDS, 0, 3);
    for (step, expected) in
        [(-1, (7, 5)), (1, (0, 0)), (-9, (7, 5)), (17, (0, 0)), (4, (4, 2)), (isize::MIN, (4, 2))]
    {
        list.cycle_focus(&IDS, step, 3);
        assert_eq!(at(list), (Some(expected.0), expected.1), "{step}");
    }
}
#[test]
fn list_scroll_leaves_the_focus() {
    let mut list = RouteList::new();
    list.set_focus(&IDS, 0, 3);
    list.scroll(8, 4, 3);
    assert_eq!(at(list), (Some(0), 4));
    list.scroll(8, isize::MAX, 3);
    assert_eq!(at(list), (Some(0), 5));
    // moving the focus comes back to it
    list.move_focus(&IDS, 1, 3);
    assert_eq!(at(list), (Some(1), 1));
    list.scroll(2, 1, 3);
    assert_eq!(list.first(), 0);
    list.clear_focus();
    assert_eq!(at(list), (None, 0));
    // it can start anywhere, limited when it's used
    list.set_first(7);
    assert_eq!((list.first(), list.visible(8, 3)), (7, 5..8));
    list.move_focus(&IDS, 1, 3);
    assert_eq!(at(list), (Some(5), 5));
}
#[test]
fn list_focus_is_an_identity() {
    let mut list = RouteList::new();
    list.set_focus(&IDS, 3, 3);
    let fewer = [IDS[0], IDS[3], IDS[5]];
    assert_eq!(list.position(&fewer), Some(1));
    list.move_focus(&fewer, 1, 3);
    assert_eq!(at(list), (Some(5), 0));
    // when it isn't there it starts again from the first visible one
    assert_eq!(list.position(&IDS[..3]), None);
    list.cycle_focus(&IDS[..3], 1, 3);
    assert_eq!(at(list), (Some(0), 0));
}
#[test]
fn list_without_rows_or_room() {
    let mut list = RouteList::new();
    list.move_focus(&[], 1, 3);
    list.cycle_focus(&[], 1, 3);
    list.scroll(0, 5, 3);
    assert_eq!((list, list.visible(0, 3)), (RouteList::new(), 0..0));
    list.move_focus(&IDS, 0, 0);
    list.move_focus(&IDS, 5, 0);
    assert_eq!((list.position(&IDS), list.visible(8, 0).len()), (Some(5), 0));
}
#[test]
fn list_view_around_a_row() {
    for (index, expected) in [(0, 0..4), (2, 0..4), (3, 1..5), (5, 3..7), (6, 4..8), (7, 4..8)] {
        assert_eq!(RouteList::visible_around(index, 8, 4), expected, "{index}");
    }
    assert_eq!(RouteList::visible_around(1, 2, 4), 0..2);
    assert_eq!(RouteList::visible_around(0, 0, 4), 0..0);
}
