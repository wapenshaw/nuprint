//! Small pieces the screens share: text styles, badges, notes, the segmented control, the printer
//! light and the brand mark.

use std::rc::Rc;

use gpui_kit::component::{Icon, IconNamed, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, BoxShadow, Div, FontWeight, Hsla, SharedString, Stateful, Window, div, px, svg};

use crate::assets::{AppIcon, shape};
use crate::theme::{Palette, Tone};

// ---------------------------------------------------------------- text

pub(crate) const BODY: f32 = 14.;
pub(crate) const SMALL: f32 = 13.;
pub(crate) const HINT: f32 = 12.;
pub(crate) const LABEL: f32 = 12.5;

/// Section headings in the panes.
pub(crate) fn heading(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

/// The title of a settings page.
pub(crate) fn page_title(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(20.)).font_weight(FontWeight::BOLD).text_color(p.ink).child(text.into())
}

pub(crate) fn sub_heading(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(BODY)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

pub(crate) fn strong(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(BODY)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

pub(crate) fn body(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(BODY)).text_color(p.ink).child(text.into())
}

pub(crate) fn muted(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(BODY)).text_color(p.ink_muted).child(text.into())
}

pub(crate) fn small(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(SMALL)).text_color(p.ink_muted).child(text.into())
}

pub(crate) fn hint(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(HINT)).text_color(p.ink_faint).child(text.into())
}

/// The label over a field.
pub(crate) fn field_label(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(px(LABEL)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink_muted).child(text.into())
}

/// A field with its label, and optionally its current value on the right of the label.
pub(crate) fn field_group(
    label: impl Into<SharedString>,
    value: Option<SharedString>,
    child: impl IntoElement,
    p: &Palette,
) -> Div {
    v_flex()
        .gap(px(6.))
        .min_w(px(0.))
        .child(
            h_flex().justify_between().child(field_label(label, p)).when_some(value, |row, value| {
                row.child(div().text_size(px(LABEL)).text_color(p.ink_faint).child(value))
            }),
        )
        .child(child)
}

pub(crate) fn icon(name: AppIcon, size: f32, color: Hsla) -> impl IntoElement {
    svg().path(name.path()).size(px(size)).flex_none().text_color(color)
}

pub(crate) fn app_icon(name: AppIcon) -> Icon {
    Icon::new(name)
}

// ---------------------------------------------------------------- status pieces

/// A small coloured label: a job state, a support level.
pub(crate) fn badge(text: impl Into<SharedString>, tone: Tone, p: &Palette) -> Div {
    div()
        .flex_none()
        .px(px(8.))
        .py(px(1.))
        .rounded(px(999.))
        .bg(p.tone_bg(tone))
        .text_color(p.tone_ink(tone))
        .text_size(px(11.5))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(text.into())
}

/// A tinted box with a bold label and a sentence.
pub(crate) fn note(label: impl Into<SharedString>, text: impl Into<SharedString>, tone: Tone, p: &Palette) -> Div {
    let ink = if tone == Tone::Neutral { p.ink } else { p.tone_ink(tone) };
    div()
        .w_full()
        .px(px(12.))
        .py(px(9.))
        .rounded(px(8.))
        .bg(p.tone_bg(tone))
        .text_size(px(SMALL))
        .text_color(ink)
        .child(div().child(div().font_weight(FontWeight::BOLD).child(label.into())).child(div().child(text.into())))
}

pub(crate) fn separator(p: &Palette) -> Div {
    div().w_full().h(px(1.)).flex_none().bg(p.line)
}

pub(crate) fn vertical_separator(height: f32, p: &Palette) -> Div {
    div().w(px(1.)).h(px(height)).flex_none().bg(p.line)
}

/// A progress bar, `progress` from 0 to 1.
pub(crate) fn progress_bar(progress: f32, p: &Palette) -> Div {
    div()
        .h(px(6.))
        .w_full()
        .rounded(px(3.))
        .bg(p.surface_3)
        .child(div().h_full().rounded(px(3.)).bg(p.accent).w(gpui_kit::relative(progress.clamp(0.0, 1.0))))
}

/// A settings card.
pub(crate) fn panel(title: Option<SharedString>, p: &Palette) -> Div {
    v_flex()
        .w_full()
        .gap(px(10.))
        .px(px(18.))
        .py(px(16.))
        .rounded(px(12.))
        .border_1()
        .border_color(p.line)
        .bg(p.surface)
        .when_some(title, |panel, title| panel.child(sub_heading(title, p)))
}

/// A box of monospaced text, scrolling on its own.
pub(crate) fn code_box(
    id: impl Into<gpui_kit::ElementId>,
    height: f32,
    p: &Palette,
    mono: SharedString,
) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .h(px(height))
        .overflow_y_scroll()
        .rounded(px(8.))
        .border_1()
        .border_color(p.line)
        .bg(p.field)
        .p(px(10.))
        .font_family(mono)
        .text_size(px(12.5))
        .text_color(p.ink)
}

pub(crate) fn fact_row(key: &str, value: String, mono: Option<SharedString>, p: &Palette) -> Div {
    h_flex()
        .items_start()
        .gap(px(14.))
        .child(div().w(px(140.)).flex_none().text_size(px(BODY)).text_color(p.ink_muted).child(key.to_owned()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_color(p.ink)
                .text_size(px(if mono.is_some() { 12.5 } else { BODY }))
                .when_some(mono, |d, family| d.font_family(family))
                .child(value),
        )
}

// ---------------------------------------------------------------- segmented control

pub(crate) type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of choices in a trough; the chosen one is raised.
pub(crate) fn segmented(
    id: &'static str,
    options: &[&str],
    current: usize,
    fill: bool,
    p: &Palette,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let on_select: OnSelect = Rc::new(on_select);
    let raised = vec![
        BoxShadow::new(
            px(0.),
            px(1.),
            if p.dark { gpui_kit::hsla(0., 0., 0., 0.45) } else { gpui_kit::hsla(0., 0., 0., 0.12) },
        )
        .blur_radius(px(1.5)),
    ];
    h_flex()
        .p(px(3.))
        .gap(px(2.))
        .rounded(px(9.))
        .bg(p.surface_2)
        .border_1()
        .border_color(p.line)
        .when(fill, |row| row.w_full())
        .children(options.iter().enumerate().map(|(index, label)| {
            let chosen = index == current;
            let on_select = on_select.clone();
            div()
                .id((id, index))
                .when(fill, |d| d.flex_1())
                .h(px(28.))
                .px(px(10.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .text_size(px(SMALL))
                .whitespace_nowrap()
                .cursor_pointer()
                .when(chosen, |d| {
                    d.bg(if p.dark { p.raised } else { p.surface })
                        .text_color(p.ink)
                        .font_weight(FontWeight::SEMIBOLD)
                        .shadow(raised.clone())
                })
                .when(!chosen, |d| {
                    d.text_color(p.ink_muted).font_weight(FontWeight::MEDIUM).hover(|s| s.text_color(p.ink))
                })
                .on_click(move |_, window, cx| on_select(index, window, cx))
                .child(label.to_string())
        }))
}

/// A choice drawn as a pill with a colour dot (the accent choices).
pub(crate) fn swatch(
    id: impl Into<gpui_kit::ElementId>,
    label: &str,
    dot: Hsla,
    chosen: bool,
    p: &Palette,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .h(px(34.))
        .pl(px(9.))
        .pr(px(14.))
        .gap(px(8.))
        .rounded(px(17.))
        .cursor_pointer()
        .border(px(if chosen { 2. } else { 1. }))
        .border_color(if chosen { p.accent } else { p.line_strong })
        .when(chosen, |d| d.bg(p.accent_soft))
        .when(!chosen, |d| d.hover(|s| s.bg(p.surface_2)))
        .child(div().size(px(16.)).rounded(px(8.)).border_1().border_color(gpui_kit::hsla(0., 0., 0., 0.12)).bg(dot))
        .child(
            div()
                .text_size(px(BODY))
                .font_weight(if chosen { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                .text_color(if chosen { p.accent_text } else { p.ink })
                .child(label.to_owned()),
        )
}

// ---------------------------------------------------------------- printer light and brand mark

/// A tiny printer whose light shows the last check; paper sticks out when there is paper.
pub(crate) fn printer_light(size: f32, light: Tone, paper: bool, p: &Palette) -> Div {
    let u = size / 40.;
    div()
        .relative()
        .flex_none()
        .size(px(size))
        .when(paper, |d| {
            d.child(svg().path(shape("light-paper.svg")).absolute().inset_0().size(px(size)).text_color(p.paper)).child(
                svg().path(shape("light-paper-edge.svg")).absolute().inset_0().size(px(size)).text_color(p.line_strong),
            )
        })
        .child(
            div()
                .absolute()
                .left(px(5. * u))
                .top(px(14. * u))
                .w(px(30. * u))
                .h(px(22. * u))
                .rounded(px(8. * u))
                .bg(p.ink),
        )
        .child(
            div()
                .absolute()
                .left(px(11. * u))
                .top(px(15.5 * u))
                .w(px(18. * u))
                .h(px(2.4 * u))
                .rounded(px(1.2 * u))
                .bg(p.surface.opacity(0.55)),
        )
        .child(
            div()
                .absolute()
                .left(px(25.5 * u))
                .top(px(26. * u))
                .size(px(6. * u))
                .rounded(px(3. * u))
                .bg(p.light_dot(light)),
        )
}

/// The header logo: a one-colour version of the chosen app icon on the accent colour.
pub(crate) fn brand_mark(icon: usize, p: &Palette) -> Div {
    let layer = |name: &str, color: Hsla| -> AnyElement {
        svg().path(shape(name)).absolute().left(px(3.)).top(px(3.)).size(px(22.)).text_color(color).into_any_element()
    };
    let layers: Vec<AnyElement> = match icon {
        1 => vec![
            layer("brand-1-a.svg", p.accent_ink.opacity(0.72)),
            layer("brand-1-b.svg", p.accent_ink),
            layer("brand-1-c.svg", p.accent),
        ],
        2 => vec![layer("brand-2-a.svg", p.accent_ink)],
        3 => vec![layer("brand-3-a.svg", p.accent_ink)],
        _ => vec![
            layer("brand-0-a.svg", p.accent_ink.opacity(0.72)),
            layer("brand-0-b.svg", p.accent_ink),
            layer("brand-0-c.svg", p.accent),
            layer("brand-0-d.svg", p.accent),
        ],
    };
    div()
        .relative()
        .flex_none()
        .size(px(28.))
        .rounded(px(8.))
        .bg(p.accent)
        .shadow(vec![BoxShadow::new(px(0.), px(1.), p.shadow).blur_radius(px(1.))])
        .children(layers)
}

// ---------------------------------------------------------------- overlays

/// A dimmed layer over the window with `card` centred on it; a click on the dimmed part calls
/// `on_dismiss`.
pub(crate) fn modal(
    id: &'static str,
    card: impl IntoElement,
    p: &Palette,
    on_dismiss: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.))
        .child(
            div()
                .id(id)
                .absolute()
                .inset_0()
                .bg(p.scrim)
                .occlude()
                .on_click(move |_, window, cx| on_dismiss(window, cx)),
        )
        .child(card)
}

/// The card of a modal: surface, edge, radius and a deep shadow.
pub(crate) fn modal_card(p: &Palette) -> Div {
    v_flex()
        .relative()
        .occlude()
        .bg(p.surface)
        .border_1()
        .border_color(p.line)
        .rounded(px(14.))
        .overflow_hidden()
        .shadow(vec![BoxShadow::new(px(0.), px(20.), gpui_kit::hsla(0., 0., 0., 0.35)).blur_radius(px(30.))])
}
