//! The window: toolbar, workspace, status bar, and the queue, settings and dialogs over them.

mod dialogs;
mod inspector;
mod preview;
mod queue;
mod settings;
pub(crate) mod widgets;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme as _, Selectable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, App, Context, FontWeight, KeyBinding, MouseButton, Render, SharedString, Window, actions, anchored,
    deferred, div, px,
};

use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::*;
use crate::theme::{Palette, Tone};
use widgets::*;

/// The inspector's width; the preview takes the rest.
pub(crate) const INSPECTOR_WIDTH: f32 = 320.;

actions!(nuprint, [OpenFile, Print, SavePng, OpenSettings, CloseOverlay]);

const CONTEXT: &str = "NuPrint";

pub(crate) fn bind_keys(cx: &mut App) {
    // Cmd on macOS, Ctrl elsewhere.
    let [open, print, save, settings] = if cfg!(target_os = "macos") {
        ["cmd-o", "cmd-p", "cmd-s", "cmd-,"]
    } else {
        ["ctrl-o", "ctrl-p", "ctrl-s", "ctrl-,"]
    };
    cx.bind_keys([
        KeyBinding::new(open, OpenFile, Some(CONTEXT)),
        KeyBinding::new(print, Print, Some(CONTEXT)),
        KeyBinding::new(save, SavePng, Some(CONTEXT)),
        KeyBinding::new(settings, OpenSettings, Some(CONTEXT)),
        KeyBinding::new("escape", CloseOverlay, Some(CONTEXT)),
    ]);
}

impl Render for NuPrint {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *crate::theme::palette(cx);
        let font = cx.theme().font_family.clone();
        v_flex()
            .id("nuprint")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenFile, window, cx| {
                if this.dialog.is_none() {
                    this.open_file(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Print, window, cx| {
                if this.dialog.is_none() {
                    this.print(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SavePng, window, cx| {
                if this.dialog.is_none() {
                    this.save_png(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                if this.dialog.is_none() {
                    this.show_view(View::Settings(Page::Printers), window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| this.close_overlay(window, cx)))
            .relative()
            .size_full()
            .bg(p.bg)
            .text_color(p.ink)
            .text_size(px(BODY))
            .font_family(font)
            .child(self.render_header(&p, cx))
            .child(
                h_flex().flex_1().min_h(px(0.)).items_stretch().child(self.render_inspector(&p, cx)).child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .child(self.render_preview(&p, window, cx))
                        .child(self.render_print_bar(&p, cx)),
                ),
            )
            .child(self.render_status_bar(&p, cx))
            .child(self.render_queue(&p, cx))
            // While the printer menu is open, a click anywhere else closes it and does nothing more.
            .when(self.menu_open, |root| {
                root.child(div().absolute().inset_0().occlude().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        this.menu_open = false;
                        cx.notify();
                    }),
                ))
            })
            .when(matches!(self.view, View::Settings(_)), |root| root.child(self.render_settings(&p, cx)))
            .when(self.dialog.is_some(), |root| root.child(self.render_dialog(&p, cx)))
    }
}

impl NuPrint {
    fn render_header(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let open_jobs = self.jobs.iter().filter(|j| !j.state.is_terminal()).count();
        let queue_open = self.view == View::Queue;
        h_flex()
            .h(px(52.))
            .flex_none()
            .px(px(14.))
            .gap(px(14.))
            .bg(p.surface)
            .border_b_1()
            .border_color(p.line)
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(8.))
                    .child(brand_mark(self.prefs.icon.clamp(0, 3) as usize, p))
                    .child(div().text_size(px(15.)).font_weight(FontWeight::BOLD).child("NuPrint")),
            )
            .child(self.render_printer_menu(p, cx))
            .child(div().flex_1())
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        Button::new("queue")
                            .icon(app_icon(AppIcon::Queue))
                            .label("Queue")
                            .when(queue_open, |b| b.selected(true))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let view = if this.view == View::Queue { View::Workspace } else { View::Queue };
                                this.show_view(view, window, cx);
                            })),
                    )
                    // The count sits on the button's corner, like a Dock badge, so the button never
                    // changes width.
                    .when(open_jobs > 0, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(-8.))
                                .right(px(-8.))
                                .min_w(px(22.))
                                .h(px(22.))
                                .px(px(6.))
                                .rounded(px(11.))
                                .border_2()
                                .border_color(p.surface)
                                .bg(p.accent)
                                .text_color(p.accent_ink)
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(open_jobs.to_string()),
                        )
                    }),
            )
            .child(Button::new("settings").icon(app_icon(AppIcon::Settings)).tooltip("Settings").on_click(
                cx.listener(|this, _, window, cx| this.show_view(View::Settings(Page::Printers), window, cx)),
            ))
    }

    /// The printer jobs go to and its last connection check; its menu switches printers.
    fn render_printer_menu(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let printer = self.selected_printer();
        let (light, label) = printer.map(|pr| self.light_of(&pr.id)).unwrap_or((Tone::Neutral, ""));
        let paper = printer.is_none_or(|pr| self.checks.get(&pr.id).is_none_or(|c| c.paper));
        let support = printer.map(|pr| (support_label(pr.support), support_tone(pr.support)));
        let p2 = *p;
        div()
            .id("printer-menu")
            .flex()
            .flex_none()
            .items_center()
            .h(px(34.))
            .max_w(px(460.))
            .min_w(px(120.))
            .pl(px(if printer.is_some() { 6. } else { 12. }))
            .pr(px(10.))
            .gap(px(8.))
            .rounded(px(8.))
            .border_1()
            .border_color(p.line)
            .bg(p.surface_2)
            .cursor_pointer()
            .hover(move |s| s.bg(p2.surface_3).border_color(p2.line_strong))
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu_open = !this.menu_open;
                cx.notify();
            }))
            .when_some(printer, |d, _| d.child(printer_light(24., light, paper, p)))
            .child(
                div()
                    .min_w(px(0.))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if printer.is_some() { p.ink } else { p.ink_muted })
                    .child(printer.map(|pr| pr.name.clone()).unwrap_or_else(|| "No printer".into())),
            )
            .when(printer.is_some(), |d| {
                d.child(div().flex_none().text_size(px(SMALL)).text_color(p.light_ink(light)).child(label))
            })
            .when_some(support.filter(|(_, tone)| *tone != Tone::Good), |d, (text, tone)| d.child(badge(text, tone, p)))
            .child(icon(AppIcon::Chevron, 14., p.ink_muted))
            .when(self.menu_open, |d| d.child(self.render_printer_popover(p, cx)))
    }

    fn render_printer_popover(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let selected = self.selected.clone();
        let p2 = *p;
        let rows: Vec<_> = self
            .printers
            .iter()
            .enumerate()
            .map(|(index, printer)| {
                let (light, label) = self.light_of(&printer.id);
                let paper = self.checks.get(&printer.id).is_none_or(|c| c.paper);
                let chosen = selected.as_ref() == Some(&printer.id);
                let id = printer.id.clone();
                h_flex()
                    .id(("printer-option", index))
                    .h(px(46.))
                    .px(px(8.))
                    .gap(px(10.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(chosen, |d| d.bg(p.accent_soft))
                    .when(!chosen, |d| d.hover(move |s| s.bg(p2.surface_2)))
                    .on_click(cx.listener(move |this, _, window, cx| this.select_printer(id.clone(), window, cx)))
                    .child(printer_light(32., light, paper, p))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().truncate().font_weight(FontWeight::SEMIBOLD).child(printer.name.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(HINT))
                                    .text_color(p.light_ink(light))
                                    .child(format!("{label} · {}", support_label(printer.support))),
                            ),
                    )
                    .when(chosen, |d| d.child(icon(AppIcon::Check, 16., p.accent_text)))
            })
            .collect();
        let has_printer = self.selected.is_some();
        let can_check = has_printer && self.checking.is_none();
        deferred(
            anchored().anchor(Anchor::TopLeft).snap_to_window_with_margin(px(8.)).child(
                v_flex()
                    .id("printer-popover")
                    .occlude()
                    .mt(px(40.))
                    .w(px(330.))
                    .p(px(6.))
                    .gap(px(2.))
                    .rounded(px(12.))
                    .border_1()
                    .border_color(p.line)
                    .bg(if p.dark { p.raised } else { p.surface })
                    .shadow(vec![
                        gpui_kit::BoxShadow::new(px(0.), px(8.), gpui_kit::hsla(0., 0., 0., 0.18)).blur_radius(px(12.)),
                    ])
                    .when(!rows.is_empty(), |d| {
                        d.child(div().px(px(8.)).h(px(26.)).flex().items_center().child(field_label("Print to", p)))
                    })
                    .children(rows)
                    .when(self.printers.is_empty(), |d| {
                        d.child(
                            muted("No printer saved yet. Turn the printer on, then find it.", p).px(px(8.)).py(px(6.)),
                        )
                    })
                    .child(div().px(px(6.)).py(px(4.)).child(separator(p)))
                    .child(
                        menu_item("menu-check", AppIcon::Refresh, "Check connection", "Does not print", can_check, p)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(id) = this.selected.clone() {
                                    this.check_printer(id, window, cx);
                                }
                            })),
                    )
                    .child(menu_item("menu-find", AppIcon::Search, "Find printers…", "", true, p).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.show_view(View::Settings(Page::Printers), window, cx);
                            this.find_printers(window, cx);
                        }),
                    ))
                    .child(menu_item("menu-manage", AppIcon::Settings, "Manage printers…", "", true, p).on_click(
                        cx.listener(|this, _, window, cx| this.show_view(View::Settings(Page::Printers), window, cx)),
                    )),
            ),
        )
        .priority(1)
    }

    /// The light and words for a printer's last check.
    pub(crate) fn light_of(&self, id: &str) -> (Tone, &'static str) {
        if self.checking.as_deref() == Some(id) {
            return (Tone::Active, "Checking…");
        }
        match self.checks.get(id) {
            Some(c) if !c.error.is_empty() => (Tone::Bad, "Not reachable"),
            Some(c) if c.ok => (Tone::Good, "Ready"),
            Some(_) => (Tone::Warn, "Needs attention"),
            None => (Tone::Neutral, "Not checked"),
        }
    }

    fn render_status_bar(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let status = self.status.clone();
        let ink = match status.as_ref().map(|s| s.tone) {
            Some(Tone::Bad) => p.bad_ink,
            Some(Tone::Good) => p.good_ink,
            _ => p.ink_muted,
        };
        let prefix = status.as_ref().map(|s| match s.tone {
            Tone::Bad => "Problem:",
            Tone::Good => "Done:",
            _ => "Note:",
        });
        let text: SharedString = status
            .as_ref()
            .map(|s| s.text.clone())
            .unwrap_or_else(|| "Ready. Keep the printer's phone app closed while NuPrint prints.".into())
            .into();
        let job = self.status_job().cloned();
        let action = status.as_ref().and_then(|s| s.action);
        h_flex()
            .h(px(40.))
            .flex_none()
            .px(px(20.))
            .gap(px(8.))
            .bg(p.surface)
            .border_t_1()
            .border_color(p.line)
            .text_size(px(SMALL))
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(80.))
                    .gap(px(4.))
                    .text_color(ink)
                    .when_some(prefix, |d, prefix| {
                        d.child(div().flex_none().font_weight(FontWeight::BOLD).child(prefix))
                    })
                    .child(div().min_w(px(0.)).truncate().child(text)),
            )
            .when_some(job, |d, job| {
                let progress = sent_fraction(job.bytes_sent, job.bytes_total);
                d.child(vertical_separator(22., p))
                    .child(div().w(px(4.)))
                    .child(badge(job_label(job.state), job_tone(job.state), p))
                    .child(
                        div()
                            .max_w(px(420.))
                            .min_w(px(0.))
                            .truncate()
                            .text_color(p.ink_muted)
                            .child(format!("{} · {}", job.title, job.printer_name)),
                    )
                    .when(job.state == nuprint_core::api::JobState::Sending, |d| {
                        d.child(div().w(px(96.)).child(progress_bar(progress, p)))
                    })
                    .when(!job.state.is_terminal(), |d| {
                        d.child(
                            Button::new("status-cancel")
                                .small()
                                .label("Cancel")
                                .on_click(cx.listener(|this, _, _, cx| this.cancel_status_job(cx))),
                        )
                    })
            })
            .when_some(action, |d, (label, view)| {
                d.child(
                    Button::new("status-action")
                        .small()
                        .label(label)
                        .on_click(cx.listener(move |this, _, window, cx| this.show_view(view, window, cx))),
                )
            })
            .when(status.is_some(), |d| {
                d.child(Button::new("status-dismiss").small().ghost().label("Dismiss").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.status = None;
                        cx.notify();
                    },
                )))
            })
    }
}

/// A row in the printer menu.
fn menu_item(
    id: &'static str,
    name: AppIcon,
    text: &'static str,
    hint_text: &'static str,
    enabled: bool,
    p: &Palette,
) -> gpui_kit::Stateful<gpui_kit::Div> {
    let p2 = *p;
    h_flex()
        .id(id)
        .h(px(34.))
        .px(px(10.))
        .gap(px(10.))
        .rounded(px(8.))
        .when(!enabled, |d| d.opacity(0.5))
        .when(enabled, |d| d.cursor_pointer().hover(move |s| s.bg(p2.surface_2)))
        .child(icon(name, 16., p.ink_muted))
        .child(div().flex_1().child(text))
        .child(div().text_size(px(HINT)).text_color(p.ink_faint).child(hint_text))
}
