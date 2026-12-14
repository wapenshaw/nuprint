//! The app's own icons, drawn as 16-unit stroke icons, plus the shapes of the printer light and
//! the brand mark. Everything else comes from GPUI Kit's default icon set.

use std::borrow::Cow;

use gpui_kit::component::IconNamed;
use gpui_kit::{AssetSource, Result, SharedString};

const PREFIX: &str = "nuprint/";

/// A 16-unit stroke icon.
macro_rules! stroke16 {
    ($d:expr) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16" fill="none" stroke="black" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d=""#,
            $d,
            r#""/></svg>"#
        )
    };
}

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

/// The app's icons; `Icon::new(AppIcon::Printer)` draws one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AppIcon {
    Save,
    Queue,
    Settings,
    Chevron,
    Close,
    Search,
    Refresh,
    Printer,
    Palette,
    Pulse,
    Update,
    Open,
    Rotate,
    Check,
    Info,
}

impl AppIcon {
    fn file(self) -> &'static str {
        match self {
            AppIcon::Save => "save.svg",
            AppIcon::Queue => "queue.svg",
            AppIcon::Settings => "settings.svg",
            AppIcon::Chevron => "chevron.svg",
            AppIcon::Close => "close.svg",
            AppIcon::Search => "search.svg",
            AppIcon::Refresh => "refresh.svg",
            AppIcon::Printer => "printer.svg",
            AppIcon::Palette => "palette.svg",
            AppIcon::Pulse => "pulse.svg",
            AppIcon::Update => "update.svg",
            AppIcon::Open => "open.svg",
            AppIcon::Rotate => "rotate.svg",
            AppIcon::Check => "check.svg",
            AppIcon::Info => "info.svg",
        }
    }
}

impl IconNamed for AppIcon {
    fn path(self) -> SharedString {
        format!("{PREFIX}{}", self.file()).into()
    }
}

/// The path of one of the drawings below, for `svg().path(..)`.
pub(crate) fn shape(name: &str) -> SharedString {
    format!("{PREFIX}{name}").into()
}

const FILES: &[(&str, &str)] = &[
    ("save.svg", stroke16!("M3 2.5h8l2.5 2.5v8.5H2.5v-11z M5 2.5v3.5h5V2.5 M5 13.5v-4h6v4")),
    ("queue.svg", stroke16!("M3 4h10 M3 8h10 M3 12h6")),
    (
        "settings.svg",
        stroke16!(
            "M13.06 6.43 L14.80 6.83 L14.80 9.17 L13.06 9.57 L12.69 10.47 L13.63 11.98 L11.98 13.63 L10.47 12.69 L9.57 13.06 L9.17 14.80 L6.83 14.80 L6.43 13.06 L5.53 12.69 L4.02 13.63 L2.37 11.98 L3.31 10.47 L2.94 9.57 L1.20 9.17 L1.20 6.83 L2.94 6.43 L3.31 5.53 L2.37 4.02 L4.02 2.37 L5.53 3.31 L6.43 2.94 L6.83 1.20 L9.17 1.20 L9.57 2.94 L10.47 3.31 L11.98 2.37 L13.63 4.02 L12.69 5.53Z M5.9 8 a2.1 2.1 0 1 0 4.2 0 a2.1 2.1 0 1 0 -4.2 0"
        ),
    ),
    ("chevron.svg", stroke16!("M4 6l4 4 4-4")),
    ("close.svg", stroke16!("M4 4l8 8 M12 4l-8 8")),
    ("search.svg", stroke16!("M11.5 7 a4.5 4.5 0 1 0 -9 0 a4.5 4.5 0 1 0 9 0 M10.5 10.5l3 3")),
    ("refresh.svg", stroke16!("M13 8a5 5 0 1 1-1.5-3.6 M13 2.5v2.8h-2.8")),
    (
        "printer.svg",
        stroke16!(
            "M4.5 6V2.5h7V6 M4 6h8a2 2 0 0 1 2 2v2a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z M4.5 10.5h7v3h-7z"
        ),
    ),
    ("palette.svg", stroke16!("M13.5 8 a5.5 5.5 0 1 0 -11 0 a5.5 5.5 0 1 0 11 0 M8 2.5a5.5 5.5 0 0 1 0 11z")),
    ("pulse.svg", stroke16!("M1.5 8.5h3l2-5 3 9 2-4h3")),
    ("update.svg", stroke16!("M8 2.5v7.5 M4.75 6.75 8 10l3.25-3.25 M2.5 11v2.5h11V11")),
    ("open.svg", stroke16!("M2 4.5V12.5h12V6H8L6.5 4.5z")),
    ("rotate.svg", stroke16!("M3 8a5 5 0 1 0 1.5-3.6 M3 2.5v2.8h2.8")),
    ("check.svg", stroke16!("M3.5 8.5l3 3 6-7")),
    ("info.svg", stroke16!("M14 8 a6 6 0 1 0 -12 0 a6 6 0 1 0 12 0 M8 7.2v3.8 M8 5v0.01")),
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
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        gpui_kit::assets::Assets.list(path)
    }
}

/// The app icon choices in Appearance, as their PNG files.
pub(crate) const ICON_CHOICES: [(&str, &[u8]); 4] = [
    ("Little printer", include_bytes!("../icons/choices/cube.png")),
    ("Curl", include_bytes!("../icons/choices/curl.png")),
    ("Ribbon", include_bytes!("../icons/choices/ribbon.png")),
    ("Air roll", include_bytes!("../icons/choices/roll.png")),
];
