//! The paper preview, drawn as the receipt feeding out of a printer slot onto a desk, with its
//! zoom and Save as PNG in its header and the print bar under it, together on one card.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    BoxShadow, Context, PathBuilder, Window, canvas, div, hsla, img, linear_color_stop, linear_gradient, point, px,
};

use super::motion::{self, Track};
use super::widgets::*;
use super::{GAP, INSPECTOR_WIDTH, PAGE_INSET};
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::View;
use crate::theme::{Palette, SCALE, Tone, dp};

/// Blank paper either side of the print, in dots, and the space around the sheet on the desk.
const MARGIN_DOTS: f32 = 16.;
const DESK_SIDE: f32 = 52.;
const PAPER_TOP: f32 = 22.;

impl NuPrint {
    pub(super) fn render_preview(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let warnings = self.preview.as_ref().map(|pr| pr.result.warnings.clone()).unwrap_or_default();
        let entity = cx.entity().downgrade();
        let zoom =
            segmented("zoom", &["Actual size", "Fit width"], usize::from(self.zoom_fit), false, p, window, cx, {
                move |index, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        this.zoom_fit = index == 1;
                        cx.notify();
                    });
                }
            });
        // A short window keeps some desk visible and scrolls the card instead of squeezing the
        // desk away.
        let preview_card = card(p)
            .w_full()
            .min_h_full()
            .overflow_hidden()
            .child(
                // In a narrow window the zoom and Save as PNG wrap under the title.
                h_flex()
                    .flex_wrap()
                    .min_h(dp(52.))
                    .flex_none()
                    .px(dp(16.))
                    .py(dp(8.))
                    .gap(dp(8.))
                    .child(heading("Paper preview", p))
                    .when(self.rendering, |d| {
                        d.child(Spinner::new().small().color(p.accent)).child(small("Rendering…", p))
                    })
                    .when_some(self.preview.as_ref().filter(|_| !self.rendering), |d, pr| {
                        let r = &pr.result;
                        d.child(div().min_w(px(0.)).truncate().text_color(p.ink_muted).child(format!(
                            "{} × {} dots · {} · {:.0}% ink",
                            r.width,
                            r.height,
                            format_mm(r.length_mm),
                            r.black_ratio * 100.0
                        )))
                    })
                    .child(div().flex_1())
                    .child(zoom)
                    .child(
                        Button::new("save-png")
                            .icon(app_icon(AppIcon::Save))
                            .label("Save as PNG")
                            .disabled(self.preview.is_none())
                            .on_click(cx.listener(|this, _, window, cx| this.save_png(window, cx))),
                    ),
            )
            .when(!warnings.is_empty(), |d| {
                d.child(
                    v_flex()
                        .px(dp(16.))
                        .pb(dp(10.))
                        .gap(dp(6.))
                        .children(warnings.into_iter().map(|w| note("Warning", w, Tone::Warn, p))),
                )
            })
            .child(self.render_desk(p, window, cx))
            .child(self.render_print_bar(p, window, cx));
        div().id("preview-scroll").flex_1().min_w(px(0.)).h_full().overflow_y_scrollbar().child(preview_card)
    }

    /// The receipt on the desk. Sizes are in printer dots times `dot`: one screen pixel at actual
    /// size, scaled to the desk width when fitting. The desk measures itself, so fitting follows
    /// the window as it is resized.
    fn render_desk(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
        let track = Track::of("desk", window, cx);
        let desk = div()
            .relative()
            .flex_1()
            .min_h(dp(160.))
            .overflow_hidden()
            .bg(p.desk)
            .border_t_1()
            .border_color(p.stroke)
            .child(motion::probe(&track, None));
        let Some(preview) = &self.preview else {
            let ink = if self.preview_error { p.bad_ink } else { p.ink_muted };
            return desk.child(
                div()
                    .pt(px(72.))
                    .px(px(40.))
                    .w_full()
                    .text_center()
                    .text_color(ink)
                    .child(self.preview_message.clone()),
            );
        };
        let r = &preview.result;
        let copies = f32::from(self.copies_value(cx).unwrap_or(1));
        let feed_mm = f32::from(self.feed_value(cx).unwrap_or(0));
        let (img_w, img_h) = (r.width as f32, r.height as f32);
        // Until the desk has been laid out once, its width as the page's layout gives it.
        let estimate = f32::from(window.viewport_size().width) - (INSPECTOR_WIDTH + 2. * PAGE_INSET + GAP + 4.) * SCALE;
        let view_w = track.read(cx).width().map(f32::from).unwrap_or(estimate).max(200.);
        let paper_dots = img_w + 2. * MARGIN_DOTS;
        let dot = if self.zoom_fit { ((view_w - 2. * DESK_SIDE) / paper_dots).max(0.25) } else { 1. };
        let paper_w = dot * paper_dots;
        let feed_dots = (feed_mm * preview.dots_per_mm).round();
        let flat_h = dot * (MARGIN_DOTS + img_h * copies + feed_dots);
        let tooth = 14. * dot;
        let paper_x = DESK_SIDE.max((view_w - paper_w) / 2.);
        let mm = preview.dots_per_mm * dot;
        let content_w = view_w.max(paper_x + paper_w + DESK_SIDE);
        let content_h = PAPER_TOP + flat_h + tooth + 28.;
        let ticks = r.length_mm.floor().max(0.) as i32;
        let teeth = ((paper_dots / 14.).round() as i32).max(1);
        let paper = p.paper;
        let print_top = PAPER_TOP + MARGIN_DOTS * dot;

        let ruler = div()
            .absolute()
            .left(px(paper_x - 40.))
            .top(px(print_top))
            .w(px(34.))
            .h(px(mm * ticks as f32 + 1.))
            .child(div().absolute().left(px(33.)).top_0().bottom_0().w(px(1.)).bg(p.stroke_strong))
            .children((0..=ticks).map(|tick| {
                let long = tick % 10 == 0;
                div()
                    .absolute()
                    .left(px(if long { 22. } else { 28. }))
                    .top(px(tick as f32 * mm))
                    .w(px(if long { 11. } else { 5. }))
                    .h(px(1.))
                    .bg(if long { p.ink_faint } else { p.stroke_strong })
            }))
            .children((10..=ticks).step_by(10).map(|tick| {
                div()
                    .absolute()
                    .left_0()
                    .top(px(tick as f32 * mm - 7.))
                    .w(px(19.))
                    .text_right()
                    .text_size(px(10.))
                    .text_color(p.ink_faint)
                    .child(tick.to_string())
            }));

        let sheet = div()
            .absolute()
            .left(px(paper_x))
            .top(px(PAPER_TOP))
            .w(px(paper_w))
            .h(px(flat_h))
            .bg(paper)
            .shadow(vec![BoxShadow::new(px(0.), px(6.), hsla(0., 0., 0., 0.12)).blur_radius(px(7.))]);

        let copies_n = copies as usize;
        let prints = (0..copies_n).map(|copy| {
            img(preview.image.clone())
                .absolute()
                .left(px(paper_x + MARGIN_DOTS * dot))
                .top(px(print_top + img_h * copy as f32 * dot))
                .w(px(img_w * dot))
                .h(px(img_h * dot))
        });
        // Where one copy ends and the next begins: marks in the blank edges only.
        let marks = (1..copies_n).flat_map(|copy| {
            let y = print_top + img_h * copy as f32 * dot - 1.;
            [paper_x + 2., paper_x + paper_w - MARGIN_DOTS * dot + 2.].map(|x| {
                div().absolute().left(px(x)).top(px(y)).w(px(MARGIN_DOTS * dot - 4.)).h(px(2.)).bg(p.stroke_strong)
            })
        });
        // The torn edge: downward teeth along the bottom.
        let torn = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = bounds.size.width / teeth as f32;
                let mut path = PathBuilder::fill();
                path.move_to(bounds.origin);
                for k in 0..teeth {
                    let x = bounds.origin.x + width * k as f32;
                    path.line_to(point(x + width / 2., bounds.origin.y + bounds.size.height));
                    path.line_to(point(x + width, bounds.origin.y));
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, paper);
                }
            },
        )
        .absolute()
        .left(px(paper_x))
        .top(px(PAPER_TOP + flat_h - 0.5))
        .w(px(paper_w))
        .h(px(tooth + 0.5));

        let scroller = div().id("desk").absolute().inset_0().overflow_scroll().child(
            div()
                .relative()
                .w(px(content_w))
                .h(px(content_h))
                .when(self.rendering, |d| d.opacity(0.55))
                .child(ruler)
                .child(sheet)
                .children(prints)
                .children(marks)
                .child(torn),
        );

        // The slot the paper comes out of; the desk above it hides paper scrolled up into the printer.
        let slot = div()
            .absolute()
            .left(px(paper_x - 16.))
            .top(px(10.))
            .w(px(paper_w + 32.))
            .h(px(18.))
            .rounded(px(9.))
            .bg(linear_gradient(180., linear_color_stop(p.slot_lip, 0.), linear_color_stop(p.slot, 0.55)))
            .shadow(vec![BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.18)).blur_radius(px(5.))])
            .child(
                div()
                    .absolute()
                    .left(px(10.))
                    .bottom(px(4.))
                    .h(px(3.))
                    .w(px(paper_w + 12.))
                    .rounded(px(2.))
                    .bg(hsla(0., 0., 0., 0.55)),
            );
        desk.child(scroller).child(div().absolute().top_0().left_0().right_0().h(px(10.)).bg(p.desk)).child(slot)
    }

    fn render_print_bar(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let bar = self.print_bar(cx);
        let printer = self.selected_printer().is_some();
        let profile = self.selected_profile().cloned();
        let left = if !printer {
            h_flex()
                .flex_wrap()
                .min_w(px(0.))
                .max_w_full()
                .gap(dp(12.))
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(dp(4.))
                        .child(strong("No printer yet.", p))
                        .child(body("Turn the printer on, then find and save it.", p)),
                )
                .child(Button::new("find-printers").icon(app_icon(AppIcon::Search)).label("Find printers…").on_click(
                    cx.listener(|this, _, window, cx| {
                        this.show_view(View::Printers, window, cx);
                        this.find_printers(window, cx);
                    }),
                ))
        } else if let Some(profile) = profile {
            let densities: Vec<String> = profile.densities.iter().map(|d| capitalize(d.as_str())).collect();
            let labels: Vec<&str> = densities.iter().map(String::as_str).collect();
            let current = profile.densities.iter().position(|d| *d == self.density).unwrap_or(0);
            let entity = cx.entity().downgrade();
            let choices = profile.densities.clone();
            let feed_info = format!(
                "Paper moved forward after the last copy so it clears the tear bar. {} to {} mm; {} mm is the \
                 verified distance.",
                profile.feed.min_mm, profile.feed.max_mm, profile.feed.default_mm
            );
            // Darkness, copies and feed wrap onto further rows in a narrow window.
            h_flex()
                .flex_wrap()
                .min_w(px(0.))
                .max_w_full()
                .gap(dp(12.))
                .items_end()
                .child(field_group(
                    "Darkness",
                    None,
                    segmented("density", &labels, current, false, p, window, cx, move |index, window, cx| {
                        let density = choices[index];
                        let _ = entity.update(cx, |this, cx| this.set_density(density, window, cx));
                    }),
                    p,
                ))
                .child(div().w(dp(110.)).child(field_group("Copies", None, number_field(&self.copies), p)))
                .child(
                    div().w(dp(130.)).child(
                        v_flex()
                            .gap(dp(6.))
                            .child(
                                h_flex().gap(dp(4.)).child(field_label("Extra feed (mm)", p)).child(
                                    div()
                                        .id("feed-info")
                                        .child(icon(AppIcon::Info, 13., p.ink_faint))
                                        .tooltip(move |window, cx| Tooltip::new(feed_info.clone()).build(window, cx)),
                                ),
                            )
                            .child(number_field(&self.feed)),
                    ),
                )
        } else {
            h_flex().w(dp(300.)).child(note(
                "Unavailable",
                "This printer's profile is not available in this version of NuPrint. Review it on the Printers page.",
                Tone::Warn,
                p,
            ))
        };
        // The settings on the left and the estimate with Print on the right; in a narrow window
        // the estimate and Print move to a row of their own rather than spilling off the card.
        h_flex()
            .flex_none()
            .flex_wrap()
            .px(dp(16.))
            .pt(dp(12.))
            .pb(dp(14.))
            .gap(dp(14.))
            .items_end()
            .border_t_1()
            .border_color(p.stroke)
            .child(left)
            .child(
                h_flex()
                    .flex_1()
                    .min_w(dp(300.))
                    .gap(dp(14.))
                    .items_end()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .pl(dp(14.))
                            .border_l_1()
                            .border_color(p.stroke)
                            .child(strong(bar.estimate, p).truncate())
                            .child(small(bar.estimate_detail, p).truncate())
                            .child(hint(bar.reason, p).truncate()),
                    )
                    .child(
                        Button::new("print")
                            .primary()
                            .large()
                            .flex_none()
                            .min_w(dp(108.))
                            .label("Print")
                            .disabled(!bar.reason.is_empty())
                            .on_click(cx.listener(|this, _, window, cx| this.print(window, cx))),
                    ),
            )
    }
}
