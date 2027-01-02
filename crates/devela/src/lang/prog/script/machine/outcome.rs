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
    test_size_of2(ScriptOutcome = {
        64: 32 align 8, 32: 24 align 8, 32a4: 16 align 4, 16a1: 9 align 1, 16a2: 10 align 2,
    }; niche Option),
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
