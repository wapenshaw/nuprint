//! Design tokens: neutral surfaces, one accent and light/dark pairs, and their mapping onto
//! gpui-component's theme so its controls match.

use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{App, Global, Hsla, Rgba, WindowAppearance, rgb, rgba};

/// Accent palettes, by the index saved in the preferences: indigo, coral, ocean, teal, pink.
/// Pink, the default, came last so saved choices keep their index.
pub(crate) const ACCENT_NAMES: [(&str, usize); 5] =
    [("Pink", 4), ("Indigo", 0), ("Coral", 1), ("Ocean", 2), ("Teal", 3)];
pub(crate) const DEFAULT_ACCENT: usize = 4;

const ACCENT_LIGHT: [u32; 5] = [0x4f5bd5, 0xcf4f2c, 0x1f6fd1, 0x0d8a7c, 0xc7346a];
const ACCENT_DARK: [u32; 5] = [0x6470f3, 0xff7a59, 0x2f84e8, 0x2dd4bf, 0xf06f92];
const ACCENT_HOVER_LIGHT: [u32; 5] = [0x4350c4, 0xb94322, 0x1a61b8, 0x0a786b, 0xb02a5c];
const ACCENT_HOVER_DARK: [u32; 5] = [0x7682ff, 0xff8f73, 0x4593f0, 0x4ee0ce, 0xff86a6];
const ACCENT_INK_DARK: [u32; 5] = [0xffffff, 0x230d06, 0xffffff, 0x032421, 0x2a0a16];
const ACCENT_TEXT_LIGHT: [u32; 5] = [0x4450c8, 0xb8431f, 0x1a63bd, 0x0b7a6e, 0xb02a5c];
const ACCENT_TEXT_DARK: [u32; 5] = [0xa3abff, 0xffa48c, 0x7dbbff, 0x6ee9d8, 0xff9dba];
const ACCENT_SOFT_LIGHT: [u32; 5] = [0xeceefdff, 0xfdece6ff, 0xe7f0fcff, 0xe3f5f2ff, 0xfdeaf1ff];
const ACCENT_SOFT_DARK: [u32; 5] = [0x6470f32e, 0xff7a5929, 0x2f84e82e, 0x2dd4bf26, 0xf06f9229];

/// Appearance mode as saved in the preferences.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mode {
    System,
    Light,
    Dark,
}

impl Mode {
    pub(crate) const ALL: [(Mode, &'static str); 3] =
        [(Mode::System, "Match system"), (Mode::Light, "Light"), (Mode::Dark, "Dark")];

    pub(crate) fn from_index(index: i32) -> Self {
        match index {
            1 => Mode::Light,
            2 => Mode::Dark,
            _ => Mode::System,
        }
    }

    pub(crate) fn index(self) -> i32 {
        match self {
            Mode::System => 0,
            Mode::Light => 1,
            Mode::Dark => 2,
        }
    }
}

/// How a badge, note or status line is coloured.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Tone {
    #[default]
    Neutral,
    Active,
    Good,
    Warn,
    Bad,
}

/// The app's colours for the current mode and accent.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Palette {
    pub(crate) dark: bool,
    pub(crate) bg: Hsla,
    pub(crate) surface: Hsla,
    pub(crate) surface_2: Hsla,
    pub(crate) surface_3: Hsla,
    pub(crate) raised: Hsla,
    pub(crate) field: Hsla,
    pub(crate) line: Hsla,
    pub(crate) line_strong: Hsla,
    pub(crate) ink: Hsla,
    pub(crate) ink_muted: Hsla,
    pub(crate) ink_faint: Hsla,
    pub(crate) accent: Hsla,
    pub(crate) accent_hover: Hsla,
    pub(crate) accent_ink: Hsla,
    pub(crate) accent_text: Hsla,
    pub(crate) accent_soft: Hsla,
    pub(crate) good_bg: Hsla,
    pub(crate) good_ink: Hsla,
    pub(crate) warn_bg: Hsla,
    pub(crate) warn_ink: Hsla,
    pub(crate) bad_bg: Hsla,
    pub(crate) bad_ink: Hsla,
    pub(crate) active_bg: Hsla,
    pub(crate) active_ink: Hsla,
    pub(crate) danger: Hsla,
    pub(crate) danger_hover: Hsla,
    pub(crate) paper: Hsla,
    pub(crate) desk: Hsla,
    pub(crate) slot: Hsla,
    pub(crate) slot_lip: Hsla,
    pub(crate) scrim: Hsla,
    pub(crate) shadow: Hsla,
    /// The printer lights: ready, attention, fault.
    pub(crate) light_good: Hsla,
    pub(crate) light_warn: Hsla,
    pub(crate) light_bad: Hsla,
}

impl Global for Palette {}

fn c(rgb_hex: u32) -> Hsla {
    rgb(rgb_hex).into()
}

fn ca(rgba_hex: u32) -> Hsla {
    rgba(rgba_hex).into()
}

impl Palette {
    pub(crate) fn new(dark: bool, accent: usize) -> Self {
        let accent = accent.min(4);
        let pick = |light: u32, dark_value: u32| if dark { c(dark_value) } else { c(light) };
        let pick_a = |light: u32, dark_value: u32| if dark { ca(dark_value) } else { ca(light) };
        Self {
            dark,
            bg: pick(0xf3f4f7, 0x101217),
            surface: pick(0xffffff, 0x181b22),
            surface_2: pick(0xf0f2f6, 0x20242d),
            surface_3: pick(0xe5e8ee, 0x2a2f3a),
            raised: pick(0xffffff, 0x323845),
            field: pick(0xffffff, 0x13161c),
            line: pick(0xe2e5eb, 0x272c36),
            line_strong: pick(0xcdd2db, 0x363c49),
            ink: pick(0x1b1f27, 0xe8eaf0),
            ink_muted: pick(0x5f6676, 0x9da4b4),
            ink_faint: pick(0x8a91a0, 0x6f7686),
            accent: Self::accent_of(dark, accent),
            accent_hover: pick(ACCENT_HOVER_LIGHT[accent], ACCENT_HOVER_DARK[accent]),
            accent_ink: if dark { c(ACCENT_INK_DARK[accent]) } else { c(0xffffff) },
            accent_text: pick(ACCENT_TEXT_LIGHT[accent], ACCENT_TEXT_DARK[accent]),
            accent_soft: pick_a(ACCENT_SOFT_LIGHT[accent], ACCENT_SOFT_DARK[accent]),
            good_bg: pick_a(0xe6f6ecff, 0x22c55e24),
            good_ink: pick(0x15643a, 0x86e2ad),
            warn_bg: pick_a(0xfdf3daff, 0xf59e0b24),
            warn_ink: pick(0x855600, 0xf8cf72),
            bad_bg: pick_a(0xfde8e7ff, 0xef444426),
            bad_ink: pick(0xa51d1d, 0xfca7a7),
            active_bg: pick_a(0xe7effcff, 0x3b82f629),
            active_ink: pick(0x1d4f9c, 0x9cc6ff),
            danger: pick(0xd03030, 0xe5484d),
            danger_hover: pick(0xb82626, 0xf0646a),
            paper: c(0xffffff),
            desk: pick(0xe8eaef, 0x0b0d11),
            slot: pick(0x1d2027, 0x05060a),
            slot_lip: pick(0x4a505d, 0x3a404d),
            scrim: ca(0x080a0e8c),
            shadow: pick_a(0x1418211a, 0x00000066),
            light_good: c(0x30b158),
            light_warn: c(0xe0a020),
            light_bad: c(0xe5484d),
        }
    }

    /// Any accent's colour in this mode, for the accent choices in Appearance.
    pub(crate) fn accent_of(dark: bool, index: usize) -> Hsla {
        let index = index.min(4);
        if dark { c(ACCENT_DARK[index]) } else { c(ACCENT_LIGHT[index]) }
    }

    pub(crate) fn tone_bg(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.surface_2,
            Tone::Active => self.active_bg,
            Tone::Good => self.good_bg,
            Tone::Warn => self.warn_bg,
            Tone::Bad => self.bad_bg,
        }
    }

    pub(crate) fn tone_ink(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.ink_muted,
            Tone::Active => self.active_ink,
            Tone::Good => self.good_ink,
            Tone::Warn => self.warn_ink,
            Tone::Bad => self.bad_ink,
        }
    }

    /// The words beside a printer light; busy uses the accent.
    pub(crate) fn light_ink(&self, tone: Tone) -> Hsla {
        if tone == Tone::Active { self.accent_text } else { self.tone_ink(tone) }
    }

    /// The light itself.
    pub(crate) fn light_dot(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.line_strong,
            Tone::Active => self.accent,
            Tone::Good => self.light_good,
            Tone::Warn => self.light_warn,
            Tone::Bad => self.light_bad,
        }
    }
}

pub(crate) fn palette(cx: &App) -> &Palette {
    cx.global::<Palette>()
}

/// Whether the window should be dark for this mode and the system's appearance.
pub(crate) fn is_dark(mode: Mode, appearance: WindowAppearance) -> bool {
    match mode {
        Mode::Light => false,
        Mode::Dark => true,
        Mode::System => matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark),
    }
}

/// The platform's usual monospace font.
fn mono_family() -> &'static str {
    if cfg!(windows) {
        let fonts =
            std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
        if fonts.join("CascadiaMono.ttf").exists() { "Cascadia Mono" } else { "Consolas" }
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    }
}

/// Make `palette` current and dress gpui-component's controls in it.
pub(crate) fn apply(palette: Palette, cx: &mut App) {
    cx.set_global(palette);
    Theme::change(if palette.dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    let p = palette;
    let white: Hsla = c(0xffffff);
    let transparent: Hsla = Rgba { r: 0., g: 0., b: 0., a: 0. }.into();
    Theme::update(cx, |theme| {
        theme.font_size = gpui_kit::px(14.);
        theme.mono_font_family = mono_family().into();
        theme.mono_font_size = gpui_kit::px(12.5);
        theme.radius = gpui_kit::px(8.);
        theme.radius_lg = gpui_kit::px(14.);
        let t = &mut theme.colors;
        t.background = p.surface;
        t.foreground = p.ink;
        t.border = p.line_strong;
        t.input = p.line_strong;
        t.ring = p.accent;
        t.caret = p.accent;
        t.selection = p.accent_soft;
        t.muted = p.surface_2;
        t.muted_foreground = p.ink_muted;
        t.accent = p.surface_2;
        t.accent_foreground = p.ink;
        t.popover = if p.dark { p.raised } else { p.surface };
        t.popover_foreground = p.ink;
        t.overlay = p.scrim;
        t.primary = p.accent;
        t.primary_hover = p.accent_hover;
        t.primary_active = p.accent_hover;
        t.primary_foreground = p.accent_ink;
        t.button_primary = p.accent;
        t.button_primary_hover = p.accent_hover;
        t.button_primary_active = p.accent_hover;
        t.button_primary_foreground = p.accent_ink;
        t.secondary = p.surface_2;
        t.secondary_hover = p.surface_3;
        t.secondary_active = p.surface_3;
        t.secondary_foreground = p.ink;
        t.button = p.surface_2;
        t.button_hover = p.surface_3;
        t.button_active = p.surface_3;
        t.button_foreground = p.ink;
        t.button_secondary = p.surface_2;
        t.button_secondary_hover = p.surface_3;
        t.button_secondary_active = p.surface_3;
        t.button_secondary_foreground = p.ink;
        t.danger = p.danger;
        t.danger_hover = p.danger_hover;
        t.danger_active = p.danger_hover;
        t.danger_foreground = white;
        t.button_danger = p.danger;
        t.button_danger_hover = p.danger_hover;
        t.button_danger_active = p.danger_hover;
        t.button_danger_foreground = white;
        t.success = p.good_ink;
        t.warning = p.warn_ink;
        t.info = p.active_ink;
        t.list = transparent;
        t.list_hover = p.surface_2;
        t.list_active = p.accent_soft;
        t.list_active_border = p.accent;
        t.slider_bar = p.accent;
        t.slider_thumb = white;
        t.switch = p.line_strong;
        t.progress_bar = p.accent;
        t.link = p.accent_text;
        t.link_hover = p.accent_hover;
        t.link_active = p.accent_hover;
    });
}
