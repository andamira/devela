//
//!
//

use crate::{ConstInit, ScriptCallId, Value64};

#[doc = crate::_tags!(lang)]
/// An operation executed by a [`ScriptMachine`][crate::ScriptMachine].
#[doc = crate::_doc_meta!{
    location("lang/prog/script/machine"),
    #[cfg(all(target_pointer_width = "32", target_u64_align4))]
    test_size_of(ScriptOp = 12|96; niche Option),
    #[cfg(all(target_pointer_width = "32", not(target_u64_align4)))]
    test_size_of(ScriptOp = 16|128; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(ScriptOp = 16|128; niche Option),
}]
/// Operations form the machine-level executable representation.
/// They are intentionally independent of any
/// particular scripting language syntax.
///
/// Values use the canonical compact [`Value64`] representation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ScriptOp {
    /// Pushes a value onto the stack.
    Push(Value64),

    /// Removes the top stack value.
    Drop,

    /// Duplicates the top stack value.
    Dup,

    /// Adds the top two integer values.
    Add,

    /// Compares the top two values for equality.
    Eq,

    /// Jumps by the given signed operation offset.
    Jump(isize),

    /// Jumps by the given signed operation offset if the popped value is `true`.
    JumpIf(isize),

    /// Requests a host operation using values from the top of the stack.
    ///
    /// The call consumes `arity` arguments and produces one value.
    CallHost {
        /// The contextual host-operation identifier.
        id: ScriptCallId,

        /// The number of arguments supplied from the stack.
        arity: u8,
    },

    /// Suspends execution until the machine is resumed.
    Yield,

    /// Finishes execution, returning the top stack value when present.
    Return,
}

impl ConstInit for ScriptOp {
    const INIT: Self = Self::Return;
}
