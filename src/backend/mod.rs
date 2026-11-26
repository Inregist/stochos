use anyhow::Result;

/// A decoded key event, platform-agnostic.
#[derive(Clone, Copy)]
pub enum KeyEvent {
    Normal,
    Bisect,
    Hint,
    FreeMode,
    Char(char),
    Click,
    ClickStay,
    DoubleClick,
    TripleClick,
    RightClick,
    MiddleClick,
    Hover,
    Close,
    Undo,
    MacroMenu,
    MacroRecord,
    ScrollUp,
    ScrollDown,
    ScrollLeft,
    ScrollRight,
}

/// A captured desktop frame. Pixels are tightly packed BGRA (byte order
/// B, G, R, A; 8 bits per channel), matching the buffer layout `render.rs`
/// produces. `w`/`h` are in capture (physical) pixels, which may exceed the
/// overlay's logical size on scaled outputs — callers must rescale.
pub struct Capture {
    pub bgra: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// Platform backend — one implementation per OS/display-server.
///
/// `render.rs` produces a raw ARGB8888 pixel buffer (BGRA byte order, the same
/// layout as [`Capture`]) that every backend receives unchanged via
/// `present()`. All other methods are input/pointer control.
pub trait Backend {
    /// Screen dimensions in pixels.
    fn screen_size(&self) -> (u32, u32);

    /// Display a rendered ARGB8888 pixel buffer on the overlay.
    fn present(&mut self, pixels: &[u8], width: u32, height: u32) -> Result<()>;

    /// Query the current mouse pointer position.
    fn mouse_pos(&mut self) -> Result<(u32, u32)>;

    /// Capture the current desktop as a BGRA pixel buffer (see [`Capture`]).
    fn capture_screen(&mut self) -> Result<Capture> {
        anyhow::bail!("screen capture is not implemented for this backend")
    }

    /// Move the mouse pointer to an absolute position.
    fn move_mouse(&mut self, x: u32, y: u32) -> Result<()>;

    /// Hover at (x, y) and leave the overlay up afterwards.
    fn hover(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, click at (x, y), then return.
    fn click(&mut self, x: u32, y: u32) -> Result<()>;

    /// Click at (x, y) and leave the overlay up afterwards.
    fn click_stay(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, double click at (x, y), then return.
    fn double_click(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, triple click at (x, y), then return.
    fn triple_click(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, right click at (x, y), then return.
    fn right_click(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, middle click at (x, y), then return.
    fn middle_click(&mut self, x: u32, y: u32) -> Result<()>;

    /// Tear down the overlay, drag from (x1,y1) to (x2,y2), then return.
    fn drag_select(&mut self, x1: u32, y1: u32, x2: u32, y2: u32) -> Result<()>;

    /// Press and hold the left button at (x, y), keeping the overlay and the
    /// keyboard so later pointer moves drag live. Ended by [`Self::release_hold`].
    fn press_hold(&mut self, _x: u32, _y: u32) -> Result<()> {
        anyhow::bail!("live drag is not implemented for this backend")
    }

    /// Release the left button pressed by [`Self::press_hold`].
    fn release_hold(&mut self) -> Result<()> {
        Ok(())
    }

    /// Scroll the mouse wheel up.
    fn scroll_up(&mut self) -> Result<()>;

    /// Scroll the mouse wheel down.
    fn scroll_down(&mut self) -> Result<()>;

    /// Scroll the mouse wheel left (horizontal scroll).
    fn scroll_left(&mut self) -> Result<()>;

    /// Scroll the mouse wheel right (horizontal scroll).
    fn scroll_right(&mut self) -> Result<()>;

    /// Close the overlay without clicking.
    fn exit(&mut self) -> Result<()>;

    /// Block until the next key event. Returns None when the overlay closes.
    fn next_key(&mut self) -> Result<Option<KeyEvent>>;

    /// Recreate the overlay after a teardown (for macro recording).
    fn reopen(&mut self) -> Result<()>;
}

/// Resolve the character for an XKB keycode. Bindings are Latin, so when the
/// active layout yields a non-ASCII char (e.g. Thai), fall back to the first
/// configured layout that yields ASCII at the same shift level, then to `us`.
#[cfg(all(any(feature = "wayland", feature = "x11"), target_os = "linux"))]
pub(crate) fn xkb_key_utf32(state: &xkbcommon::xkb::State, kc: xkbcommon::xkb::Keycode) -> u32 {
    use xkbcommon::xkb;

    let utf32 = state.key_get_utf32(kc);
    if utf32 < 0x80 {
        return utf32;
    }
    let level = state.key_get_level(kc, state.key_get_layout(kc));
    let ascii = |keymap: &xkb::Keymap, layout: xkb::LayoutIndex| {
        keymap
            .key_get_syms_by_level(kc, layout, level)
            .iter()
            .map(|sym| xkb::keysym_to_utf32(*sym))
            .find(|c| (0x20..0x7F).contains(c))
    };
    let keymap = state.get_keymap();
    let fallback = (0..keymap.num_layouts_for_key(kc))
        .find_map(|layout| ascii(&keymap, layout))
        .or_else(|| {
            thread_local! {
                static US: Option<xkb::Keymap> = xkb::Keymap::new_from_names(
                    &xkb::Context::new(xkb::CONTEXT_NO_FLAGS),
                    "", "", "us", "", None,
                    xkb::KEYMAP_COMPILE_NO_FLAGS,
                );
            }
            US.with(|us| us.as_ref().and_then(|us| ascii(us, 0)))
        });
    match fallback {
        // Mirror xkb's Ctrl transform so Ctrl+letter still arrives as C0.
        Some(c @ (0x40..=0x5F | 0x61..=0x7A))
            if state.mod_name_is_active(xkb::MOD_NAME_CTRL, xkb::STATE_MODS_EFFECTIVE) =>
        {
            c & 0x1F
        }
        Some(c) => c,
        None => utf32,
    }
}

#[cfg(all(feature = "wayland", target_os = "linux"))]
pub mod wayland;

#[cfg(all(feature = "x11", target_os = "linux"))]
pub mod x11;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "macos")]
pub use macos::UNBINDABLE_KEYS;
