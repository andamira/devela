//
//! Defines [`RunStep`].
//

use crate::{RunPhase, RuntimeTick};

#[doc = crate::_tags!(runtime time)]
/// A per-step snapshot passed to app logic.
#[doc = crate::_doc_meta!{
    location("run/time", struct RunStep),
    #[cfg(all(target_pointer_width = "32", target_u64_align4))]
    test_size_of(RunStep<'_, ()> = 20|160; niche Option),
    #[cfg(all(target_pointer_width = "32", not(target_u64_align4)))]
    test_size_of(RunStep<'_, ()> = 24|192; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(RunStep<'_, ()> = 32|256; niche Option),
}]
/// `RunStep` is the minimal envelope of one runtime iteration.
///
/// It exposes:
/// - the current logical tick,
/// - the current run phase,
/// - and the events gathered for this step.
///
/// It does not own the runtime, control pacing, or store long-lived state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RunStep<'a, E = ()> {
    tick: RuntimeTick,
    phase: RunPhase,
    // real_dt: Option<Duration>,
    events: &'a [E],
}

impl<'a, E> RunStep<'a, E> {
    /// Creates a new step snapshot.
    pub const fn new(tick: RuntimeTick, phase: RunPhase, events: &'a [E]) -> Self {
        Self { tick, phase, events }
    }

    /// Returns the logical tick of this step.
    pub const fn tick(&self) -> RuntimeTick {
        self.tick
    }

    /// Returns the run phase of this step.
    pub const fn phase(&self) -> RunPhase {
        self.phase
    }

    /// Returns the events gathered for this step.
    pub const fn events(&self) -> &'a [E] {
        self.events
    }

    /// Returns `true` if this step is in the [`Running`][RunPhase::Running] phase.
    pub const fn is_running(&self) -> bool {
        matches!(self.phase, RunPhase::Running)
    }
}
