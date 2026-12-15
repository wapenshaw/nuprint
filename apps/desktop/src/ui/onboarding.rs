//! The first-run guide: turn the printer on, find and save it, check the connection, then see a
//! test strip on the Print page. It opens once, when no printer is saved, and again from the
//! command palette. It never prints: the last step only shows the test strip, and printing it is
//! the Print button's job.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::shimmer::ShimmerText;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt as _, BoxShadow, Context, Div, FontWeight, Window, div, hsla, px, relative};

use super::widgets::*;
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::state::*;
use crate::theme::{self, Palette, Tone, dp};

const STEPS: [&str; 4] = ["Turn it on", "Find it", "Check it", "Test strip"];
const LAST: usize = STEPS.len() - 1;

impl NuPrint {
    /// Open the guide at its first step.
    pub(crate) fn open_onboarding(&mut self, cx: &mut Context<Self>) {
        self.onboarding = Some(0);
        cx.notify();
    }

    /// Close the guide for good: it does not open by itself again.
    pub(crate) fn close_onboarding(&mut self, cx: &mut Context<Self>) {
        self.onboarding = None;
        if !self.prefs.onboarded {
            self.prefs.onboarded = true;
            self.save_prefs();
        }
        cx.notify();
    }

    fn onboarding_step(&mut self, step: usize, window: &mut Window, cx: &mut Context<Self>) {
        if step > LAST {
            // Finishing shows the test strip, ready for the Print button, and prints nothing.
            self.close_onboarding(cx);
            self.set_source_mode(SourceMode::TestPattern, window, cx);
            self.show_view(View::Print, window, cx);
            return;
        }
        self.onboarding = Some(step);
        cx.notify();
    }

    pub(super) fn render_onboarding(
        &self,
        step: usize,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let body = match step {
            0 => self.step_power(p),
            1 => self.step_find(p, cx),
            2 => self.step_check(p, cx),
            _ => self.step_test(p),
        };
        let header = h_flex()
            .gap(dp(12.))
            .child(
                div()
                    .size(dp(36.))
                    .flex_none()
                    .rounded(dp(8.))
                    .bg(p.accent)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(AppIcon::Onboard, 20., p.accent_ink)),
            )
            .child(
                v_flex()
                    .flex_1()
                    .child(
                        div()
                            .text_size(dp(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.ink)
                            .child("Set up your printer"),
                    )
                    .child(small("Four short steps. Nothing prints unless you press Print.", p)),
            )
            .child(
                Button::new("onboarding-skip")
                    .ghost()
                    .label("Skip")
                    .on_click(cx.listener(|this, _, _, cx| this.close_onboarding(cx))),
            );
        let footer = h_flex()
            .gap(dp(8.))
            .child(Button::new("onboarding-back").ghost().label("Back").disabled(step == 0).on_click(
                cx.listener(move |this, _, window, cx| this.onboarding_step(step.saturating_sub(1), window, cx)),
            ))
            .child(div().flex_1())
            .child(small(format!("Step {} of {}", step + 1, STEPS.len()), p))
            .child(
                Button::new("onboarding-next")
                    .primary()
                    .label(if step == LAST { "Show the test strip" } else { "Next" })
                    .on_click(cx.listener(move |this, _, window, cx| this.onboarding_step(step + 1, window, cx))),
            );
        let card = v_flex()
            .id("onboarding")
            .occlude()
            .w(dp(640.))
            .max_w_full()
            .max_h_full()
            .overflow_hidden()
            .rounded(dp(8.))
            .border_1()
            .border_color(p.stroke_strong)
            .bg(p.dialog)
            .shadow(vec![
                BoxShadow::new(px(0.), dp(32.), p.shadow).blur_radius(dp(64.)),
                BoxShadow::new(px(0.), dp(2.), hsla(0., 0., 0., if p.dark { 0.37 } else { 0.17 })).blur_radius(dp(21.)),
            ])
            .role(gpui_kit::Role::Dialog)
            .aria_label("Set up your printer")
            .child(v_flex().gap(dp(20.)).px(dp(24.)).pt(dp(22.)).pb(dp(20.)).child(header).child(stepper(step, p, cx)))
            .child(
                // Each step's content slides in from the side it comes from.
                div()
                    .id(("onboarding-step", step))
                    .relative()
                    .px(dp(24.))
                    .pb(dp(20.))
                    .min_h(dp(180.))
                    .child(body)
                    .with_animation(
                        ("onboarding-enter", step),
                        theme::animation(theme::NORMAL, theme::ease_out, cx),
                        |d, t| d.opacity(t).left(dp(24. * (1. - t))),
                    ),
            )
            .child(footer.px(dp(24.)).py(dp(16.)).border_t_1().border_color(p.stroke).bg(p.dialog_footer))
            .with_animation("onboarding-open", theme::animation(theme::SLOW, theme::ease_out, cx), |card, t| {
                card.opacity(t).mt(dp(16. * (1. - t)))
            });
        div()
            .id("onboarding-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(dp(32.))
            .bg(p.scrim)
            .child(card)
    }

    fn step_power(&self, p: &Palette) -> Div {
        v_flex()
            .gap(dp(12.))
            .child(heading("Turn the printer on", p))
            .child(muted("Switch it on, load a roll of paper and keep it within a few metres of this computer.", p))
            .child(note(
                "One device at a time",
                "Close the printer's phone app, or turn off the phone's Bluetooth: while the phone is connected, \
                 NuPrint cannot find the printer.",
                Tone::Neutral,
                p,
            ))
    }

    fn step_find(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let saved = self.selected_printer().map(|printer| printer.name.clone());
        let scanning = self.scan.is_some();
        let devices: Vec<Div> = self
            .found
            .iter()
            .enumerate()
            .filter(|(_, d)| !d.candidates.is_empty())
            .map(|(index, device)| self.device_row(index, device, p, cx))
            .collect();
        let none_found = devices.is_empty();
        v_flex()
            .gap(dp(12.))
            .child(heading("Find it", p))
            .child(muted("NuPrint looks for supported printers nearby. Choose Save… on yours to keep it.", p))
            .child(
                h_flex()
                    .gap(dp(12.))
                    .child(
                        Button::new("onboarding-find")
                            .icon(app_icon(AppIcon::Search))
                            .label(if scanning { "Looking…" } else { "Find printers" })
                            .disabled(scanning)
                            .on_click(cx.listener(|this, _, window, cx| this.find_printers(window, cx))),
                    )
                    .when(scanning, |d| {
                        d.child(Spinner::new().small().color(p.accent)).child(
                            ShimmerText::new("Looking for printers nearby…")
                                .id("onboarding-scan")
                                .highlight_color(p.accent_text),
                        )
                    }),
            )
            .when(!none_found, |d| d.child(card(p).max_h(dp(220.)).overflow_hidden().children(devices)))
            .when(!scanning && none_found && !self.scan_error.is_empty(), |d| {
                d.child(note("Error", self.scan_error.clone(), Tone::Bad, p))
            })
            .when_some(saved, |d, name| d.child(note("Saved", format!("{name} is ready to use."), Tone::Good, p)))
    }

    fn step_check(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let printer = self.selected_printer().map(|printer| (printer.id.clone(), printer.name.clone()));
        let checking = self.checking.is_some();
        let result = printer.as_ref().and_then(|(id, _)| self.checks.get(id)).filter(|_| !checking);
        v_flex()
            .gap(dp(12.))
            .child(heading("Check the connection", p))
            .child(muted("NuPrint connects and asks the printer whether it is ready. This does not print anything.", p))
            .child(match printer {
                None => note("No printer yet", "Go back a step to find and save your printer.", Tone::Warn, p),
                Some((id, name)) => h_flex()
                    .gap(dp(12.))
                    .child(
                        Button::new("onboarding-check")
                            .icon(app_icon(AppIcon::Refresh))
                            .label(format!("Check {name}"))
                            .disabled(checking)
                            .on_click(
                                cx.listener(move |this, _, window, cx| this.check_printer(id.clone(), window, cx)),
                            ),
                    )
                    .when(checking, |d| {
                        d.child(Spinner::new().small().color(p.accent)).child(
                            ShimmerText::new("Checking the connection…")
                                .id("onboarding-checking")
                                .highlight_color(p.accent_text),
                        )
                    }),
            })
            .when_some(result, |d, check| {
                d.child(if check.ok {
                    note("Connected", check.line.clone(), Tone::Good, p)
                } else if check.error.is_empty() {
                    note("Not ready", check.line.clone(), Tone::Warn, p)
                } else {
                    note("Could not connect", check.error.clone(), Tone::Bad, p)
                })
            })
    }

    fn step_test(&self, p: &Palette) -> Div {
        v_flex()
            .gap(dp(12.))
            .child(heading("Preview a test strip", p))
            .child(muted(
                "The Print page will show a short calibration strip: a border, a solid black patch, bars and the \
                 printable width. It is only a preview.",
                p,
            ))
            .child(note(
                "Printing is up to you",
                "Nothing prints until you press Print. Use the strip to check alignment and darkness before real \
                 content.",
                Tone::Neutral,
                p,
            ))
    }
}

/// The row of numbered steps, done ones ticked and joined to the current one by an accent line.
fn stepper(step: usize, p: &Palette, cx: &mut Context<NuPrint>) -> Div {
    let mut row = h_flex().w_full().items_start();
    for (index, label) in STEPS.iter().enumerate() {
        let done = index < step;
        let current = index == step;
        if index > 0 {
            // The line into this step fills as the guide reaches it.
            let filled = index <= step;
            let line = div().h_full().rounded(dp(1.)).bg(p.accent).w(relative(if filled { 1. } else { 0. }));
            let line = if index == step {
                line.with_animation(
                    ("onboarding-fill", index),
                    theme::animation(theme::SLOW, theme::ease_out, cx),
                    |line, t| line.w(relative(t)),
                )
                .into_any_element()
            } else {
                line.into_any_element()
            };
            row = row.child(div().flex_1().h(dp(2.)).mt(dp(13.)).mx(dp(6.)).rounded(dp(1.)).bg(p.stroke).child(line));
        }
        let dot = div()
            .size(dp(28.))
            .flex_none()
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .text_size(dp(13.))
            .font_weight(FontWeight::SEMIBOLD)
            .map(|dot| {
                if done {
                    dot.bg(p.accent).child(icon(AppIcon::Check, 14., p.accent_ink))
                } else if current {
                    dot.border_2().border_color(p.accent).text_color(p.accent_text).child((index + 1).to_string())
                } else {
                    dot.border_1().border_color(p.stroke_strong).text_color(p.ink_muted).child((index + 1).to_string())
                }
            });
        row = row.child(
            v_flex().items_center().gap(dp(6.)).w(dp(84.)).flex_none().child(dot).child(
                div()
                    .text_size(dp(13.))
                    .text_color(if current { p.ink } else { p.ink_muted })
                    .when(current, |d| d.font_weight(FontWeight::SEMIBOLD))
                    .child(*label),
            ),
        );
    }
    row
}
