//
//! Defines [`UiAction`].
//

crate::enumset! {

    #[doc = crate::_tags!(ui interaction member)]
    /// Human-facing action exposed by a UI identity.
    #[doc = crate::_doc_meta! {
        location("ui/semantic", enum UiAction),
        test_size_of2(UiAction = 1 align 1; niche Option),
    }]
    #[must_use]
    pub enum UiAction(

        #[doc = crate::_tags!(ui set)]
        /// Set of semantic actions exposed by a UI identity.
        #[doc = crate::_doc_meta! {
            location("ui/semantic", struct UiActions),
            test_size_of2(UiActions = {
                64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
            }; niche !Option),
        }]
        #[must_use]
        #[repr(transparent)]
        pub UiActions: u16

    ) {
        /// Activate the item.
        Activate,

        /// Move focus to the item.
        Focus,

        /// Select the item.
        Select,

        /// Toggle the item.
        Toggle,

        /// Increase the current value.
        Increment,

        /// Decrease the current value.
        Decrement,

        /// Expand hidden or collapsed content.
        Expand,

        /// Collapse visible expanded content.
        Collapse,

        /// Open a resource, view, or container.
        Open,

        /// Close a resource, view, or container.
        Close,
    }
}
