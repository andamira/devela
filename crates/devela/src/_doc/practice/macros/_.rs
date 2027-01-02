//
//! Concepts, patterns, and practical notes on Rust macros.
#![doc = crate::_doc!(modules: crate::_doc::practice; macros: declarative, procedural, expansion)]
#![doc = crate::_doc!(hr)]
//
#![doc = include_str!("./common.md")]

/// Declarative macros.
/// ---
pub mod declarative {
    #![doc = include_str!("./declarative.md")]
}

/// Procedural macros.
#[doc = crate::_doc!(modules: crate::_doc::practice::macros; procedural: conditional)]
#[doc = crate::_doc!(hr)]
pub mod procedural {
    #![doc = include_str!("./procedural.md")]

    /// Conditional compilation.
    /// ---
    pub mod conditional {
        #![doc = include_str!("./conditional.md")]
    }
}

/// How macro expansion proceeds.
/// ---
pub mod expansion {
    #![doc = include_str!("./expansion.md")]
}
