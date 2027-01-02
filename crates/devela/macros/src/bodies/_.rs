//
//! The bodies of the proc_macro functions defined in `/src/_.rs`.
//

crate::items! {
    #[cfg(test)]
    mod _test;

    #[path = "shared/_.rs"]
    mod shared;

    mod build_info; // __build_parts!
    mod derive; // macro_apply!, macro_derive!, macro_derive-with!
    mod compile; // cif!, compile!, compile_attr!, (compile_doc!)
    mod enumint; // enumint!
    mod ident; // coalesce!, field_of!, ident_total!, ident_total_unique!, ident_unique!
    mod mods_in; // mods_in!
    #[path = "paste/_.rs"]
    mod paste; // paste!
    mod repeat; // repeat!
    mod size_badge; // __size_badge!

    pub(crate) use {
        build_info::*,
        derive::*,
        compile::*,
        enumint::*,
        ident::*,
        mods_in::*,
        paste::*,
        repeat::*,
        size_badge::*,
    };
}
