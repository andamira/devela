crate::mods_in! {
    #[cfg_attr(nightly_doc, doc(cfg(feature = "unsafe_hint")))]
    #[cfg(all(not(feature = "safe_sys"), feature = "unsafe_hint"))]
    mod_ instr; // architecture-specific instructions
}
