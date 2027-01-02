//
//! Runtime capabilities.
//

use crate::{ColorDepth, Extent2, NonMaxU16, NonMaxU32, set};

#[doc = crate::_tags!(runtime)]
/// The capabilities supported by a `Runtime`.
#[doc = crate::_doc_meta!{
    location("run/regime", struct RunCap),
    test_size_of2(RunCap = {
        64: 28 align 4, 32: 28 align 4, 16a1: 22 align 1, 16a2: 24 align 2,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunCap {
    /// Audio capabilities.
    pub audio: Option<RunCapAudio>,
    /// Color capabilities.
    pub color: Option<RunCapColor>,
    /// Image capabilities.
    pub image: Option<RunCapImage>,
    /// Input capabilities.
    pub input: Option<RunCapInput>,
    /// System capabilities.
    pub system: Option<RunCapSystem>,
    /// Text capabilities.
    pub text: Option<RunCapText>,
    /// Windowing capabilities.
    pub window: Option<RunCapWindow>,
}

#[doc = crate::_tags!(runtime audio)]
/// Runtime audio capabilities.
#[doc = crate::_doc_meta!{
    location("run/regime", struct RunCapAudio),
    test_size_of2(RunCapAudio = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunCapAudio {
    /// Audio playback capabilities.
    pub play: bool,
}

#[doc = crate::_tags!(runtime color)]
/// Runtime color capabilities.
#[doc = crate::_doc_meta!{
    location("run/regime", struct RunCapColor),
    test_size_of2(RunCapColor = {
        64: 4 align 2, 32: 4 align 2, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RunCapColor {
    /// Maximum color depth.
    pub depth: ColorDepth,
    /// Maximum palette size, when indexed color is supported.
    pub palette_size: Option<NonMaxU16>,
    /// Whether the palette can be changed by the application.
    pub palette_set: bool,
}

#[doc = crate::_tags!(runtime image)]
/// Runtime image capabilities.
#[doc = crate::_doc_meta!{
    location("run/regime", struct RunCapImage),
    test_size_of2(RunCapImage = {
        64: 12 align 4, 32: 12 align 4, 16a1: 9 align 1, 16a2: 10 align 2,
    }),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunCapImage {
    /// Maximum bitmap size, in native pixels.
    pub max_bitmap_extent: Option<Extent2<NonMaxU32>>,
    /// Whether pixel-accurate bitmaps are supported.
    pub pixel_native: bool,
}

set! {
    #[doc = crate::_tags!(runtime interaction set)]
    /// Runtime input capabilities.
    #[doc = crate::_doc_meta!{
        location("run/regime", struct RunCapInput),
        test_size_of2(RunCapInput = 1 align 1; niche !Option),
    }]
    pub struct RunCapInput(u8) {
        /// Gamepad input capabilities.
        GAMEPAD = 0 ;
        /// Keyboard input capabilities.
        KEYBOARD = 1 ;
        /// Midi input capabilities
        MIDI = 2 ;
        /// Mouse input capabilities.
        MOUSE = 3;
        /// Touchscreen input capabilities.
        TOUCHSCREEN = 4;
    }
}

set! {
    #[doc = crate::_tags!(runtime set)]
    /// Runtime system capabilities.
    #[doc = crate::_doc_meta!{
        location("run/regime", struct RunCapSystem),
        test_size_of2(RunCapSystem = {
            64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2,
        }; niche !Option),
    }]
    pub struct RunCapSystem(u16) {
        /// Current or monotonic time can be queried.
        TIME = 0;
        /// Timers, sleeps, delays, or scheduled wakeups are available.
        TIMER = 1;
        /// Randomness or system entropy is available.
        RANDOM = 2;
        /// Environment variables or host environment metadata can be queried.
        ENV = 3;
        /// Filesystem access is available.
        FS = 4;
        /// Process spawning or process inspection is available.
        PROCESS = 5;
        /// Thread spawning or host threading is available.
        THREAD = 6;
        /// Network access is available.
        NET = 7;
        /// Host signals, interrupts, or shutdown notifications are available.
        SIGNAL = 8;
    }
}

set! {
    #[doc = crate::_tags!(runtime text set)]
    /// Runtime text capabilities.
    #[doc = crate::_doc_meta!{
        location("run/regime", struct RunCapText),
        test_size_of2(RunCapText = 1 align 1; niche !Option),
    }]
    pub struct RunCapText(u8) {
        /// Text output.
        WRITE = 0;
        /// Fixed-cell text layout.
        CELL_GRID = 1;
        /// Variable-width text layout.
        PROPORTIONAL = 2;
        /// Addressable text cursor.
        CURSOR = 3;
        /// Text styling, such as bold, underline, inverse, or reset.
        STYLE = 4;
        /// Text input or editable text regions.
        EDIT = 5;
        /// Text color is assigned as a foreground/background pair.
        COLOR_PAIR = 6;
        /// Text extents or advances can be measured.
        MEASURE = 7;
    }
}

#[doc = crate::_tags!(runtime)]
/// Runtime window capabilities.
#[doc = crate::_doc_meta!{
    location("run/regime", struct RunCapWindow),
    test_size_of2(RunCapWindow = 1 align 1; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunCapWindow {
    /// Whether multiple windows are supported.
    pub multi: bool,
}
