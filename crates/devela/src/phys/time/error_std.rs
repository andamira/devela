//
//! Time-related errors.
//
// TOC
// - individual errors:
//   - SystemTimeError
// - partial composite errors:
// - full composite errors:
//   - TimeError
//   - TimeResult

use crate::{_tags, Duration, StdSystemTimeError, define_error};

/* individual errors */

define_error! { individual:
    pub struct SystemTimeError(Duration);
    +location: "phys/time",
    +test_size_of({ 64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4 }; niche Option),
    +tag: _tags!(time error),
    DOC_SYSTEM_TIME_ERROR =
    "Returned from `duration_since` and `elapsed` on `SystemTime`.\n\n
This is basically a replication of `std::time::`[`SystemTimeError`][StdSystemTimeError].",
    self+f => write!(f, "SystemTimeError difference: {:?}", self.0)
}

#[rustfmt::skip]
impl From<StdSystemTimeError> for SystemTimeError {
    fn from(from: StdSystemTimeError) -> Self { SystemTimeError(from.duration()) }
}

// NOTE: can't implement this conversion here because it needs std…
// but Timeout is maybe important enough to be defined here.
// MAYBE we could do alternative versions for no_std and std.
//
// use crate::{MpscRecvTimeoutError, Timeout};
// impl From<MpscRecvTimeoutError> for Timeout {
//     fn from(_from: MpscRecvTimeoutError) -> Self { Timeout }
// }

// TODO: RETHINK
pub use full_composite::*;
mod full_composite {
    use super::*;
    use crate::{Boundary1d, CONST, MismatchedCapacity};

    CONST! {
        DOC_CAPACITY_MISMATCH = "The operation did not satisfy a finite capacity constraint.";
    }

    define_error! { composite: fmt(f)
        +location: "phys/time",
        +test_size_of({ 64: 40 align 8, 32: 24 align 8, 32a4: 20 align 4 }; niche Option),
        +tag: _tags!(time error_composite),

        /// A time-related composite error.
        #[cfg_attr(nightly_doc, doc(cfg(feature = "std")))]
        #[non_exhaustive]
        pub enum TimeError {
            +tag: _tags!(time),
            DOC_CAPACITY_MISMATCH: +const
                Overflow {
                    /// Which boundary of the capacity constraint applies.
                    bound: Boundary1d,
                    /// The value involved in the capacity check, if known.
                    value: Option<usize>,
                    /// The capacity limit involved in the check, if known.
                    limit: Option<usize>
                } => MismatchedCapacity { bound: *bound, value: *value, limit: *limit },
            +tag: _tags!(time),
            DOC_SYSTEM_TIME_ERROR: +const
                SystemTime(d|0: Duration) => SystemTimeError(*d)
        }
    }
    impl From<StdSystemTimeError> for TimeError {
        fn from(from: StdSystemTimeError) -> Self {
            TimeError::SystemTime(from.duration())
        }
    }
}
