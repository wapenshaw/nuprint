//! The app's icons, named from the Lucide set GPUI Kit bundles, and the shapes of the printer light
//! and the brand mark, which are NuPrint's own drawings.

use std::borrow::Cow;

use gpui_kit::assets::IconName;
use gpui_kit::component::IconNamed;
use gpui_kit::{AssetSource, Result, SharedString};

const PREFIX: &str = "nuprint/";

/// A filled shape on the brand mark's 24-unit grid.
macro_rules! fill24 {
    ($d:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="black" d=""#,
            $d,
            r#""/></svg>"#
        )
    };
}

/// A stroked shape on the brand mark's 24-unit grid.
macro_rules! stroke24 {
    ($w:expr, $d:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-linecap="round" stroke-linejoin="round" stroke-width=""#,
            $w,
            r#""><path d=""#,
            $d,
            r#""/></svg>"#
        )
    };
}

/// One table names each icon NuPrint draws, picks its Lucide drawing and embeds just those, so an
/// icon named here cannot be missing from the binary.
macro_rules! app_icons {
    ($($name:ident => $icon:ident,)*) => {
        /// The icons NuPrint draws; `Icon::new(AppIcon::Printer)` draws one.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum AppIcon {
            $($name,)*
        }

        gpui_kit::assets::icon_assets!(Icons, [$($icon,)*]);

        impl IconNamed for AppIcon {
            fn path(self) -> SharedString {
                match self {
                    $(AppIcon::$name => IconName::$icon.path(),)*
                }
            }
        }
    };
}

app_icons! {
    Save => Save,
    Chevron => ChevronDown,
    ChevronRight => ChevronRight,
    Search => BluetoothSearching,
    Refresh => RefreshCw,
    Printer => Printer,
    Palette => Palette,
    Pulse => Activity,
    Update => Download,
    Open => FolderOpen,
    Rotate => RotateCw,
    Check => Check,
    Info => Info,
    Pin => Pin,
    Minimize => WindowMinimize,
    Maximize => WindowMaximize,
    Restore => WindowRestore,
    WindowClose => WindowClose,
    Bluetooth => Bluetooth,
    BluetoothOff => BluetoothOff,
    Pause => CirclePause,
    Play => CirclePlay,
    Trash => Trash,
    Theme => SunMoon,
    Motion => Sparkles,
    AppWindow => AppWindow,
    Drop => FileUp,
    Alert => TriangleAlert,
    Receipt => Receipt,
    Find => Search,
    ZoomIn => ZoomIn,
    ZoomOut => ZoomOut,
    Stats => ChartColumn,
    Tree => ListTree,
    Onboard => Rocket,
}

/// The path of one of the drawings below, for `svg().path(..)`.
pub(crate) fn shape(name: &str) -> SharedString {
    format!("{PREFIX}{name}").into()
}

const FILES: &[(&str, &str)] = &[
    // The printer light: the paper sticking out of the printer, on a 40-unit grid.
    (
        "light-paper.svg",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><path fill="black" d="M13 17V6l1.75-1.5L16.5 6l1.75-1.5L20 6l1.75-1.5L23.5 6l1.75-1.5L27 6v11z"/></svg>"#,
    ),
    (
        "light-paper-edge.svg",
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40"><path fill="none" stroke="black" stroke-width="1" d="M13 17V6l1.75-1.5L16.5 6l1.75-1.5L20 6l1.75-1.5L23.5 6l1.75-1.5L27 6v11z"/></svg>"#,
    ),
    // The brand mark, one file per colour layer of each app icon choice.
    (
        "brand-0-a.svg",
        fill24!(
            "M8.6 9.6V4.6l1.13-1 1.13 1 1.14-1 1.13 1 1.14-1 1.13 1v5z M6 9.3a1.4 0.9 0 1 0 2.8 0a1.4 0.9 0 1 0-2.8 0 M15.2 9.3a1.4 0.9 0 1 0 2.8 0a1.4 0.9 0 1 0-2.8 0 M7.3 18.4h1.6a0.7 0.7 0 0 1 0.7 0.7v0.2a0.7 0.7 0 0 1-0.7 0.7H7.3a0.7 0.7 0 0 1-0.7-0.7v-0.2a0.7 0.7 0 0 1 0.7-0.7z M15.1 18.4h1.6a0.7 0.7 0 0 1 0.7 0.7v0.2a0.7 0.7 0 0 1-0.7 0.7H15.1a0.7 0.7 0 0 1-0.7-0.7v-0.2a0.7 0.7 0 0 1 0.7-0.7z"
        ),
    ),
    (
        "brand-0-b.svg",
        fill24!(
            "M8.6 8.8h6.8a3.6 3.6 0 0 1 3.6 3.6v3.2a3.6 3.6 0 0 1-3.6 3.6H8.6A3.6 3.6 0 0 1 5 15.6v-3.2a3.6 3.6 0 0 1 3.6-3.6z"
        ),
    ),
    (
        "brand-0-c.svg",
        fill24!("M8.9 13.6a1.1 1.1 0 1 0 2.2 0a1.1 1.1 0 1 0-2.2 0 M12.9 13.6a1.1 1.1 0 1 0 2.2 0a1.1 1.1 0 1 0-2.2 0"),
    ),
    ("brand-0-d.svg", stroke24!("0.8", "M10.6 15.6Q11.3 16.7 12 15.9Q12.7 16.7 13.4 15.6")),
    ("brand-1-a.svg", fill24!("M8 14V6l1.33-1.5L10.67 6 12 4.5 13.33 6 14.67 4.5 16 6v8z")),
    (
        "brand-1-b.svg",
        fill24!(
            "M7.1 13.2h9.8a2.6 2.6 0 0 1 2.6 2.6v1.6a2.6 2.6 0 0 1-2.6 2.6H7.1A2.6 2.6 0 0 1 4.5 17.4v-1.6a2.6 2.6 0 0 1 2.6-2.6z"
        ),
    ),
    ("brand-1-c.svg", stroke24!("1", "M9.95 7.95h2.5 M9.85 10.05h4.3")),
    ("brand-2-a.svg", stroke24!("3", "M7.5 18.5V11a4.5 4.5 0 0 1 9 0v5.6 M5.9 18.8h3.2")),
    (
        "brand-3-a.svg",
        stroke24!(
            "1.8",
            "M14.5 12.5a5 5 0 1 0 -10 0a5 5 0 1 0 10 0 M9.5 17.5H18.5 M14.6 6.2a3.6 3.6 0 0 1 2.9 2.9 M15.3 3a7 7 0 0 1 5.6 5.6"
        ),
    ),
];

/// GPUI Kit's default icons plus the drawings above.
pub(crate) struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix(PREFIX) {
            return Ok(FILES.iter().find(|(file, _)| *file == name).map(|(_, svg)| Cow::Borrowed(svg.as_bytes())));
        }
        match Icons.load(path)? {
            Some(svg) => Ok(Some(svg)),
            None => gpui_kit::assets::Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Icons.list(path)?;
        paths.extend(gpui_kit::assets::Assets.list(path)?);
        Ok(paths)
    }
}

/// The app icon choices in Appearance, as their PNG files.
pub(crate) const ICON_CHOICES: [(&str, &[u8]); 4] = [
    ("Little printer", include_bytes!("../icons/choices/cube.png")),
    ("Curl", include_bytes!("../icons/choices/curl.png")),
    ("Ribbon", include_bytes!("../icons/choices/ribbon.png")),
    ("Air roll", include_bytes!("../icons/choices/roll.png")),
];
