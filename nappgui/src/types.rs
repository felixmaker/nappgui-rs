macro_rules! define_enum {
    (
        $(
            $(#[doc = $enum_doc:expr])*
            pub enum $name:ident {
                $(
                    $(#[doc = $variant_doc:expr])*
                    $variant:ident = $sys_const:expr
                ),* $(,)?
            }
        )*
    ) => {
        $( // Outer loop over every enum provided
            $(#[doc = $enum_doc])*
            #[repr(i32)]
            #[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
            pub enum $name {
                $(
                    $(#[doc = $variant_doc])*
                    $variant = $sys_const as i32,
                )*
            }

            impl TryFrom<i32> for $name {
                type Error = crate::error::NappguiError;

                fn try_from(value: i32) -> Result<Self, Self::Error> {
                    match value {
                        $(
                            v if v == ($sys_const as i32) => Ok($name::$variant),
                        )*
                        _ => Err(crate::error::NappguiError::Internal(
                            crate::error::NappguiErrorKind::UndefinedEnumTransmute,
                        )),
                    }
                }
            }

            impl From<$name> for i32 {
                #[inline]
                fn from(value: $name) -> Self {
                    value as i32
                }
            }

            impl From<$name> for u32 {
                #[inline]
                fn from(value: $name) -> Self {
                    value as u32
                }
            }
        )*
    };
}

define_enum! {
    /// Alignment values.
    pub enum Align {
        /// Alignment to the left/upper margin.
        Left = nappgui_sys::_align_t_ekLEFT,
        /// Centered alignment.
        Center = nappgui_sys::_align_t_ekCENTER,
        /// Alignment to the right/lower margin.
        Right = nappgui_sys::_align_t_ekRIGHT,
        /// Justification or expansion of content.
        Justify = nappgui_sys::_align_t_ekJUSTIFY,
    }

    /// State values.
    pub enum GuiState {
        /// Off
        Off = nappgui_sys::_gui_state_t_ekGUI_OFF,
        /// On
        On = nappgui_sys::_gui_state_t_ekGUI_ON,
        /// Medium/undetermined.
        Mixed = nappgui_sys::_gui_state_t_ekGUI_MIXED,
    }

    /// Ways of scaling an image.
    pub enum Scale {
        /// The image will be displayed centered in the control frame, without scaling. It may not be fully displayed.
        None = nappgui_sys::_gui_scale_t_ekGUI_SCALE_NONE,
        /// The image will be scaled to fit the control frame. Its aspect ratio may change.
        Auto = nappgui_sys::_gui_scale_t_ekGUI_SCALE_AUTO,
        /// The image will be scaled to fit the control frame, but without changing its aspect ratio. If one of the dimensions (width/height) is smaller than the size of the control, it will be centered.
        Aspect = nappgui_sys::_gui_scale_t_ekGUI_SCALE_ASPECT,
        /// Same as above, but does not increase the original size, only reduces it if necessary. If any of the dimensions (width/height) is less than the size of the control, it will be centered.
        AspectDW = nappgui_sys::_gui_scale_t_ekGUI_SCALE_ASPECTDW,
        /// The size of the control (e.g. ImageView) will be adjusted by default to the size of the image.
        Adjust = nappgui_sys::_gui_scale_t_ekGUI_SCALE_ADJUST,
    }

    /// Orientation.
    pub enum GuiOrient {
        /// Horizontal.
        Horizontal = nappgui_sys::_gui_orient_t_ekGUI_HORIZONTAL,
        /// Vertical.
        Vertical = nappgui_sys::_gui_orient_t_ekGUI_VERTICAL,
    }


    /// Behavior of the divider in a SplitView.
    pub enum SplitMode {
        /// The divider maintains its left/right or up/down proportional position.
        Normal = nappgui_sys::_split_mode_t_ekSPLIT_NORMAL,
        /// The left/upper child maintains its size.
        Fixed0 = nappgui_sys::_split_mode_t_ekSPLIT_FIXED0,
        /// The right/lower child maintains its size.
        Fixed1 = nappgui_sys::_split_mode_t_ekSPLIT_FIXED1,
    }


    /// Action that has motivated the change of keyboard focus.
    pub enum GuiTab {
        /// Pressing the \[TAB\] key.
        Key = nappgui_sys::_gui_tab_t_ekGUI_TAB_KEY,
        /// Pressing \[SHIFT\]+\[TAB\].
        BackKey = nappgui_sys::_gui_tab_t_ekGUI_TAB_BACKKEY,
        /// Call to window_next_tabstop.
        Next = nappgui_sys::_gui_tab_t_ekGUI_TAB_NEXT,
        /// Call to window_previous_tabstop.
        Prev = nappgui_sys::_gui_tab_t_ekGUI_TAB_PREV,
        /// Call to window_focus.
        Move = nappgui_sys::_gui_tab_t_ekGUI_TAB_MOVE,
        /// Click on another control.
        Click = nappgui_sys::_gui_tab_t_ekGUI_TAB_CLICK,
    }


    /// Keyboard codes.
    pub enum KeyCode {
        /// Key `Undefined` (`_key_t_ekKEY_UNDEF`).
        Undefined = nappgui_sys::_key_t_ekKEY_UNDEF,
        /// Key `KeyA` (`_key_t_ekKEY_A`).
        KeyA = nappgui_sys::_key_t_ekKEY_A,
        /// Key `KeyS` (`_key_t_ekKEY_S`).
        KeyS = nappgui_sys::_key_t_ekKEY_S,
        /// Key `KeyD` (`_key_t_ekKEY_D`).
        KeyD = nappgui_sys::_key_t_ekKEY_D,
        /// Key `KeyF` (`_key_t_ekKEY_F`).
        KeyF = nappgui_sys::_key_t_ekKEY_F,
        /// Key `KeyH` (`_key_t_ekKEY_H`).
        KeyH = nappgui_sys::_key_t_ekKEY_H,
        /// Key `KeyG` (`_key_t_ekKEY_G`).
        KeyG = nappgui_sys::_key_t_ekKEY_G,
        /// Key `KeyZ` (`_key_t_ekKEY_Z`).
        KeyZ = nappgui_sys::_key_t_ekKEY_Z,
        /// Key `KeyX` (`_key_t_ekKEY_X`).
        KeyX = nappgui_sys::_key_t_ekKEY_X,
        /// Key `KeyC` (`_key_t_ekKEY_C`).
        KeyC = nappgui_sys::_key_t_ekKEY_C,
        /// Key `KeyV` (`_key_t_ekKEY_V`).
        KeyV = nappgui_sys::_key_t_ekKEY_V,
        /// Key `Backslash` (`_key_t_ekKEY_BSLASH`).
        Backslash = nappgui_sys::_key_t_ekKEY_BSLASH,
        /// Key `KeyB` (`_key_t_ekKEY_B`).
        KeyB = nappgui_sys::_key_t_ekKEY_B,
        /// Key `KeyQ` (`_key_t_ekKEY_Q`).
        KeyQ = nappgui_sys::_key_t_ekKEY_Q,
        /// Key `KeyW` (`_key_t_ekKEY_W`).
        KeyW = nappgui_sys::_key_t_ekKEY_W,
        /// Key `KeyE` (`_key_t_ekKEY_E`).
        KeyE = nappgui_sys::_key_t_ekKEY_E,
        /// Key `KeyR` (`_key_t_ekKEY_R`).
        KeyR = nappgui_sys::_key_t_ekKEY_R,
        /// Key `KeyY` (`_key_t_ekKEY_Y`).
        KeyY = nappgui_sys::_key_t_ekKEY_Y,
        /// Key `KeyT` (`_key_t_ekKEY_T`).
        KeyT = nappgui_sys::_key_t_ekKEY_T,
        /// Key `Digit1` (`_key_t_ekKEY_1`).
        Digit1 = nappgui_sys::_key_t_ekKEY_1,
        /// Key `Digit2` (`_key_t_ekKEY_2`).
        Digit2 = nappgui_sys::_key_t_ekKEY_2,
        /// Key `Digit3` (`_key_t_ekKEY_3`).
        Digit3 = nappgui_sys::_key_t_ekKEY_3,
        /// Key `Digit4` (`_key_t_ekKEY_4`).
        Digit4 = nappgui_sys::_key_t_ekKEY_4,
        /// Key `Digit6` (`_key_t_ekKEY_6`).
        Digit6 = nappgui_sys::_key_t_ekKEY_6,
        /// Key `Digit5` (`_key_t_ekKEY_5`).
        Digit5 = nappgui_sys::_key_t_ekKEY_5,
        /// Key `Digit9` (`_key_t_ekKEY_9`).
        Digit9 = nappgui_sys::_key_t_ekKEY_9,
        /// Key `Digit7` (`_key_t_ekKEY_7`).
        Digit7 = nappgui_sys::_key_t_ekKEY_7,
        /// Key `Digit8` (`_key_t_ekKEY_8`).
        Digit8 = nappgui_sys::_key_t_ekKEY_8,
        /// Key `Digit0` (`_key_t_ekKEY_0`).
        Digit0 = nappgui_sys::_key_t_ekKEY_0,
        /// Key `RCurlyBrace` (`_key_t_ekKEY_RCURLY`).
        RCurlyBrace = nappgui_sys::_key_t_ekKEY_RCURLY,
        /// Key `KeyO` (`_key_t_ekKEY_O`).
        KeyO = nappgui_sys::_key_t_ekKEY_O,
        /// Key `KeyU` (`_key_t_ekKEY_U`).
        KeyU = nappgui_sys::_key_t_ekKEY_U,
        /// Key `LCurlyBrace` (`_key_t_ekKEY_LCURLY`).
        LCurlyBrace = nappgui_sys::_key_t_ekKEY_LCURLY,
        /// Key `KeyI` (`_key_t_ekKEY_I`).
        KeyI = nappgui_sys::_key_t_ekKEY_I,
        /// Key `KeyP` (`_key_t_ekKEY_P`).
        KeyP = nappgui_sys::_key_t_ekKEY_P,
        /// Key `Enter` (`_key_t_ekKEY_RETURN`).
        Enter = nappgui_sys::_key_t_ekKEY_RETURN,
        /// Key `KeyL` (`_key_t_ekKEY_L`).
        KeyL = nappgui_sys::_key_t_ekKEY_L,
        /// Key `KeyJ` (`_key_t_ekKEY_J`).
        KeyJ = nappgui_sys::_key_t_ekKEY_J,
        /// Key `Semicolon` (`_key_t_ekKEY_SEMICOLON`).
        Semicolon = nappgui_sys::_key_t_ekKEY_SEMICOLON,
        /// Key `KeyK` (`_key_t_ekKEY_K`).
        KeyK = nappgui_sys::_key_t_ekKEY_K,
        /// Key `QuestionMark` (`_key_t_ekKEY_QUEST`).
        QuestionMark = nappgui_sys::_key_t_ekKEY_QUEST,
        /// Key `Comma` (`_key_t_ekKEY_COMMA`).
        Comma = nappgui_sys::_key_t_ekKEY_COMMA,
        /// Key `Minus` (`_key_t_ekKEY_MINUS`).
        Minus = nappgui_sys::_key_t_ekKEY_MINUS,
        /// Key `KeyN` (`_key_t_ekKEY_N`).
        KeyN = nappgui_sys::_key_t_ekKEY_N,
        /// Key `KeyM` (`_key_t_ekKEY_M`).
        KeyM = nappgui_sys::_key_t_ekKEY_M,
        /// Key `Period` (`_key_t_ekKEY_PERIOD`).
        Period = nappgui_sys::_key_t_ekKEY_PERIOD,
        /// Key `Tab` (`_key_t_ekKEY_TAB`).
        Tab = nappgui_sys::_key_t_ekKEY_TAB,
        /// Key `Space` (`_key_t_ekKEY_SPACE`).
        Space = nappgui_sys::_key_t_ekKEY_SPACE,
        /// Key `GreaterThanLessThan` (`_key_t_ekKEY_GTLT`).
        GreaterThanLessThan = nappgui_sys::_key_t_ekKEY_GTLT,
        /// Key `Back` (`_key_t_ekKEY_BACK`).
        Back = nappgui_sys::_key_t_ekKEY_BACK,
        /// Key `Escape` (`_key_t_ekKEY_ESCAPE`).
        Escape = nappgui_sys::_key_t_ekKEY_ESCAPE,
        /// Key `F17` (`_key_t_ekKEY_F17`).
        F17 = nappgui_sys::_key_t_ekKEY_F17,
        /// Key `NumpadDecimal` (`_key_t_ekKEY_NUMDECIMAL`).
        NumpadDecimal = nappgui_sys::_key_t_ekKEY_NUMDECIMAL,
        /// Key `NumpadMultiply` (`_key_t_ekKEY_NUMMULT`).
        NumpadMultiply = nappgui_sys::_key_t_ekKEY_NUMMULT,
        /// Key `NumpadAdd` (`_key_t_ekKEY_NUMADD`).
        NumpadAdd = nappgui_sys::_key_t_ekKEY_NUMADD,
        /// Key `NumLock` (`_key_t_ekKEY_NUMLOCK`).
        NumLock = nappgui_sys::_key_t_ekKEY_NUMLOCK,
        /// Key `NumpadDivide` (`_key_t_ekKEY_NUMDIV`).
        NumpadDivide = nappgui_sys::_key_t_ekKEY_NUMDIV,
        /// Key `NumpadEnter` (`_key_t_ekKEY_NUMRET`).
        NumpadEnter = nappgui_sys::_key_t_ekKEY_NUMRET,
        /// Key `NumpadMinus` (`_key_t_ekKEY_NUMMINUS`).
        NumpadMinus = nappgui_sys::_key_t_ekKEY_NUMMINUS,
        /// Key `F18` (`_key_t_ekKEY_F18`).
        F18 = nappgui_sys::_key_t_ekKEY_F18,
        /// Key `F19` (`_key_t_ekKEY_F19`).
        F19 = nappgui_sys::_key_t_ekKEY_F19,
        /// Key `NumpadEqual` (`_key_t_ekKEY_NUMEQUAL`).
        NumpadEqual = nappgui_sys::_key_t_ekKEY_NUMEQUAL,
        /// Key `Numpad0` (`_key_t_ekKEY_NUM0`).
        Numpad0 = nappgui_sys::_key_t_ekKEY_NUM0,
        /// Key `Numpad1` (`_key_t_ekKEY_NUM1`).
        Numpad1 = nappgui_sys::_key_t_ekKEY_NUM1,
        /// Key `Numpad2` (`_key_t_ekKEY_NUM2`).
        Numpad2 = nappgui_sys::_key_t_ekKEY_NUM2,
        /// Key `Numpad3` (`_key_t_ekKEY_NUM3`).
        Numpad3 = nappgui_sys::_key_t_ekKEY_NUM3,
        /// Key `Numpad4` (`_key_t_ekKEY_NUM4`).
        Numpad4 = nappgui_sys::_key_t_ekKEY_NUM4,
        /// Key `Numpad5` (`_key_t_ekKEY_NUM5`).
        Numpad5 = nappgui_sys::_key_t_ekKEY_NUM5,
        /// Key `Numpad6` (`_key_t_ekKEY_NUM6`).
        Numpad6 = nappgui_sys::_key_t_ekKEY_NUM6,
        /// Key `Numpad7` (`_key_t_ekKEY_NUM7`).
        Numpad7 = nappgui_sys::_key_t_ekKEY_NUM7,
        /// Key `Numpad8` (`_key_t_ekKEY_NUM8`).
        Numpad8 = nappgui_sys::_key_t_ekKEY_NUM8,
        /// Key `Numpad9` (`_key_t_ekKEY_NUM9`).
        Numpad9 = nappgui_sys::_key_t_ekKEY_NUM9,
        /// Key `F5` (`_key_t_ekKEY_F5`).
        F5 = nappgui_sys::_key_t_ekKEY_F5,
        /// Key `F6` (`_key_t_ekKEY_F6`).
        F6 = nappgui_sys::_key_t_ekKEY_F6,
        /// Key `F7` (`_key_t_ekKEY_F7`).
        F7 = nappgui_sys::_key_t_ekKEY_F7,
        /// Key `F3` (`_key_t_ekKEY_F3`).
        F3 = nappgui_sys::_key_t_ekKEY_F3,
        /// Key `F8` (`_key_t_ekKEY_F8`).
        F8 = nappgui_sys::_key_t_ekKEY_F8,
        /// Key `F9` (`_key_t_ekKEY_F9`).
        F9 = nappgui_sys::_key_t_ekKEY_F9,
        /// Key `F11` (`_key_t_ekKEY_F11`).
        F11 = nappgui_sys::_key_t_ekKEY_F11,
        /// Key `F13` (`_key_t_ekKEY_F13`).
        F13 = nappgui_sys::_key_t_ekKEY_F13,
        /// Key `F16` (`_key_t_ekKEY_F16`).
        F16 = nappgui_sys::_key_t_ekKEY_F16,
        /// Key `F14` (`_key_t_ekKEY_F14`).
        F14 = nappgui_sys::_key_t_ekKEY_F14,
        /// Key `F10` (`_key_t_ekKEY_F10`).
        F10 = nappgui_sys::_key_t_ekKEY_F10,
        /// Key `F12` (`_key_t_ekKEY_F12`).
        F12 = nappgui_sys::_key_t_ekKEY_F12,
        /// Key `F15` (`_key_t_ekKEY_F15`).
        F15 = nappgui_sys::_key_t_ekKEY_F15,
        /// Key `PageUp` (`_key_t_ekKEY_PAGEUP`).
        PageUp = nappgui_sys::_key_t_ekKEY_PAGEUP,
        /// Key `Home` (`_key_t_ekKEY_HOME`).
        Home = nappgui_sys::_key_t_ekKEY_HOME,
        /// Key `Delete` (`_key_t_ekKEY_SUPR`).
        Delete = nappgui_sys::_key_t_ekKEY_SUPR,
        /// Key `F4` (`_key_t_ekKEY_F4`).
        F4 = nappgui_sys::_key_t_ekKEY_F4,
        /// Key `PageDown` (`_key_t_ekKEY_PAGEDOWN`).
        PageDown = nappgui_sys::_key_t_ekKEY_PAGEDOWN,
        /// Key `F2` (`_key_t_ekKEY_F2`).
        F2 = nappgui_sys::_key_t_ekKEY_F2,
        /// Key `End` (`_key_t_ekKEY_END`).
        End = nappgui_sys::_key_t_ekKEY_END,
        /// Key `F1` (`_key_t_ekKEY_F1`).
        F1 = nappgui_sys::_key_t_ekKEY_F1,
        /// Key `Left` (`_key_t_ekKEY_LEFT`).
        Left = nappgui_sys::_key_t_ekKEY_LEFT,
        /// Key `Right` (`_key_t_ekKEY_RIGHT`).
        Right = nappgui_sys::_key_t_ekKEY_RIGHT,
        /// Key `Down` (`_key_t_ekKEY_DOWN`).
        Down = nappgui_sys::_key_t_ekKEY_DOWN,
        /// Key `Up` (`_key_t_ekKEY_UP`).
        Up = nappgui_sys::_key_t_ekKEY_UP,
        /// Key `ShiftLeft` (`_key_t_ekKEY_LSHIFT`).
        ShiftLeft = nappgui_sys::_key_t_ekKEY_LSHIFT,
        /// Key `ShiftRight` (`_key_t_ekKEY_RSHIFT`).
        ShiftRight = nappgui_sys::_key_t_ekKEY_RSHIFT,
        /// Key `ControlLeft` (`_key_t_ekKEY_LCTRL`).
        ControlLeft = nappgui_sys::_key_t_ekKEY_LCTRL,
        /// Key `ControlRight` (`_key_t_ekKEY_RCTRL`).
        ControlRight = nappgui_sys::_key_t_ekKEY_RCTRL,
        /// Key `AltLeft` (`_key_t_ekKEY_LALT`).
        AltLeft = nappgui_sys::_key_t_ekKEY_LALT,
        /// Key `AltRight` (`_key_t_ekKEY_RALT`).
        AltRight = nappgui_sys::_key_t_ekKEY_RALT,
        /// Key `Insert` (`_key_t_ekKEY_INSERT`).
        Insert = nappgui_sys::_key_t_ekKEY_INSERT,
        /// Key `Exclamation` (`_key_t_ekKEY_EXCLAM`).
        Exclamation = nappgui_sys::_key_t_ekKEY_EXCLAM,
        /// Key `Menu` (`_key_t_ekKEY_MENU`).
        Menu = nappgui_sys::_key_t_ekKEY_MENU,
        /// Key `SuperLeft` (`_key_t_ekKEY_LWIN`).
        SuperLeft = nappgui_sys::_key_t_ekKEY_LWIN,
        /// Key `SuperRight` (`_key_t_ekKEY_RWIN`).
        SuperRight = nappgui_sys::_key_t_ekKEY_RWIN,
        /// Key `CapsLock` (`_key_t_ekKEY_CAPS`).
        CapsLock = nappgui_sys::_key_t_ekKEY_CAPS,
        /// Key `Tilde` (`_key_t_ekKEY_TILDE`).
        Tilde = nappgui_sys::_key_t_ekKEY_TILDE,
        /// Key `Backquote` (`_key_t_ekKEY_GRAVE`).
        Backquote = nappgui_sys::_key_t_ekKEY_GRAVE,
        /// Key `Add` (`_key_t_ekKEY_PLUS`).
        Add = nappgui_sys::_key_t_ekKEY_PLUS,
    }

    /// Result when changing the keyboard focus.
    pub enum GuiFocus {
        /// Focus has changed to the specified control.
        Changed = nappgui_sys::_gui_focus_t_ekGUI_FOCUS_CHANGED,
        /// Focus has not moved, it remains on the same control.
        Keep = nappgui_sys::_gui_focus_t_ekGUI_FOCUS_KEEP,
        /// Target control not found, hidden, or disabled.
        NoNext = nappgui_sys::_gui_focus_t_ekGUI_FOCUS_NO_NEXT,
        /// The current control does not allow changing focus.
        NoResign = nappgui_sys::_gui_focus_t_ekGUI_FOCUS_NO_RESIGN,
        /// The new control does not accept focus.
        NoAccept = nappgui_sys::_gui_focus_t_ekGUI_FOCUS_NO_ACCEPT,
    }


    /// Cursors.
    pub enum GuiCursor {
        /// Arrow (default).
        Arrow = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_ARROW,
        /// Hand.
        Hand = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_HAND,
        /// Vertical bar (text editing).
        VerticalBar = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_IBEAM,
        /// Cross.
        Cross = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_CROSS,
        /// Horizontal resize (left-right).
        HorizontalResize = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_SIZEWE,
        /// Vertical resize (top-bottom).
        VerticalResize = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_SIZENS,
        /// Created from an image.
        User = nappgui_sys::_gui_cursor_t_ekGUI_CURSOR_USER,
    }


    /// Pixel format in an image. Number of bits per pixel and color model.
    pub enum PixFormat {
        /// 1 bit per pixel. 2 colors, indexed.
        Index1 = nappgui_sys::_pixformat_t_ekINDEX1,
        /// 2 bits per pixel. 4 colors, indexed.
        Index2 = nappgui_sys::_pixformat_t_ekINDEX2,
        /// 4 bits per pixel. 16 colors, indexed.
        Index4 = nappgui_sys::_pixformat_t_ekINDEX4,
        /// 8 bits per pixel. 256 colors, indexed.
        Index8 = nappgui_sys::_pixformat_t_ekINDEX8,
        /// 8 bits per pixel in grayscale. 256 shades of gray.
        Gray8 = nappgui_sys::_pixformat_t_ekGRAY8,
        /// 24 bits per RGB pixel. 8 bits per channel (red, green, blue). The lowest order byte corresponds to the red one and the highest one to the blue one.
        RGB24 = nappgui_sys::_pixformat_t_ekRGB24,
        /// 32 bits per pixel RGBA. 8 bits per channel (red, green, blue, alpha). The lowest order byte corresponds to the red one and the highest one to alpha (transparency).
        RGBA32 = nappgui_sys::_pixformat_t_ekRGBA32,
        /// Represents the original format of the image. Only valid at image_pixels.
        Image = nappgui_sys::_pixformat_t_ekFIMAGE,
    }


    /// Mouse buttons.
    pub enum GuiMouse {
        /// Left.
        Left = nappgui_sys::_gui_mouse_t_ekGUI_MOUSE_LEFT,
        /// Right.
        Right = nappgui_sys::_gui_mouse_t_ekGUI_MOUSE_RIGHT,
        /// Center.
        Middle = nappgui_sys::_gui_mouse_t_ekGUI_MOUSE_MIDDLE,
    }


    /// Types of scroll.
    pub enum GuiScroll {
        /// Jump to start.
        Begin = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_BEGIN,
        /// Skip to the end.
        End = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_END,
        /// Jump one step (or line) to the left or up.
        StepLeft = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_STEP_LEFT,
        /// Jump one step (or line) to the right or down.
        StepRight = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_STEP_RIGHT,
        /// Jump a page to the left or up.
        PageLeft = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_PAGE_LEFT,
        /// Jump a page to the right or down.
        PageRight = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_PAGE_RIGHT,
        /// Jump to the thumb position.
        Thumb = nappgui_sys::_gui_scroll_t_ekGUI_SCROLL_THUMB,
    }


    /// Event type.
    pub enum EventType {
        /// Click on a Label control.
        Label = nappgui_sys::_gui_event_t_ekGUI_EVENT_LABEL,
        /// Click on a Button control.
        Button = nappgui_sys::_gui_event_t_ekGUI_EVENT_BUTTON,
        /// The selection of a PopUp control has been changed.
        PopUp = nappgui_sys::_gui_event_t_ekGUI_EVENT_POPUP,
        /// The selection of a Tabs control has been changed.
        Tabs = nappgui_sys::_gui_event_t_ekGUI_EVENT_TABS,
        /// The selection of a control has been changed ListBox.
        ListBox = nappgui_sys::_gui_event_t_ekGUI_EVENT_LISTBOX,
        /// You are moving an Slider control.
        Slider = nappgui_sys::_gui_event_t_ekGUI_EVENT_SLIDER,
        /// Click on a UpDown control.
        UpDown = nappgui_sys::_gui_event_t_ekGUI_EVENT_UPDOWN,
        /// The text of a Edit or Combo control is being edited.
        TextFilter = nappgui_sys::_gui_event_t_ekGUI_EVENT_TXTFILTER,
        /// You have finished editing the text of a Edit or Combo control.
        TextChange = nappgui_sys::_gui_event_t_ekGUI_EVENT_TXTCHANGE,
        /// Ask a control if it wants to give up keyboard focus.
        FocusResign = nappgui_sys::_gui_event_t_ekGUI_EVENT_FOCUS_RESIGN,
        /// Ask a control if it wants to accept keyboard focus.
        FocusAccept = nappgui_sys::_gui_event_t_ekGUI_EVENT_FOCUS_ACCEPT,
        /// A control has received or lost keyboard focus.
        Focus = nappgui_sys::_gui_event_t_ekGUI_EVENT_FOCUS,
        /// Click on a menu.
        Menu = nappgui_sys::_gui_event_t_ekGUI_EVENT_MENU,
        /// The view content must be redrawn.
        Draw = nappgui_sys::_gui_event_t_ekGUI_EVENT_DRAW,
        /// There is draw the overlay layer.
        Overlay = nappgui_sys::_gui_event_t_ekGUI_EVENT_OVERLAY,
        /// The size of a view has changed.
        Resize = nappgui_sys::_gui_event_t_ekGUI_EVENT_RESIZE,
        /// The mouse has entered the view area.
        Enter = nappgui_sys::_gui_event_t_ekGUI_EVENT_ENTER,
        /// The mouse has left the view area.
        Exit = nappgui_sys::_gui_event_t_ekGUI_EVENT_EXIT,
        /// The mouse is moving on the view surface.
        Move = nappgui_sys::_gui_event_t_ekGUI_EVENT_MOVED,
        /// A mouse button was pressed.
        Down = nappgui_sys::_gui_event_t_ekGUI_EVENT_DOWN,
        /// A mouse button has been released.
        Up = nappgui_sys::_gui_event_t_ekGUI_EVENT_UP,
        /// Click on a view.
        Click = nappgui_sys::_gui_event_t_ekGUI_EVENT_CLICK,
        /// Dragging is being done over.
        Drag = nappgui_sys::_gui_event_t_ekGUI_EVENT_DRAG,
        /// Mouse wheel has moved.
        Wheel = nappgui_sys::_gui_event_t_ekGUI_EVENT_WHEEL,
        /// A key has been pressed.
        KeyDown = nappgui_sys::_gui_event_t_ekGUI_EVENT_KEYDOWN,
        /// A key has been released.
        KeyUp = nappgui_sys::_gui_event_t_ekGUI_EVENT_KEYUP,
        /// The scroll bars are being manipulated.
        Scroll = nappgui_sys::_gui_event_t_ekGUI_EVENT_SCROLL,
        /// The window is moving across the desktop.
        WindowMoved = nappgui_sys::_gui_event_t_ekGUI_EVENT_WND_MOVED,
        /// The window is being resized.
        WindowSizing = nappgui_sys::_gui_event_t_ekGUI_EVENT_WND_SIZING,
        /// The window has been resized.
        WindowSize = nappgui_sys::_gui_event_t_ekGUI_EVENT_WND_SIZE,
        /// The window has been closed.
        WindowClose = nappgui_sys::_gui_event_t_ekGUI_EVENT_WND_CLOSE,
        /// An update color of comwin_color.
        Color = nappgui_sys::_gui_event_t_ekGUI_EVENT_COLOR,
        /// Desktop theme has changed.
        Theme = nappgui_sys::_gui_event_t_ekGUI_EVENT_THEME,
        /// An object linked to a layout has been edited. Notifications and calculated fields.
        ObjectChange = nappgui_sys::_gui_event_t_ekGUI_EVENT_OBJCHANGE,
        /// A table needs to know the number of rows.
        TableNRows = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_NROWS,
        /// A table will begin to draw the visible part of the data.
        TableBegin = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_BEGIN,
        /// A table has finished drawing.
        TableEnd = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_END,
        /// A table needs the data of a cell.
        TableCell = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_CELL,
        /// The selected rows in a table have changed.
        TableSelected = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_SEL,
        /// Click on a table header.
        TableHeadClick = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_HEADCLICK,
        /// Click on a table row.
        TableRowClick = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_ROWCLICK,
        /// A table tree needs the number of children for a node.
        TableNChildren = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_NCHILDREN,
        /// A table tree needs configuration information for a node.
        TableNodeInfo = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_NODEINFO,
        /// A table tree node has been expanded or collapsed.
        TableExpand = nappgui_sys::_gui_event_t_ekGUI_EVENT_TBL_EXPAND,
        /// Application is processing an idle state.
        Idle = nappgui_sys::_gui_event_t_ekGUI_EVENT_IDLE,
    }

    /// The type of a control.
    pub enum GuiType {
        /// `Button` (`_gui_type_t_ekGUI_TYPE_BUTTON`).
        Button = nappgui_sys::_gui_type_t_ekGUI_TYPE_BUTTON,
        /// `Popup` (`_gui_type_t_ekGUI_TYPE_POPUP`).
        Popup = nappgui_sys::_gui_type_t_ekGUI_TYPE_POPUP,
        /// `EditBox` (`_gui_type_t_ekGUI_TYPE_EDITBOX`).
        EditBox = nappgui_sys::_gui_type_t_ekGUI_TYPE_EDITBOX,
        /// `ComboBox` (`_gui_type_t_ekGUI_TYPE_COMBOBOX`).
        ComboBox = nappgui_sys::_gui_type_t_ekGUI_TYPE_COMBOBOX,
        /// `TabList` (`_gui_type_t_ekGUI_TYPE_TABLIST`).
        TabList = nappgui_sys::_gui_type_t_ekGUI_TYPE_TABLIST,
        /// `Slider` (`_gui_type_t_ekGUI_TYPE_SLIDER`).
        Slider = nappgui_sys::_gui_type_t_ekGUI_TYPE_SLIDER,
        /// `UpDown` (`_gui_type_t_ekGUI_TYPE_UPDOWN`).
        UpDown = nappgui_sys::_gui_type_t_ekGUI_TYPE_UPDOWN,
        /// `Progress` (`_gui_type_t_ekGUI_TYPE_PROGRESS`).
        Progress = nappgui_sys::_gui_type_t_ekGUI_TYPE_PROGRESS,
        /// `TextView` (`_gui_type_t_ekGUI_TYPE_TEXTVIEW`).
        TextView = nappgui_sys::_gui_type_t_ekGUI_TYPE_TEXTVIEW,
        /// `WebView` (`_gui_type_t_ekGUI_TYPE_WEBVIEW`).
        WebView = nappgui_sys::_gui_type_t_ekGUI_TYPE_WEBVIEW,
        /// `SplitView` (`_gui_type_t_ekGUI_TYPE_SPLITVIEW`).
        SplitView = nappgui_sys::_gui_type_t_ekGUI_TYPE_SPLITVIEW,
        /// `CustomView` (`_gui_type_t_ekGUI_TYPE_CUSTOMVIEW`).
        CustomView = nappgui_sys::_gui_type_t_ekGUI_TYPE_CUSTOMVIEW,
        /// `Panel` (`_gui_type_t_ekGUI_TYPE_PANEL`).
        Panel = nappgui_sys::_gui_type_t_ekGUI_TYPE_PANEL,
        /// `Line` (`_gui_type_t_ekGUI_TYPE_LINE`).
        Line = nappgui_sys::_gui_type_t_ekGUI_TYPE_LINE,
        /// `Window` (`_gui_type_t_ekGUI_TYPE_WINDOW`).
        Window = nappgui_sys::_gui_type_t_ekGUI_TYPE_WINDOW,
    }

    /// The button style.
    pub enum ButtonStyle {
        /// `Push` (`_button_flag_t_ekBUTTON_PUSH`).
        Push = nappgui_sys::_button_flag_t_ekBUTTON_PUSH,
        /// `Check2` (`_button_flag_t_ekBUTTON_CHECK2`).
        Check2 = nappgui_sys::_button_flag_t_ekBUTTON_CHECK2,
        /// `Check3` (`_button_flag_t_ekBUTTON_CHECK3`).
        Check3 =nappgui_sys::_button_flag_t_ekBUTTON_CHECK3,
        /// `Radio` (`_button_flag_t_ekBUTTON_RADIO`).
        Radio = nappgui_sys::_button_flag_t_ekBUTTON_RADIO,
        /// `Flat` (`_button_flag_t_ekBUTTON_FLAT`).
        Flat = nappgui_sys::_button_flag_t_ekBUTTON_FLAT,
        /// `Flatgle` (`_button_flag_t_ekBUTTON_FLATGLE`).
        Flatgle = nappgui_sys::_button_flag_t_ekBUTTON_FLATGLE,
        /// `Other` (`_button_flag_t_ekBUTTON_TYPE`).
        Other = nappgui_sys::_button_flag_t_ekBUTTON_TYPE,
    }

    /// The ellipsis(trimming) style.
    pub enum Ellipsis {
        /// `None` (`_ellipsis_t_ekELLIPNONE`).
        None = nappgui_sys::_ellipsis_t_ekELLIPNONE,
        /// `Begin` (`_ellipsis_t_ekELLIPBEGIN`).
        Begin = nappgui_sys::_ellipsis_t_ekELLIPBEGIN,
        /// `Middle` (`_ellipsis_t_ekELLIPMIDDLE`).
        Middle = nappgui_sys::_ellipsis_t_ekELLIPMIDDLE,
        /// `End` (`_ellipsis_t_ekELLIPEND`).
        End = nappgui_sys::_ellipsis_t_ekELLIPEND,
        /// `Multiline` (`_ellipsis_t_ekELLIPMLINE`).
        Multiline = nappgui_sys::_ellipsis_t_ekELLIPMLINE,
    }

    /// The close reason.
    pub enum GuiClose {
        /// The \[ESC\] key has been pressed (cancel).
        Cancel = nappgui_sys::_gui_close_t_ekGUI_CLOSE_ESC,
        /// The \[ENTER\] key has been pressed (accept).
        Accept = nappgui_sys::_gui_close_t_ekGUI_CLOSE_INTRO,
        /// The close button \[X\] has been pressed in the title bar.
        Close = nappgui_sys::_gui_close_t_ekGUI_CLOSE_BUTTON,
        /// The main window has been clicked (only received by overlay windows).
        Deactivate = nappgui_sys::_gui_close_t_ekGUI_CLOSE_DEACT,
    }

    /// Relative position.
    pub enum GuiPosition {
        /// `None` (`_gui_pos_t_ekGUI_POS_NONE`).
        None = nappgui_sys::_gui_pos_t_ekGUI_POS_NONE,
        /// `Left` (`_gui_pos_t_ekGUI_POS_LEFT`).
        Left = nappgui_sys::_gui_pos_t_ekGUI_POS_LEFT,
        /// `Top` (`_gui_pos_t_ekGUI_POS_TOP`).
        Top = nappgui_sys::_gui_pos_t_ekGUI_POS_TOP,
        /// `Right` (`_gui_pos_t_ekGUI_POS_RIGHT`).
        Right = nappgui_sys::_gui_pos_t_ekGUI_POS_RIGHT,
        /// `Bottom` (`_gui_pos_t_ekGUI_POS_BOTTOM`).
        Bottom = nappgui_sys::_gui_pos_t_ekGUI_POS_BOTTOM
    }

    /// Cookie Policy.
    pub enum CookiePolicy {
        /// Disables cookies, that is, it does not send cookies in the request or store possible cookies in the response.
        Off = nappgui_sys::_cookies_t_ekCOOKIES_OFF,
        /// Enables all cookies.
        All = nappgui_sys::_cookies_t_ekCOOKIES_ALL,
    }

    /// Days of the week (`week_day_t`).
    pub enum WeekDay {
        /// Sunday.
        Sunday = nappgui_sys::_week_day_t_ekSUNDAY,
        /// Monday.
        Monday = nappgui_sys::_week_day_t_ekMONDAY,
        /// Tuesday.
        Tuesday = nappgui_sys::_week_day_t_ekTUESDAY,
        /// Wednesday.
        Wednesday = nappgui_sys::_week_day_t_ekWEDNESDAY,
        /// Thursday.
        Thursday = nappgui_sys::_week_day_t_ekTHURSDAY,
        /// Friday.
        Friday = nappgui_sys::_week_day_t_ekFRIDAY,
        /// Saturday.
        Saturday = nappgui_sys::_week_day_t_ekSATURDAY,
    }

    /// Months of the year (`month_t`).
    pub enum Month {
        /// January.
        January = nappgui_sys::_month_t_ekJANUARY,
        /// February.
        February = nappgui_sys::_month_t_ekFEBRUARY,
        /// March.
        March = nappgui_sys::_month_t_ekMARCH,
        /// April.
        April = nappgui_sys::_month_t_ekAPRIL,
        /// May.
        May = nappgui_sys::_month_t_ekMAY,
        /// June.
        June = nappgui_sys::_month_t_ekJUNE,
        /// July.
        July = nappgui_sys::_month_t_ekJULY,
        /// August.
        August = nappgui_sys::_month_t_ekAUGUST,
        /// September.
        September = nappgui_sys::_month_t_ekSEPTEMBER,
        /// October.
        October = nappgui_sys::_month_t_ekOCTOBER,
        /// November.
        November = nappgui_sys::_month_t_ekNOVEMBER,
        /// December.
        December = nappgui_sys::_month_t_ekDECEMBER,
    }

    /// Regular expression compilation error codes (`rerror_t`).
    pub enum RegExError {
        /// Invalid repetition operator.
        Repeat = nappgui_sys::_rerror_t_ekRREPEAT,
        /// Invalid repetition count.
        Count = nappgui_sys::_rerror_t_ekRCOUNT,
        /// Missing opening delimiter.
        Open = nappgui_sys::_rerror_t_ekROPEN,
        /// Missing closing delimiter.
        Close = nappgui_sys::_rerror_t_ekRCLOSE,
        /// Invalid character class.
        Class = nappgui_sys::_rerror_t_ekRCLASS,
        /// Invalid character range.
        Range = nappgui_sys::_rerror_t_ekRRANGE,
        /// Invalid escape sequence.
        Escape = nappgui_sys::_rerror_t_ekRESCAPE,
        /// Pattern exceeds supported size.
        Size = nappgui_sys::_rerror_t_ekRSIZE,
        /// Pattern compiled successfully.
        Ok = nappgui_sys::_rerror_t_ekROK,
    }
}

use bitflags::bitflags;

bitflags! {
    /// Window flags.
    pub struct WindowFlags: u32 {
        /// The window draws an outer border.
        const Edge = nappgui_sys::_window_flag_t_ekWINDOW_EDGE as u32;
        /// The window has a title bar.
        const Title = nappgui_sys::_window_flag_t_ekWINDOW_TITLE as u32;
        /// The window shows the maximize button.
        const Maximize = nappgui_sys::_window_flag_t_ekWINDOW_MAX as u32;
        /// The window shows the minimize button.
        const Minimize = nappgui_sys::_window_flag_t_ekWINDOW_MIN as u32;
        /// The window shows the close button.
        const Close = nappgui_sys::_window_flag_t_ekWINDOW_CLOSE as u32;
        /// The window has resizable borders.
        const Resizable = nappgui_sys::_window_flag_t_ekWINDOW_RESIZE as u32;
        /// The window will process the pressing of the \[RETURN\] key as a possible closing event, sending the message OnClose.
        const Return = nappgui_sys::_window_flag_t_ekWINDOW_RETURN as u32;
        /// The window will process the pressing of the \[ESC\] key as a possible closing event, sending the message OnClose.
        const Escape = nappgui_sys::_window_flag_t_ekWINDOW_ESC as u32;
        /// Avoids hiding a modal window when the modal cycle has finished. See Modal windows.
        const OffScreen = nappgui_sys::_window_flag_t_ekWINDOW_OFFSCREEN as u32;
        /// The window is a modal window.
        const ModalNoHide = nappgui_sys::_window_flag_t_ekWINDOW_MODAL_NOHIDE as u32;
    }

    /// Modifier keys.
    pub struct ModifierKey: u32 {
        /// None.
        const None = nappgui_sys::_mkey_t_ekMKEY_NONE as u32;
        /// Shift key.
        const Shift = nappgui_sys::_mkey_t_ekMKEY_SHIFT as u32;
        /// Control key.
        const Control = nappgui_sys::_mkey_t_ekMKEY_CONTROL as u32;
        /// Alt key.
        const Alt = nappgui_sys::_mkey_t_ekMKEY_ALT as u32;
        /// Command key.
        const Command = nappgui_sys::_mkey_t_ekMKEY_COMMAND as u32;
    }

    /// Font style.
    pub struct FontStyle: u32 {
        /// Normal font, no style. Also called Regular, indicated in pixels.
        const Normal = nappgui_sys::_fstyle_t_ekFNORMAL as u32;
        /// Bold font.
        const Bold = nappgui_sys::_fstyle_t_ekFBOLD as u32;
        /// Italic font.
        const Italic = nappgui_sys::_fstyle_t_ekFITALIC as u32;
        /// Crossed out font.
        const StrikeOut = nappgui_sys::_fstyle_t_ekFSTRIKEOUT as u32;
        /// Underlined font.
        const Underlined = nappgui_sys::_fstyle_t_ekFUNDERLINE as u32;
        /// Subscript.
        const Subscript = nappgui_sys::_fstyle_t_ekFSUBSCRIPT as u32;
        /// Superscript.
        const Superscript = nappgui_sys::_fstyle_t_ekFSUPSCRIPT as u32;
    }
}
