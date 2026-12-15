//! What to print: the mode, and the text, file and adjustment controls for it.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::select::Select;
use gpui_kit::component::slider::Slider;
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt as _, Context, Div, Window, div, px, relative};

use super::INSPECTOR_WIDTH;
use super::widgets::*;
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::SourceMode;
use crate::theme::{CONTROL, CONTROL_TEXT, Palette, Tone, dp};

impl NuPrint {
    pub(super) fn render_inspector(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let modes: Vec<&str> = SourceMode::ALL.iter().map(|(_, label)| *label).collect();
        let current = SourceMode::ALL.iter().position(|(m, _)| *m == self.mode).unwrap_or(0);
        let entity = cx.entity().downgrade();
        let mode_picker = segmented("mode", &modes, current, true, p, window, cx, move |index, window, cx| {
            let _ = entity.update(cx, |this, cx| this.set_source_mode(SourceMode::ALL[index].0, window, cx));
        });
        let controls = match self.mode {
            SourceMode::Text => self.render_text_controls(p, window, cx),
            SourceMode::Image | SourceMode::Pdf => self.render_file_controls(p, window, cx),
            SourceMode::TestPattern => div().child(muted(
                "A small calibration strip: a border, a solid black patch, bars and the printable width. Use it to \
                 check alignment and darkness before printing real content.",
                p,
            )),
        };
        card(p).w(dp(INSPECTOR_WIDTH)).flex_none().h_full().overflow_hidden().child(
            div().id("inspector").size_full().overflow_y_scrollbar().child(
                v_flex()
                    .px(dp(16.))
                    .pt(dp(16.))
                    .pb(dp(20.))
                    .gap(dp(16.))
                    .child(heading("What to print", p))
                    .child(mode_picker)
                    // Each mode's controls slide in as the mode changes.
                    .child(div().id(("mode-controls", current)).relative().child(controls).with_animation(
                        ("mode-enter", current),
                        crate::theme::animation(crate::theme::NORMAL, crate::theme::ease_out, cx),
                        |d, t| d.opacity(t).top(dp(8. * (1. - t))),
                    )),
            ),
        )
    }

    fn render_text_controls(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity().downgrade();
        let font = segmented("font", &["Sans", "Mono"], usize::from(self.mono), true, p, window, cx, {
            let entity = entity.clone();
            move |index, window, cx| {
                let _ = entity.update(cx, |this, cx| {
                    this.mono = index == 1;
                    this.schedule_preview(false, window, cx);
                });
            }
        });
        let align = segmented(
            "align",
            &["Left", "Center", "Right"],
            self.align,
            true,
            p,
            window,
            cx,
            move |index, window, cx| {
                let _ = entity.update(cx, |this, cx| {
                    this.align = index;
                    this.schedule_preview(false, window, cx);
                });
            },
        );
        let spacing = self.spacing.read(cx).value().start();
        v_flex()
            .gap(dp(14.))
            // The text being printed is written at one and a half times the control text size. The
            // text box's own line height is fixed for its default size, so it is set to match.
            .child(field_group(
                "Text",
                None,
                Textarea::new(&self.text).h(dp(150.)).text_size(CONTROL_TEXT * 1.5).line_height(relative(1.4)),
                p,
            ))
            .child(
                h_flex()
                    .gap(dp(16.))
                    .items_start()
                    .child(div().flex_1().child(field_group("Font", None, font, p)))
                    .child(div().w(dp(110.)).child(field_group("Size (px)", None, Select::new(&self.size), p))),
            )
            .child(field_group("Alignment", None, align, p))
            .child(
                h_flex()
                    .gap(dp(16.))
                    .items_start()
                    .child(div().w(dp(120.)).child(field_group("Margin (dots)", None, number_field(&self.margin), p)))
                    .child(div().flex_1().child(field_group(
                        "Line spacing",
                        Some(format!("{spacing:.1}×").into()),
                        div().h(CONTROL).flex().items_center().child(Slider::new(&self.spacing)),
                        p,
                    ))),
            )
            .child(
                v_flex()
                    .gap(dp(8.))
                    .child(Checkbox::new("bold").label("Bold").checked(self.bold).on_click(cx.listener(
                        |this, checked: &bool, window, cx| {
                            this.bold = *checked;
                            this.schedule_preview(false, window, cx);
                        },
                    )))
                    .child(
                        Checkbox::new("headings")
                            .label("Lines starting with “# ” are headings")
                            .checked(self.headings)
                            .on_click(cx.listener(|this, checked: &bool, window, cx| {
                                this.headings = *checked;
                                this.schedule_preview(false, window, cx);
                            })),
                    ),
            )
    }

    fn render_file_controls(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let pdf = self.mode == SourceMode::Pdf;
        let source = self.current_source().cloned();
        let shortcut = if cfg!(target_os = "macos") { "⌘O" } else { "Ctrl+O" };
        let pdf_note = (pdf && !self.app_info.pdf_available)
            .then(|| self.app_info.pdf_error.clone().unwrap_or_else(|| "PDF support is not available.".into()));
        v_flex()
            .gap(dp(14.))
            .when_some(pdf_note, |d, text| d.child(note("Note", text, Tone::Warn, p)))
            .child(
                h_flex()
                    .gap(dp(12.))
                    .child(
                        Button::new("open")
                            .icon(app_icon(AppIcon::Open))
                            .label("Open…")
                            .on_click(cx.listener(|this, _, window, cx| this.open_file(window, cx))),
                    )
                    .child(
                        hint(
                            if pdf {
                                format!("One PDF page per print · {shortcut}")
                            } else {
                                format!("PNG, JPEG, BMP, GIF, WebP or TIFF · {shortcut}")
                            },
                            p,
                        )
                        .flex_1()
                        .min_w(px(0.)),
                    ),
            )
            .child(match &source {
                Some(src) => v_flex().gap(dp(2.)).child(strong(src.name.clone(), p).truncate()).child(muted(
                    match src.kind {
                        nuprint_core::api::SourceKind::Image => format!("Image · {}", format_bytes(src.bytes)),
                        nuprint_core::api::SourceKind::Pdf => format!(
                            "PDF · {} · {}",
                            plural(src.page_count.unwrap_or(1) as usize, "page", "pages"),
                            format_bytes(src.bytes)
                        ),
                    },
                    p,
                )),
                None => muted(if pdf { "No PDF opened yet." } else { "No image opened yet." }, p),
            })
            .when(pdf && source.is_some(), |d| {
                let pages = source.as_ref().and_then(|s| s.page_count).unwrap_or(1).max(1);
                d.child(
                    v_flex()
                        .gap(dp(6.))
                        .child(
                            h_flex().gap(dp(4.)).child(field_label("Page", p)).child(
                                div()
                                    .text_size(dp(crate::theme::SMALL))
                                    .text_color(p.ink_faint)
                                    .child(format!("of {pages}")),
                            ),
                        )
                        .child(div().w(dp(120.)).child(number_field(&self.pdf_page))),
                )
                .when(self.ask_password, |d| {
                    d.child(field_group(
                        "PDF password",
                        None,
                        v_flex()
                            .gap(dp(6.))
                            .child(Input::new(&self.pdf_password).mask_toggle())
                            .child(hint("Kept in memory only; never saved.", p)),
                        p,
                    ))
                })
            })
            .when(source.is_none(), |d| d.child(hint("Or drop a file anywhere on the window.", p)))
            .when(source.is_some(), |d| d.child(self.render_adjust(p, window, cx)))
    }

    fn render_adjust(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity().downgrade();
        let tone = segmented(
            "tone",
            &["Photo shading", "High contrast", "Crisp"],
            self.tone,
            true,
            p,
            window,
            cx,
            move |index, window, cx| {
                let _ = entity.update(cx, |this, cx| {
                    this.tone = index;
                    this.schedule_preview(false, window, cx);
                });
            },
        );
        let signed = |v: f32| {
            let v = v.round() as i32;
            if v > 0 { format!("+{v}") } else { v.to_string() }
        };
        let brightness = self.brightness.read(cx).value().start();
        let contrast = self.contrast.read(cx).value().start();
        let adjusted = self.rotation != 0 || brightness.round() != 0.0 || contrast.round() != 0.0;
        v_flex()
            .gap(dp(14.))
            .child(field_group("Tone", None, tone, p))
            .child(
                h_flex()
                    .gap(dp(16.))
                    .child(div().flex_1().child(field_group(
                        "Brightness",
                        Some(signed(brightness).into()),
                        div().h(CONTROL).flex().items_center().child(Slider::new(&self.brightness)),
                        p,
                    )))
                    .child(div().flex_1().child(field_group(
                        "Contrast",
                        Some(signed(contrast).into()),
                        div().h(CONTROL).flex().items_center().child(Slider::new(&self.contrast)),
                        p,
                    ))),
            )
            .child(
                h_flex()
                    .gap(dp(12.))
                    .child(Button::new("rotate").icon(app_icon(AppIcon::Rotate)).label("Rotate 90°").on_click(
                        cx.listener(|this, _, window, cx| {
                            this.rotation = (this.rotation + 1) % 4;
                            this.schedule_preview(false, window, cx);
                        }),
                    ))
                    .child(hint(format!("Now {}°", [0, 90, 180, 270][self.rotation % 4]), p))
                    .child(div().flex_1())
                    .child(Button::new("reset-adjust").ghost().label("Reset").disabled(!adjusted).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.rotation = 0;
                            this.brightness.update(cx, |s, cx| s.set_value(0.0, window, cx));
                            this.contrast.update(cx, |s, cx| s.set_value(0.0, window, cx));
                            this.schedule_preview(false, window, cx);
                        }),
                    )),
            )
    }
}
