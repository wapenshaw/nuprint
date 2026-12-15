//! Design tokens after Windows 11's Fluent design, as Argus draws it: translucent layers over the
//! window's backdrop, hairline strokes, translucent control faces, the system accent (or one of
//! NuPrint's), and the Fluent motion curves. `apply` dresses gpui-component's controls in them.

use std::sync::LazyLock;
use std::time::Duration;

use gpui_kit::base::Easing;
use gpui_kit::component::{Theme, ThemeMode};
use gpui_kit::{Animation, App, FontFeatures, Global, Hsla, Pixels, WindowAppearance, px, rgb, rgba};

use crate::platform;

/// The accent choices in Appearance, by the index saved in the preferences. Pink is the default;
/// the system accent came last, so earlier saved choices keep their index.
pub(crate) const ACCENT_NAMES: [(&str, usize); 6] =
    [("Pink", 4), ("Indigo", 0), ("Coral", 1), ("Ocean", 2), ("Teal", 3), ("System", 5)];
pub(crate) const SYSTEM_ACCENT: usize = 5;
pub(crate) const DEFAULT_ACCENT: usize = 4;

const ACCENT_LIGHT: [u32; 5] = [0x4f5bd5, 0xcf4f2c, 0x1f6fd1, 0x0d8a7c, 0xc7346a];
const ACCENT_DARK: [u32; 5] = [0x6470f3, 0xff7a59, 0x2f84e8, 0x2dd4bf, 0xf06f92];
const ACCENT_HOVER_LIGHT: [u32; 5] = [0x4350c4, 0xb94322, 0x1a61b8, 0x0a786b, 0xb02a5c];
const ACCENT_HOVER_DARK: [u32; 5] = [0x7682ff, 0xff8f73, 0x4593f0, 0x4ee0ce, 0xff86a6];
const ACCENT_INK_DARK: [u32; 5] = [0xffffff, 0x230d06, 0xffffff, 0x032421, 0x2a0a16];
const ACCENT_TEXT_LIGHT: [u32; 5] = [0x4450c8, 0xb8431f, 0x1a63bd, 0x0b7a6e, 0xb02a5c];
const ACCENT_TEXT_DARK: [u32; 5] = [0xa3abff, 0xffa48c, 0x7dbbff, 0x6ee9d8, 0xff9dba];
/// Windows' default accent, for "System" where the platform has none.
const FLUENT_ACCENT_LIGHT: u32 = 0x0067c0;
const FLUENT_ACCENT_DARK: u32 = 0x4cc2ff;

/// The body text size in pixels. Every other size in the interface is drawn relative to it
/// through [`dp`], so this one value scales the whole window, gpui-component's controls included.
const FONT: f32 = 17.;

/// The sizes below and every `dp` value are in design units: pixels at Argus's 13 px body text,
/// the scale the layout was drawn at.
pub(crate) const BODY: f32 = 13.;
pub(crate) const SMALL: f32 = 12.;
/// Card and section titles.
pub(crate) const SUBTITLE: f32 = 15.;
/// Page titles, in the display optical size.
pub(crate) const TITLE: f32 = 22.;

/// How many pixels one design unit is.
pub(crate) const SCALE: f32 = FONT / BODY;

/// A length in design units, which grows with the body text size.
pub(crate) fn dp(value: f32) -> Pixels {
    px(value * SCALE)
}

/// The height of every control on a page: buttons, inputs, selects, segmented controls and choice
/// pills. gpui-component's medium controls are 2 rem tall and its rem is [`FONT`], so the app's
/// own controls use the same value and line up with them.
pub(crate) const CONTROL: Pixels = px(2. * FONT);
/// The label size inside a control, gpui-component's `text_sm` for medium controls.
pub(crate) const CONTROL_TEXT: Pixels = px(0.875 * FONT);
/// The height of the status bar's compact controls and pills, gpui-component's small controls.
pub(crate) const COMPACT: Pixels = px(1.5 * FONT);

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
    /// The root's fill: transparent over a backdrop, otherwise `window_solid`.
    pub(crate) window: Hsla,
    pub(crate) window_solid: Hsla,
    /// Cards and panes over the window, translucent like Fluent's layer.
    pub(crate) layer: Hsla,
    /// Raised marks on a card: pills, the chosen settings section.
    pub(crate) layer_strong: Hsla,
    /// Menus and pop-overs: opaque, outlined and without a shadow.
    pub(crate) flyout: Hsla,
    pub(crate) dialog: Hsla,
    pub(crate) dialog_footer: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) hover_strong: Hsla,
    pub(crate) press: Hsla,
    pub(crate) stroke: Hsla,
    pub(crate) stroke_strong: Hsla,
    /// Fluent control faces: rest, hovered and chosen.
    pub(crate) control: Hsla,
    pub(crate) control_hover: Hsla,
    pub(crate) control_checked: Hsla,
    /// A well for logs and reports.
    pub(crate) field: Hsla,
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
    pub(crate) danger: Hsla,
    pub(crate) danger_hover: Hsla,
    pub(crate) paper: Hsla,
    /// The preview's desk, opaque under the moving paper.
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

/// One accent's colours in one mode.
struct Accent {
    base: Hsla,
    hover: Hsla,
    ink: Hsla,
    text: Hsla,
    soft: Hsla,
}

impl Accent {
    fn named(dark: bool, index: usize) -> Self {
        let pick = |light: &[u32; 5], dark_value: &[u32; 5]| c(if dark { dark_value[index] } else { light[index] });
        let base = pick(&ACCENT_LIGHT, &ACCENT_DARK);
        Self {
            base,
            hover: pick(&ACCENT_HOVER_LIGHT, &ACCENT_HOVER_DARK),
            ink: if dark { c(ACCENT_INK_DARK[index]) } else { c(0xffffff) },
            text: pick(&ACCENT_TEXT_LIGHT, &ACCENT_TEXT_DARK),
            soft: base.opacity(if dark { 0.17 } else { 0.11 }),
        }
    }

    /// The system accent, in the shade Windows uses on this background. macOS gives one colour,
    /// which is lightened for dark mode and darkened for light mode until text in it reads.
    fn system(dark: bool) -> Self {
        let (light_shade, dark_shade) =
            platform::system_accent().unwrap_or_else(|| (c(FLUENT_ACCENT_LIGHT), c(FLUENT_ACCENT_DARK)));
        let mut base = if dark { dark_shade } else { light_shade };
        base.l = if dark { base.l.max(0.6) } else { base.l.min(0.45) };
        let shift = |by: f32| Hsla { l: (base.l + by).clamp(0., 1.), ..base };
        Self {
            base,
            hover: shift(if dark { 0.06 } else { -0.05 }),
            ink: if dark { Hsla { l: 0.12, s: base.s * 0.9, ..base } } else { c(0xffffff) },
            text: if dark { Hsla { l: base.l.max(0.76), ..base } } else { Hsla { l: base.l.min(0.4), ..base } },
            soft: base.opacity(if dark { 0.17 } else { 0.11 }),
        }
    }
}

impl Palette {
    pub(crate) fn new(dark: bool, accent: usize) -> Self {
        let pick = |light: u32, dark_value: u32| if dark { c(dark_value) } else { c(light) };
        let pick_a = |light: u32, dark_value: u32| if dark { ca(dark_value) } else { ca(light) };
        let accent = Self::accent_set(dark, accent);
        let backdrop = platform::supports_backdrop();
        let window_solid = pick(0xf3f3f3, 0x202020);
        Self {
            dark,
            window: if backdrop { window_solid.opacity(0.) } else { window_solid },
            window_solid,
            layer: pick_a(0xffffff80, 0xffffff09),
            layer_strong: pick_a(0xffffffc7, 0xffffff0f),
            flyout: pick(0xf9f9fb, 0x2b2c31),
            dialog: pick(0xffffff, 0x2b2b2b),
            dialog_footer: pick(0xf3f3f3, 0x202020),
            hover: pick_a(0x0000000a, 0xffffff0b),
            hover_strong: pick_a(0x0000000f, 0xffffff14),
            press: pick_a(0x00000012, 0xffffff08),
            stroke: pick_a(0x00000013, 0xffffff12),
            stroke_strong: pick_a(0x00000024, 0xffffff1f),
            control: pick_a(0xffffffb8, 0xffffff0f),
            control_hover: pick_a(0xf9f9f98c, 0xffffff16),
            control_checked: pick_a(0xffffffff, 0xffffff1f),
            field: pick(0xfbfbfb, 0x1c1c1c),
            ink: pick(0x1b1c22, 0xf1f2f6),
            ink_muted: pick(0x5b5f6d, 0xa9adbb),
            ink_faint: pick(0x8e92a0, 0x7a7e8e),
            accent: accent.base,
            accent_hover: accent.hover,
            accent_ink: accent.ink,
            accent_text: accent.text,
            accent_soft: accent.soft,
            // Fluent's info bar colours.
            good_bg: pick(0xdff6dd, 0x393d1b),
            good_ink: pick(0x0f7b0f, 0x6ccb5f),
            warn_bg: pick(0xfff4ce, 0x433519),
            warn_ink: pick(0x9d5d00, 0xfce100),
            bad_bg: pick(0xfde7e9, 0x442726),
            bad_ink: pick(0xc42b1c, 0xff99a4),
            danger: pick(0xc42b1c, 0xff6a5c),
            danger_hover: pick(0xb0261a, 0xff8476),
            paper: c(0xffffff),
            desk: pick(0xe9e9ed, 0x1b1c1f),
            slot: pick(0x1d2027, 0x05060a),
            slot_lip: pick(0x4a505d, 0x3a404d),
            scrim: pick_a(0x00000047, 0x00000073),
            shadow: pick_a(0x00000030, 0x0000005e),
            light_good: c(0x30b158),
            light_warn: c(0xe0a020),
            light_bad: c(0xe5484d),
        }
    }

    fn accent_set(dark: bool, index: usize) -> Accent {
        if index == SYSTEM_ACCENT { Accent::system(dark) } else { Accent::named(dark, index.min(4)) }
    }

    /// Any accent's colour in this mode, for the accent choices in Appearance.
    pub(crate) fn accent_of(dark: bool, index: usize) -> Hsla {
        Self::accent_set(dark, index).base
    }

    pub(crate) fn tone_bg(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.hover_strong,
            Tone::Active => self.accent_soft,
            Tone::Good => self.good_bg,
            Tone::Warn => self.warn_bg,
            Tone::Bad => self.bad_bg,
        }
    }

    pub(crate) fn tone_ink(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.ink_muted,
            Tone::Active => self.accent_text,
            Tone::Good => self.good_ink,
            Tone::Warn => self.warn_ink,
            Tone::Bad => self.bad_ink,
        }
    }

    /// The light itself.
    pub(crate) fn light_dot(&self, tone: Tone) -> Hsla {
        match tone {
            Tone::Neutral => self.ink_faint,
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

/// Tabular figures, so changing numbers keep their width.
pub(crate) fn tabular() -> FontFeatures {
    static TABULAR: LazyLock<FontFeatures> =
        LazyLock::new(|| FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])));
    TABULAR.clone()
}

/// The display optical size, for page titles and large figures.
pub(crate) fn display_font() -> &'static str {
    platform::fonts().1
}

// ---------------------------------------------------------------- motion

/// Fluent's durations: an exit, a change of state, and a move or an entrance.
pub(crate) const FAST: Duration = Duration::from_millis(83);
pub(crate) const NORMAL: Duration = Duration::from_millis(167);
pub(crate) const SLOW: Duration = Duration::from_millis(250);

/// Fluent's decelerating entrance curve.
pub(crate) fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}

/// Fluent's curve for things moving between two places.
pub(crate) fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}

/// A CSS cubic-bezier timing function sampled at `t`.
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
    // Solve x(s) = t by bisection; these curves are monotonic in x.
    let (mut low, mut high) = (0f32, 1f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.;
        if curve(x1, x2, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    curve(y1, y2, (low + high) / 2.)
}

/// An animation of `duration` on `curve`, or an instant one while the system (or Settings → Appearance)
/// asks for reduced motion.
pub(crate) fn animation(duration: Duration, curve: fn(f32) -> f32, cx: &App) -> Animation {
    let duration = if cx.reduce_motion() { Duration::from_millis(1) } else { duration };
    Animation::new(duration).with_easing(curve)
}

/// The same motion as a gpui-base transition, for values that follow a moving target.
pub(crate) fn transition(duration: Duration, curve: fn(f32) -> f32) -> gpui_kit::base::motion::Transition {
    gpui_kit::base::motion::Transition::new(duration).ease(curve)
}

// ---------------------------------------------------------------- the component theme

/// Make `palette` current and dress gpui-component's controls in it.
pub(crate) fn apply(palette: Palette, cx: &mut App) {
    cx.set_global(palette);
    Theme::change(if palette.dark { ThemeMode::Dark } else { ThemeMode::Light }, None, cx);
    let p = palette;
    let white: Hsla = c(0xffffff);
    let transparent: Hsla = white.opacity(0.);
    Theme::update(cx, |theme| {
        theme.font_family = platform::fonts().0.into();
        // gpui-component sizes its controls in rems of this, so they grow with the text.
        theme.font_size = px(FONT);
        theme.mono_font_family = platform::mono_font().into();
        theme.mono_font_size = px(12. * SCALE);
        // Fluent: 4 px controls, 8 px cards, menus and dialogs.
        theme.radius = px(4. * SCALE);
        theme.radius_lg = px(8. * SCALE);
        // Menus, lists and tooltips are told apart by their fill and outline, not a shadow.
        theme.shadow = false;
        let motion = &mut theme.motion;
        motion.duration_fast = FAST;
        motion.duration_normal = NORMAL;
        motion.duration_slow = SLOW;
        if let (Ok(enter), Ok(exit), Ok(movement)) = (
            Easing::cubic_bezier(0.1, 0.9, 0.2, 1.),
            Easing::cubic_bezier(0.7, 0., 1., 0.5),
            Easing::cubic_bezier(0.33, 0., 0.1, 1.),
        ) {
            motion.easing_enter = enter;
            motion.easing_exit = exit;
            motion.easing_move = movement;
        }
        let t = &mut theme.colors;
        t.background = if p.dark { c(0x2b2b2b) } else { c(0xfdfdfd) };
        t.foreground = p.ink;
        t.border = p.stroke;
        t.input = p.stroke_strong;
        t.ring = p.accent;
        t.caret = p.accent;
        t.selection = p.accent_soft;
        t.muted = p.layer;
        t.muted_foreground = p.ink_muted;
        t.accent = p.hover_strong;
        t.accent_foreground = p.ink;
        t.popover = p.flyout;
        t.popover_foreground = p.ink;
        t.overlay = p.scrim;
        t.group_box = p.layer;
        t.title_bar = transparent;
        t.title_bar_border = transparent;
        t.primary = p.accent;
        t.primary_hover = p.accent_hover;
        t.primary_active = p.accent_hover;
        t.primary_foreground = p.accent_ink;
        t.button_primary = p.accent;
        t.button_primary_hover = p.accent_hover;
        t.button_primary_active = p.accent_hover;
        t.button_primary_foreground = p.accent_ink;
        t.secondary = p.control;
        t.secondary_hover = p.control_hover;
        t.secondary_active = p.press;
        t.secondary_foreground = p.ink;
        t.button = p.control;
        t.button_hover = p.control_hover;
        t.button_active = p.press;
        t.button_foreground = p.ink;
        t.button_secondary = p.control;
        t.button_secondary_hover = p.control_hover;
        t.button_secondary_active = p.press;
        t.button_secondary_foreground = p.ink;
        t.danger = p.danger;
        t.danger_hover = p.danger_hover;
        t.danger_active = p.danger_hover;
        t.danger_foreground = white;
        t.button_danger = p.danger;
        t.button_danger_hover = p.danger_hover;
        t.button_danger_active = p.danger_hover;
        t.button_danger_foreground = if p.dark { c(0x2a0400) } else { white };
        t.success = p.good_ink;
        t.warning = p.warn_ink;
        t.info = p.accent_text;
        t.list = transparent;
        t.list_hover = p.hover;
        t.list_active = p.accent_soft;
        t.list_active_border = p.accent;
        // Matched text in the command search, which defaults to blue.
        t.list_highlight_foreground = p.accent_text;
        t.slider_bar = p.accent;
        t.slider_thumb = white;
        t.switch = p.ink_faint;
        t.switch_thumb = if p.dark { p.window_solid } else { white };
        t.progress_bar = p.accent;
        t.scrollbar = transparent;
        t.scrollbar_thumb = p.ink_faint.opacity(0.5);
        t.scrollbar_thumb_hover = p.ink_muted.opacity(0.7);
        t.link = p.accent_text;
        t.link_hover = p.accent_hover;
        t.link_active = p.accent_hover;
    });
}
