//! Fluent building blocks the pages share: the type ramp, cards and setting cards, badges, pills
//! and info bars, the segmented control with its sliding selection, subtle icon buttons, the
//! printer light and the brand mark.

use std::rc::Rc;

use gpui_kit::component::input::{InputState, NumberInput};
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, ElementId, Entity, FontWeight, Hsla, SharedString, Stateful, Window, div, px, svg,
};

use super::motion::{self, Track};
use crate::assets::{AppIcon, shape};
use crate::theme::{BODY, COMPACT, CONTROL, CONTROL_TEXT, Palette, SMALL, SUBTITLE, TITLE, Tone, dp};

// ---------------------------------------------------------------- text

/// A page's title, in the display optical size.
pub(crate) fn page_title(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .font_family(crate::theme::display_font())
        .text_size(dp(TITLE))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.ink)
        .child(text.into())
}

/// A card's or section's title.
pub(crate) fn heading(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(SUBTITLE)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

pub(crate) fn strong(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(BODY)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

pub(crate) fn body(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(BODY)).text_color(p.ink).child(text.into())
}

pub(crate) fn muted(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(BODY)).text_color(p.ink_muted).child(text.into())
}

pub(crate) fn small(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(SMALL)).text_color(p.ink_muted).child(text.into())
}

pub(crate) fn hint(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(SMALL)).text_color(p.ink_faint).child(text.into())
}

/// The label over a field.
pub(crate) fn field_label(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().text_size(dp(SMALL)).font_weight(FontWeight::MEDIUM).text_color(p.ink_muted).child(text.into())
}

/// A field with its label, and optionally its current value on the right of the label.
pub(crate) fn field_group(
    label: impl Into<SharedString>,
    value: Option<SharedString>,
    child: impl IntoElement,
    p: &Palette,
) -> Div {
    v_flex()
        .gap(dp(6.))
        .min_w(px(0.))
        .child(
            h_flex().justify_between().child(field_label(label, p)).when_some(value, |row, value| {
                row.child(div().text_size(dp(SMALL)).text_color(p.ink_faint).child(value))
            }),
        )
        .child(child)
}

pub(crate) fn icon(name: AppIcon, size: f32, color: Hsla) -> impl IntoElement {
    svg().path(gpui_kit::component::IconNamed::path(name)).size(dp(size)).flex_none().text_color(color)
}

pub(crate) fn app_icon(name: AppIcon) -> gpui_kit::component::Icon {
    gpui_kit::component::Icon::new(name)
}

// ---------------------------------------------------------------- surfaces

/// A card: Fluent's translucent layer over the window, with a hairline edge.
pub(crate) fn card(p: &Palette) -> Div {
    v_flex().rounded(dp(8.)).border_1().border_color(p.stroke).bg(p.layer)
}

/// A titled card with its content padded: one group of settings or facts.
pub(crate) fn panel(title: Option<SharedString>, p: &Palette) -> Div {
    card(p).px(dp(16.)).py(dp(14.)).gap(dp(12.)).when_some(title, |d, title| d.child(strong(title, p)))
}

/// The label over a group of cards, as Windows Settings writes one.
pub(crate) fn section_label(text: impl Into<SharedString>, p: &Palette) -> Div {
    div().pt(dp(8.)).text_size(dp(14.)).font_weight(FontWeight::SEMIBOLD).text_color(p.ink).child(text.into())
}

/// The head of a setting: its icon, title and description. Controls go after it.
pub(crate) fn setting_head(
    name: AppIcon,
    title: impl Into<SharedString>,
    description: Option<SharedString>,
    p: &Palette,
) -> Div {
    h_flex().min_h(dp(64.)).px(dp(16.)).py(dp(12.)).gap(dp(16.)).child(icon(name, 20., p.ink)).child(
        v_flex()
            .flex_1()
            .min_w(px(0.))
            .gap(px(1.))
            .child(body(title, p))
            .when_some(description, |d, text| d.child(small(text, p))),
    )
}

/// A setting on a card of its own, as Windows Settings draws one.
pub(crate) fn setting_card(
    name: AppIcon,
    title: impl Into<SharedString>,
    description: Option<SharedString>,
    p: &Palette,
) -> Div {
    setting_head(name, title, description, p).rounded(dp(8.)).border_1().border_color(p.stroke).bg(p.layer)
}

pub(crate) fn separator(p: &Palette) -> Div {
    div().w_full().h(px(1.)).flex_none().bg(p.stroke)
}

pub(crate) fn vertical_separator(height: f32, p: &Palette) -> Div {
    div().w(px(1.)).h(dp(height)).flex_none().bg(p.stroke)
}

/// A box of monospaced text, scrolling on its own.
pub(crate) fn code_box(id: impl Into<ElementId>, height: f32, p: &Palette, mono: SharedString) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .h(dp(height))
        .overflow_y_scroll()
        .rounded(dp(4.))
        .border_1()
        .border_color(p.stroke)
        .bg(p.field)
        .p(dp(10.))
        .font_family(mono)
        .text_size(dp(12.))
        .text_color(p.ink)
}

pub(crate) fn fact_row(key: &str, value: String, mono: Option<SharedString>, p: &Palette) -> Div {
    h_flex()
        .items_start()
        .gap(dp(14.))
        .py(dp(3.))
        .child(div().w(dp(140.)).flex_none().text_color(p.ink_muted).child(key.to_owned()))
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .text_color(p.ink)
                .when_some(mono, |d, family| d.font_family(family).text_size(dp(12.)))
                .child(value),
        )
}

// ---------------------------------------------------------------- status pieces

/// A small coloured label: a job state, a support level.
pub(crate) fn badge(text: impl Into<SharedString>, tone: Tone, p: &Palette) -> Div {
    div()
        .flex_none()
        .px(dp(8.))
        .h(dp(20.))
        .flex()
        .items_center()
        .rounded(dp(10.))
        .bg(p.tone_bg(tone))
        .text_color(p.tone_ink(tone))
        .text_size(dp(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .whitespace_nowrap()
        .child(text.into())
}

/// A raised pill in the status bar, optionally led by a coloured dot.
pub(crate) fn pill(
    id: impl Into<ElementId>,
    dot: Option<Hsla>,
    text: impl Into<SharedString>,
    p: &Palette,
) -> Stateful<Div> {
    h_flex()
        .id(id)
        .flex_none()
        .h(COMPACT)
        .px(dp(8.))
        .gap(dp(6.))
        .rounded(dp(4.))
        .border_1()
        .border_color(p.stroke)
        .bg(p.layer_strong)
        .text_size(dp(SMALL))
        .text_color(p.ink_muted)
        .whitespace_nowrap()
        .when_some(dot, |d, color| d.child(div().size(dp(7.)).rounded(dp(4.)).bg(color)))
        .child(text.into())
}

/// Fluent's info bar: a tinted box with the tone's icon, a bold title and a sentence.
pub(crate) fn note(label: impl Into<SharedString>, text: impl Into<SharedString>, tone: Tone, p: &Palette) -> Div {
    let glyph = match tone {
        Tone::Good => AppIcon::Check,
        Tone::Warn | Tone::Bad => AppIcon::Alert,
        Tone::Neutral | Tone::Active => AppIcon::Info,
    };
    let ink = if tone == Tone::Neutral { p.ink_muted } else { p.tone_ink(tone) };
    h_flex()
        .w_full()
        .items_start()
        .gap(dp(10.))
        .px(dp(12.))
        .py(dp(10.))
        .rounded(dp(4.))
        .border_1()
        .border_color(p.stroke)
        .bg(p.tone_bg(tone))
        .child(div().pt(px(1.)).child(icon(glyph, 16., ink)))
        .child(
            v_flex()
                .flex_1()
                .min_w(px(0.))
                .gap(dp(2.))
                .text_color(p.ink)
                .child(div().font_weight(FontWeight::SEMIBOLD).child(label.into()))
                .child(div().child(text.into())),
        )
}

/// Fluent's progress bar: a 3 px bar over a hairline track, `progress` from 0 to 1.
pub(crate) fn progress_bar(progress: f32, p: &Palette) -> Div {
    div()
        .relative()
        .h(dp(3.))
        .w_full()
        .child(div().absolute().left_0().right_0().top(px(1.)).h(px(1.)).bg(p.ink_faint.opacity(0.6)))
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .h_full()
                .rounded(dp(2.))
                .bg(p.accent)
                .w(gpui_kit::relative(progress.clamp(0.0, 1.0))),
        )
}

// ---------------------------------------------------------------- controls

pub(crate) type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of choices in a trough. The chosen one is raised, and the raised face slides to a new
/// choice rather than jumping.
#[allow(clippy::too_many_arguments)]
pub(crate) fn segmented(
    id: &'static str,
    options: &[&str],
    current: usize,
    fill: bool,
    p: &Palette,
    window: &mut Window,
    cx: &mut App,
    on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let on_select: OnSelect = Rc::new(on_select);
    let track = Track::of((id, 0usize), window, cx);
    let mark = motion::mark(&track, current, (id, "mark"), window, cx);
    let p2 = *p;
    h_flex()
        .relative()
        .flex_none()
        .h(CONTROL)
        .p(dp(2.))
        .gap(dp(2.))
        .rounded(dp(6.))
        .bg(p.control)
        .border_1()
        .border_color(p.stroke)
        .when(fill, |row| row.w_full())
        .child(motion::probe(&track, None))
        .when_some(mark, |row, at| {
            row.child(
                div()
                    .absolute()
                    .left(at.origin.x)
                    .top(at.origin.y)
                    .w(at.size.width)
                    .h(at.size.height)
                    .rounded(dp(4.))
                    .border_1()
                    .border_color(p.stroke)
                    .bg(p.control_checked),
            )
        })
        .children(options.iter().enumerate().map(|(index, label)| {
            let chosen = index == current;
            let on_select = on_select.clone();
            div()
                .id((id, index))
                .relative()
                .when(fill, |d| d.flex_1())
                .h_full()
                .px(dp(if fill { 6. } else { 12. }))
                .flex()
                .items_center()
                .justify_center()
                .rounded(dp(4.))
                .text_size(CONTROL_TEXT)
                .whitespace_nowrap()
                .cursor_pointer()
                .role(gpui_kit::Role::RadioButton)
                .aria_label(label.to_string())
                .aria_selected(chosen)
                .child(motion::probe(&track, Some(index)))
                // Before the first layout there is no sliding face yet.
                .when(chosen && mark.is_none(), |d| d.bg(p2.control_checked))
                .when(chosen, |d| d.text_color(p2.ink).font_weight(FontWeight::MEDIUM))
                .when(!chosen, |d| d.text_color(p2.ink_muted).hover(move |s| s.text_color(p2.ink).bg(p2.hover)))
                .on_click(move |_, window, cx| on_select(index, window, cx))
                .child(label.to_string())
        }))
}

/// A number field at the control height. `NumberInput` grows along its parent's main axis, so it
/// gets a row of its own: in a column it would grow to its content's height and stand taller than
/// the controls beside it.
pub(crate) fn number_field(state: &Entity<InputState>) -> Div {
    h_flex().child(NumberInput::new(state))
}

/// A blank receipt with grey lines pulsing where the text will be, while a preview renders.
pub(crate) fn skeleton_receipt(p: &Palette) -> Div {
    let line = |width: f32| Skeleton::new().h(dp(12.)).w(gpui_kit::relative(width)).rounded(dp(3.));
    div().size_full().flex().justify_center().pt(dp(24.)).child(
        v_flex()
            .w(dp(300.))
            .p(dp(20.))
            .gap(dp(14.))
            .bg(p.paper)
            .shadow(vec![gpui_kit::BoxShadow::new(px(0.), dp(2.), p.shadow).blur_radius(dp(10.))])
            .child(line(0.7).h(dp(18.)))
            .child(line(0.95))
            .child(line(0.85))
            .child(line(0.6))
            .child(line(0.9))
            .child(line(0.4)),
    )
}

/// A row of grey shapes pulsing where a found printer will be listed.
pub(crate) fn skeleton_row() -> Div {
    h_flex()
        .gap(dp(14.))
        .px(dp(16.))
        .py(dp(14.))
        .child(Skeleton::new().size(dp(28.)).rounded(dp(6.)))
        .child(
            v_flex()
                .flex_1()
                .gap(dp(8.))
                .child(Skeleton::new().h(dp(12.)).w(dp(160.)).rounded(dp(3.)))
                .child(Skeleton::new().h(dp(10.)).w(dp(240.)).rounded(dp(3.)).secondary()),
        )
        .child(Skeleton::new().h(CONTROL).w(dp(72.)).rounded(dp(4.)).secondary())
}

/// A choice drawn as a pill with a colour dot (the accent choices).
pub(crate) fn swatch(id: impl Into<ElementId>, label: &str, dot: Hsla, chosen: bool, p: &Palette) -> Stateful<Div> {
    let p2 = *p;
    h_flex()
        .id(id)
        .h(CONTROL)
        .pl(dp(8.))
        .pr(dp(12.))
        .gap(dp(8.))
        .rounded_full()
        .text_size(CONTROL_TEXT)
        .cursor_pointer()
        .border_1()
        .border_color(if chosen { p.accent } else { p.stroke_strong })
        .bg(if chosen { p.accent_soft } else { p.control })
        .when(!chosen, |d| d.hover(move |s| s.bg(p2.control_hover)))
        .role(gpui_kit::Role::RadioButton)
        .aria_label(label.to_owned())
        .aria_selected(chosen)
        .child(
            div()
                .size(dp(16.))
                .rounded(dp(8.))
                .border_1()
                .border_color(gpui_kit::hsla(0., 0., 0., 0.14))
                .bg(dot)
                .flex()
                .items_center()
                .justify_center()
                .when(chosen, |d| d.child(icon(AppIcon::Check, 11., gpui_kit::white()))),
        )
        .child(
            div()
                .font_weight(if chosen { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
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
        .size(dp(size))
        .when(paper, |d| {
            d.child(svg().path(shape("light-paper.svg")).absolute().inset_0().size(dp(size)).text_color(p.paper)).child(
                svg()
                    .path(shape("light-paper-edge.svg"))
                    .absolute()
                    .inset_0()
                    .size(dp(size))
                    .text_color(p.stroke_strong),
            )
        })
        .child(
            div()
                .absolute()
                .left(dp(5. * u))
                .top(dp(14. * u))
                .w(dp(30. * u))
                .h(dp(22. * u))
                .rounded(dp(8. * u))
                .bg(p.ink),
        )
        .child(
            div()
                .absolute()
                .left(dp(11. * u))
                .top(dp(15.5 * u))
                .w(dp(18. * u))
                .h(dp(2.4 * u))
                .rounded(dp(1.2 * u))
                .bg(p.window_solid.opacity(0.55)),
        )
        .child(
            div()
                .absolute()
                .left(dp(25.5 * u))
                .top(dp(26. * u))
                .size(dp(6. * u))
                .rounded(dp(3. * u))
                .bg(p.light_dot(light)),
        )
}

/// The title row's logo: a one-colour version of the chosen app icon on the accent colour.
pub(crate) fn brand_mark(icon: usize, size: f32, p: &Palette) -> Div {
    let inner = size * 22. / 28.;
    let inset = (size - inner) / 2.;
    let layer = |name: &str, color: Hsla| -> AnyElement {
        svg()
            .path(shape(name))
            .absolute()
            .left(dp(inset))
            .top(dp(inset))
            .size(dp(inner))
            .text_color(color)
            .into_any_element()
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
    div().relative().flex_none().size(dp(size)).rounded(dp(size * 0.27)).bg(p.accent).children(layers)
}
