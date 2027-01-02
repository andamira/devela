//
//! Defines [`UiFrame`].
//

use crate::{UiId, UiKey, UiScope};

#[doc = crate::_tags!(ui)]
/// Immediate UI frame context.
#[doc = crate::_doc_meta!{
    location("ui/frame", struct UiFrame),
    test_size_of2(UiFrame = {
        64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4, 16a1: 9 align 1, 16a2: 10 align 2,
    }; niche Option),
}]
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct UiFrame {
    phase: UiPhase,
    scope: UiScope,
}
impl UiFrame {
    /// Constructs a frame at the root scope and initial phase.
    pub const fn new() -> Self {
        Self { phase: UiPhase::Begin, scope: UiScope::ROOT }
    }
    /// Constructs a frame from its phase and scope.
    pub const fn from_parts(phase: UiPhase, scope: UiScope) -> Self {
        Self { phase, scope }
    }
    /// Returns the current UI frame phase.
    pub const fn phase(&self) -> UiPhase {
        self.phase
    }
    /// Returns the current identity scope.
    pub const fn scope(&self) -> UiScope {
        self.scope
    }
    /// Returns this frame with a different phase.
    pub const fn with_phase(self, phase: UiPhase) -> Self {
        Self { phase, ..self }
    }
    /// Returns this frame with a different identity scope.
    pub const fn with_scope(self, scope: UiScope) -> Self {
        Self { scope, ..self }
    }
    /// Resolves a key inside this frame's current scope.
    pub const fn id(&self, key: UiKey) -> UiId {
        self.scope.resolve(key)
    }
    /// Returns this frame inside a child scope resolved from `key`.
    pub const fn enter(self, key: UiKey) -> Self {
        Self { scope: self.scope.enter(key), ..self }
    }
}

#[doc = crate::_tags!(ui time)]
/// Phase of UI frame processing.
#[must_use]
#[doc = crate::_doc_meta!{
    location("ui/frame", enum UiPhase),
    test_size_of2(UiPhase = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UiPhase {
    #[doc = crate::_tags!(init)]
    /// Initial frame setup.
    #[default]
    Begin,

    /// Event/input consumption.
    Event,

    /// Layout computation.
    Layout,

    /// Interaction routing.
    Route,

    /// Semantic output collection.
    Semantic,

    /// View projection.
    View,

    /// Frame finalization.
    End,
}

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn frame_resolves_ids_through_its_scope() {
        let frame = UiFrame::new();
        let key = UiKey::new(13);
        assert_eq!(frame.id(key), frame.scope().resolve(key));
    }
    #[test]
    fn frame_enter_updates_scope() {
        let frame = UiFrame::new();
        let key = UiKey::new(5);
        let entered = frame.enter(key);
        assert_eq!(entered.scope(), frame.scope().enter(key));
    }
    #[test]
    fn frame_phase_can_be_changed() {
        let frame = UiFrame::new().with_phase(UiPhase::Layout);
        assert_eq!(frame.phase(), UiPhase::Layout);
    }
}
