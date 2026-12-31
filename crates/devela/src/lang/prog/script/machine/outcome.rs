//
//!
//

use crate::{ConstInit, ScriptCall, Value64};
#[cfg(doc)]
use crate::{ScriptMachine, ScriptOp};

#[doc = crate::_tags!(lang result)]
/// The non-error outcome of running a [`ScriptMachine`].
#[doc = crate::_doc_meta!{
    location("lang/prog/script/machine"),
    #[cfg(all(target_pointer_width = "32", target_u64_align4))]
    test_size_of(ScriptOutcome = 16|128; niche Option),
    #[cfg(all(target_pointer_width = "32", not(target_u64_align4)))]
    test_size_of(ScriptOutcome = 24|192; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ScriptOutcome = 32|256; niche Option),
}]
/// An outcome explains why control returned to the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScriptOutcome {
    /// Execution reached a host operation awaiting resolution.
    HostCall(ScriptCall),

    /// Execution explicitly suspended with [`ScriptOp::Yield`].
    Yielded,

    /// Execution finished with an optional returned value.
    Returned(Option<Value64>),

    /// Execution reached the caller-provided operation budget.
    BudgetExhausted,
}

impl ConstInit for ScriptOutcome {
    const INIT: Self = Self::Returned(None);
}
