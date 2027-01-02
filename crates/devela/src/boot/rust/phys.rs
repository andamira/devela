use crate::{_reexport, _tags};

pub use {time::*, time_source::*};

pub(crate) mod time {
    use super::*;
    #[cfg(all(doc, feature = "std"))]
    use crate::SystemTime;

    /* structs */

    _reexport! { rust: core::time,
        location: "phys/time" => struct Duration, tag: _tags!(time),
        test_size_of2(Duration = {
            64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4, 16a1: 12 align 1, 16a2: 12 align 2,
        }; niche Option),
        doc: "A span of time, with `u64` seconds and `u32` nanoseconds.",
        Duration
    }
    _reexport! { rust: core::time,
        location: "phys/time" => struct DurationErrorTryFromFloatSecs, tag: _tags!(time error),
        test_size_of2(DurationErrorTryFromFloatSecs = 1 align 1; niche Option),
        doc: "Error returned from converting floating-point seconds into a [`Duration`].",
        @TryFromFloatSecsError as DurationErrorTryFromFloatSecs // MAYBE RENAME
    }

    // NOTE: replicated in phys/time/error_std.rs::SystemTimeError
    _reexport! { rust: std::time, location: "phys/time", tag: _tags!(time error),
        test_size_of2(StdSystemTimeError = {
            64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4,
        }; niche Option),
        doc: "Error returned from [`SystemTime`] `duration_since` and `elapsed`.",
        @SystemTimeError as StdSystemTimeError
    }
}

pub(crate) mod time_source {
    use super::*;

    /* structs */

    _reexport! { rust: std::time,
        location: "phys/time/source" => struct SystemInstant, tag: _tags!(time),
        test_size_of2(SystemInstant = {
            64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4,
        }; niche Option),
        doc: "A measurement of a monotonically nondecreasing clock.",
        @Instant as SystemInstant
    }
    _reexport! { rust: std::time,
        location: "phys/time/source" => struct SystemTime, tag: _tags!(time),
        test_size_of2(#[cfg(not(windows))] SystemTime = {
            64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4,
        }; niche Option),
        test_size_of2(#[cfg(windows)] SystemTime = 8 align 4; niche !Option),
        doc: "A measurement of the system clock.",
        SystemTime
    }

    /* constants */

    _reexport! { rust: std::time,
        location: "phys/time/source" => const UNIX_EPOCH, tag: _tags!(time),
        doc: "A [`SystemTime`] anchored to \"1970-01-01 00:00:00 UTC\".",
        UNIX_EPOCH
    }
}
