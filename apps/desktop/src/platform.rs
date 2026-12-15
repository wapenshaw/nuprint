//! What the window takes from the operating system beyond GPUI: Windows 11's Mica backdrop and
//! keeping the window above others on Windows, the system accent colour on Windows and macOS, and
//! each platform's interface fonts.

use std::sync::LazyLock;

use gpui_kit::{Hsla, Window, WindowBackgroundAppearance};

/// Mica needs `DWMWA_SYSTEMBACKDROP_TYPE`, which arrived in Windows 11 22H2 (build 22621). GPUI
/// does nothing for it on older builds, so a transparent window there would show black.
#[cfg(windows)]
const MICA_BUILD: u32 = 22621;

/// Whether the window shows the system backdrop through its background: Mica on Windows 11 22H2
/// and later. Everywhere else the window paints its own opaque background.
pub(crate) fn supports_backdrop() -> bool {
    static SUPPORTED: LazyLock<bool> = LazyLock::new(|| {
        #[cfg(windows)]
        {
            windows::build_number().is_some_and(|build| build >= MICA_BUILD)
        }
        #[cfg(not(windows))]
        {
            false
        }
    });
    *SUPPORTED
}

/// The window background the platform draws under NuPrint's own.
pub(crate) fn backdrop() -> WindowBackgroundAppearance {
    if supports_backdrop() { WindowBackgroundAppearance::MicaBackdrop } else { WindowBackgroundAppearance::Opaque }
}

/// Whether the window can be kept above other windows. Only Windows has a call for it that leaves
/// the window's activation alone.
pub(crate) const CAN_KEEP_ON_TOP: bool = cfg!(windows);

/// Keep the window above other windows, or return it to the normal level.
pub(crate) fn keep_on_top(window: &Window, on: bool) {
    #[cfg(windows)]
    windows::keep_on_top(window, on);
    #[cfg(not(windows))]
    let _ = (window, on);
}

/// The system accent colour, as one shade for light mode and one for dark mode: on Windows the
/// shades the system itself uses for text and controls on each background, on macOS the one
/// accent, which the theme lightens or darkens. `None` where the platform has none (Linux).
pub(crate) fn system_accent() -> Option<(Hsla, Hsla)> {
    #[cfg(windows)]
    {
        windows::accent()
    }
    #[cfg(target_os = "macos")]
    {
        macos::accent()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        None
    }
}

/// The interface font families: body text, and large titles and figures. Windows 11 has Segoe UI
/// Variable in optical sizes for both; Windows 10 has Segoe UI. Elsewhere the system font.
pub(crate) fn fonts() -> (&'static str, &'static str) {
    static FONTS: LazyLock<(&'static str, &'static str)> = LazyLock::new(|| {
        if cfg!(windows) {
            if windows_font("SegUIVar.ttf") {
                ("Segoe UI Variable Text", "Segoe UI Variable Display")
            } else {
                ("Segoe UI", "Segoe UI")
            }
        } else {
            (".SystemUIFont", ".SystemUIFont")
        }
    });
    *FONTS
}

/// The platform's usual monospace font.
pub(crate) fn mono_font() -> &'static str {
    if cfg!(windows) {
        if windows_font("CascadiaMono.ttf") { "Cascadia Mono" } else { "Consolas" }
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    }
}

/// Whether Windows has the font file `name` installed for all users.
fn windows_font(name: &str) -> bool {
    let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
    std::path::PathBuf::from(windir).join("Fonts").join(name).exists()
}

/// `0xRRGGBB` as a colour.
#[cfg(any(windows, target_os = "macos"))]
fn hex(rgb_hex: u32) -> Hsla {
    gpui_kit::rgb(rgb_hex).into()
}

#[cfg(windows)]
mod windows {
    use gpui_kit::{Hsla, Window};
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_BINARY, RRF_RT_REG_SZ, RegGetValueW,
    };

    /// A registry value's raw bytes, up to `N` of them.
    fn read<const N: usize>(root: HKEY, key: &str, value: &str, kind: u32) -> Option<([u8; N], usize)> {
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (key, value) = (wide(key), wide(value));
        let mut data = [0u8; N];
        let mut size = N as u32;
        // SAFETY: the strings are NUL-terminated and `data` holds `size` bytes.
        let status = unsafe {
            RegGetValueW(
                root,
                key.as_ptr(),
                value.as_ptr(),
                kind,
                std::ptr::null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (status == ERROR_SUCCESS).then_some((data, size as usize))
    }

    /// The Windows build, such as 26100. The registry tells the truth where `GetVersionEx` lies to
    /// processes without a compatibility manifest.
    pub(super) fn build_number() -> Option<u32> {
        let (data, size) = read::<64>(
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion",
            "CurrentBuildNumber",
            RRF_RT_REG_SZ,
        )?;
        let (pairs, _) = data[..size].as_chunks::<2>();
        let units = pairs.iter().map(|&pair| u16::from_le_bytes(pair)).take_while(|&u| u != 0);
        let text: String = char::decode_utf16(units).collect::<Result<_, _>>().ok()?;
        text.trim().parse().ok()
    }

    /// The accent palette Windows keeps for the taskbar and Settings: eight RGBA colours, the
    /// three lighter shades, the accent and the three darker shades, then one unused. Like Windows'
    /// own controls, light mode takes the first darker shade and dark mode the second lighter one.
    pub(super) fn accent() -> Option<(Hsla, Hsla)> {
        let (data, size) = read::<32>(
            HKEY_CURRENT_USER,
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent",
            "AccentPalette",
            RRF_RT_REG_BINARY,
        )?;
        if size < 28 {
            return None;
        }
        let shade = |index: usize| {
            let at = index * 4;
            super::hex(u32::from_be_bytes([0, data[at], data[at + 1], data[at + 2]]))
        };
        Some((shade(4), shade(1)))
    }

    pub(super) fn keep_on_top(window: &Window, on: bool) {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos,
        };
        let Ok(handle) = HasWindowHandle::window_handle(window) else { return };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else { return };
        let level = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
        // SAFETY: the handle is this window's own, valid while `window` is borrowed.
        unsafe {
            SetWindowPos(handle.hwnd.get() as _, level, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use gpui_kit::Hsla;
    use objc2_app_kit::{NSColor, NSColorSpace};

    /// The accent chosen in System Settings → Appearance, for both modes.
    pub(super) fn accent() -> Option<(Hsla, Hsla)> {
        let color = NSColor::controlAccentColor().colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
        let channel = |value: f64| (value.clamp(0., 1.) * 255.).round() as u32;
        let rgb = (channel(color.redComponent()) << 16)
            | (channel(color.greenComponent()) << 8)
            | channel(color.blueComponent());
        let accent = super::hex(rgb);
        Some((accent, accent))
    }
}
