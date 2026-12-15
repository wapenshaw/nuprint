//! The window's chrome, after Argus. The title row holds the logo, the printer picker and, on
//! Windows, caption buttons at the size Windows draws its own (46 × 32 px). The tab row holds only
//! the pages, with an accent pill that slides to the chosen one; each page keeps its own controls.
//! The status bar shows the version, the latest message and job, the queue and Bluetooth.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{GlobalState, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnimationExt as _, Context, FontWeight, MouseButton, MouseDownEvent, MouseMoveEvent, Role, SharedString,
    Window, WindowControlArea, anchored, deferred, div, px,
};
use nuprint_core::api::{AdapterStatus, JobState};

use super::motion::{self, Track};
use super::widgets::*;
use super::{GAP, PAGE_INSET};
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::*;
use crate::theme::{self, BODY, NORMAL, Palette, SCALE, SMALL, Tone, dp};

/// Windows' own caption button size.
const CAPTION_WIDTH: f32 = 46.;
const CAPTION_HEIGHT: f32 = 32.;
const TITLE_HEIGHT: f32 = 48.;
/// macOS draws its traffic lights over the row's start.
const TRAFFIC_LIGHTS: f32 = 84.;

impl NuPrint {
    // ---------------------------------------------------------------- title row

    /// The title row: the logo and name drag the window, the printer picker sits in the middle and,
    /// on Windows, the caption buttons end the row. Windows hit-tests minimize, maximize and close
    /// as its own buttons, so maximize keeps its snap layouts flyout.
    pub(super) fn render_title_row(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let windows = cfg!(windows);
        let brand = h_flex()
            .gap(dp(10.))
            .child(brand_mark(self.prefs.icon.clamp(0, 3) as usize, 22., p))
            .child(div().text_size(dp(BODY)).text_color(p.ink).child(self.title.clone()));
        let drag = h_flex()
            .id("title-drag")
            .h_full()
            .flex_1()
            .min_w(px(0.))
            // The traffic lights keep the system's size; the inset elsewhere follows the text.
            .pl(if cfg!(target_os = "macos") { px(TRAFFIC_LIGHTS) } else { dp(PAGE_INSET) })
            .child(brand)
            .map(|row| {
                if windows {
                    row.window_control_area(WindowControlArea::Drag)
                } else {
                    // Elsewhere the row moves the window itself, as gpui-component's title bar does.
                    row.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseDownEvent, window, _| {
                            this.title_drag = event.click_count == 1 && !window.default_prevented();
                            if event.click_count == 2 {
                                if cfg!(target_os = "macos") {
                                    window.titlebar_double_click();
                                } else {
                                    window.zoom_window();
                                }
                            }
                        }),
                    )
                    .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, _| this.title_drag = false))
                    .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, _| {
                        if event.pressed_button != Some(MouseButton::Left) {
                            this.title_drag = false;
                        } else if std::mem::take(&mut this.title_drag) {
                            window.start_window_move();
                        }
                    }))
                    .when(cfg!(target_os = "linux"), |row| {
                        row.on_mouse_down(MouseButton::Right, |event, window, _| {
                            window.show_window_menu(event.position)
                        })
                    })
                }
            });
        h_flex()
            .id("title-row")
            .relative()
            .h(dp(TITLE_HEIGHT))
            .flex_none()
            // A press here moves the window; it never starts a text selection.
            .on_mouse_down(MouseButton::Left, |_, _, cx| GlobalState::suppress_text_selection(cx))
            .child(drag)
            .when(windows, |row| {
                row.child(
                    v_flex()
                        .h_full()
                        .flex_none()
                        // Drawn after everything else, the caption buttons stay usable over a
                        // dialog's scrim, as Windows' own do.
                        .child(deferred(self.caption_buttons(p, window, cx)))
                        .child(div().w_full().flex_1().window_control_area(WindowControlArea::Drag)),
                )
            })
            // Centred on the whole row; the layer itself takes no clicks.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(self.render_printer_picker(p, window, cx)),
            )
    }

    /// Keep on top, minimize, maximize (restore while maximized) and close.
    fn caption_buttons(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ink = p.ink;
        let plain = (p.hover_strong, p.press, ink);
        let red = gpui_kit::rgb(0xc42b1c).into();
        let close = (red, gpui_kit::Hsla::from(gpui_kit::rgb(0xc42b1c)).opacity(0.9), gpui_kit::white());
        let button =
            move |id: &'static str, (hover, press, hover_ink): (gpui_kit::Hsla, gpui_kit::Hsla, gpui_kit::Hsla)| {
                div()
                    .id(id)
                    .flex_none()
                    .w(px(CAPTION_WIDTH))
                    .h(px(CAPTION_HEIGHT))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(ink)
                    .hover(move |s| s.bg(hover).text_color(hover_ink))
                    .active(move |s| s.bg(press).text_color(hover_ink))
            };
        let native = |id, area, glyph: AppIcon, colors, label: &'static str| {
            button(id, colors)
                .window_control_area(area)
                .role(Role::Button)
                .aria_label(label)
                .child(gpui_kit::component::Icon::new(glyph).size(px(14.)))
        };
        let on_top = self.prefs.on_top;
        let tip = if on_top { "Stop keeping on top" } else { "Keep on top" };
        h_flex()
            .h(px(CAPTION_HEIGHT))
            .when(crate::platform::CAN_KEEP_ON_TOP, |row| {
                row.child(
                    button("caption-on-top", plain)
                        .role(Role::Button)
                        .aria_label("Keep on top")
                        .aria_toggled(if on_top { gpui_kit::Toggled::True } else { gpui_kit::Toggled::False })
                        .tooltip(move |window, cx| Tooltip::new(tip).build(window, cx))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, window, cx| this.set_on_top(!on_top, window, cx)))
                        // Kept on top, the pin takes the accent.
                        .child(gpui_kit::component::Icon::new(AppIcon::Pin).size(px(14.)).text_color(if on_top {
                            p.accent_text
                        } else {
                            ink
                        })),
                )
            })
            .child(native("minimize", WindowControlArea::Min, AppIcon::Minimize, plain, "Minimize"))
            .child(if window.is_maximized() {
                native("restore", WindowControlArea::Max, AppIcon::Restore, plain, "Restore")
            } else {
                native("maximize", WindowControlArea::Max, AppIcon::Maximize, plain, "Maximize")
            })
            .child(native("close", WindowControlArea::Close, AppIcon::WindowClose, close, "Close"))
    }

    // ---------------------------------------------------------------- printer picker

    /// The printer jobs go to and its last check; its menu switches printers.
    fn render_printer_picker(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let printer = self.selected_printer();
        let (light, label) = printer.map(|pr| self.light_of(&pr.id)).unwrap_or((Tone::Neutral, ""));
        let paper = printer.is_none_or(|pr| self.checks.get(&pr.id).is_none_or(|c| c.paper));
        let support = printer.map(|pr| (support_label(pr.support), support_tone(pr.support)));
        // A share of the window, in screen pixels, held between two sizes in design units.
        let width = (f32::from(window.viewport_size().width) * 0.3).clamp(260. * SCALE, 420. * SCALE);
        let inset = if printer.is_some() { 6. } else { 12. };
        let p2 = *p;
        div()
            .id("printer-menu")
            .occlude()
            .flex()
            .flex_none()
            .items_center()
            .w(px(width))
            .h(theme::CONTROL)
            .pl(dp(inset))
            .pr(dp(10.))
            .gap(dp(8.))
            .rounded(dp(4.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.control)
            .cursor_pointer()
            .role(Role::ComboBox)
            .aria_label("Printer")
            .aria_expanded(self.menu_open)
            .hover(move |s| s.bg(p2.control_hover))
            .on_click(cx.listener(|this, _, _, cx| {
                this.menu_open = !this.menu_open;
                cx.notify();
            }))
            .when_some(printer, |d, _| d.child(printer_light(22., light, paper, p)))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.))
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if printer.is_some() { p.ink } else { p.ink_muted })
                    .child(printer.map(|pr| pr.name.clone()).unwrap_or_else(|| "No printer".into())),
            )
            .when(printer.is_some(), |d| {
                d.child(div().flex_none().text_size(dp(SMALL)).text_color(light_ink(light, p)).child(label))
            })
            .when_some(support.filter(|(_, tone)| *tone != Tone::Good), |d, (text, tone)| d.child(badge(text, tone, p)))
            .child(icon(AppIcon::Chevron, 14., p.ink_muted))
            // The menu lines up with the picker's outer edge, past its padding and border.
            .when(self.menu_open, |d| d.child(self.render_printer_popover(width, inset + 1., p, cx)))
    }

    fn render_printer_popover(
        &self,
        width: f32,
        inset: f32,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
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
                    .relative()
                    .h(dp(44.))
                    .px(dp(10.))
                    .gap(dp(10.))
                    .rounded(dp(4.))
                    .cursor_pointer()
                    .role(Role::MenuItemRadio)
                    .aria_selected(chosen)
                    .when(chosen, |d| {
                        d.bg(p.hover).child(
                            div().absolute().left_0().top(dp(14.)).w(dp(3.)).h(dp(16.)).rounded(dp(2.)).bg(p.accent),
                        )
                    })
                    .hover(move |s| s.bg(p2.hover_strong))
                    .on_click(cx.listener(move |this, _, window, cx| this.select_printer(id.clone(), window, cx)))
                    .child(printer_light(28., light, paper, p))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().truncate().font_weight(FontWeight::MEDIUM).child(printer.name.clone()))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(dp(SMALL))
                                    .text_color(light_ink(light, p))
                                    .child(format!("{label} · {}", support_label(printer.support))),
                            ),
                    )
            })
            .collect();
        let can_check = self.selected.is_some() && self.checking.is_none();
        deferred(
            anchored().anchor(Anchor::TopLeft).snap_to_window_with_margin(dp(8.)).child(
                v_flex()
                    .id("printer-popover")
                    .occlude()
                    .mt(dp(36.))
                    .ml(dp(-inset))
                    .w(px(width.max(300. * SCALE)))
                    .p(dp(4.))
                    .gap(dp(2.))
                    .rounded(dp(8.))
                    .border_1()
                    .border_color(p.stroke_strong)
                    .bg(p.flyout)
                    .role(Role::Menu)
                    .when(!rows.is_empty(), |d| {
                        d.child(div().px(dp(10.)).h(dp(28.)).flex().items_center().child(field_label("Print to", p)))
                    })
                    .children(rows)
                    .when(self.printers.is_empty(), |d| {
                        d.child(
                            muted("No printer saved yet. Turn the printer on, then find it.", p).px(dp(10.)).py(dp(8.)),
                        )
                    })
                    .child(div().px(dp(4.)).py(dp(4.)).child(separator(p)))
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
                            this.show_view(View::Printers, window, cx);
                            this.find_printers(window, cx);
                        }),
                    ))
                    .child(
                        menu_item("menu-manage", AppIcon::Printer, "Manage printers…", "", true, p)
                            .on_click(cx.listener(|this, _, window, cx| this.show_view(View::Printers, window, cx))),
                    )
                    // Drops open from the control: a short fade and slide, no bounce.
                    .with_animation(
                        "printer-popover-enter",
                        theme::animation(NORMAL, theme::ease_out, cx),
                        |menu, t| menu.opacity(t).mt(dp(28. + 8. * t)),
                    ),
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

    // ---------------------------------------------------------------- tab row

    /// The pages as tabs, the same on every page: switching changes only the colours and the
    /// sliding pill, never a label's weight or the row's contents, so nothing in the row moves.
    pub(super) fn render_tab_row(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let current = self.view.tab();
        let track = Track::of("tabs", window, cx);
        let mark = motion::mark(&track, current, ("tabs", "mark"), window, cx);
        let waiting = self.jobs.iter().filter(|j| !j.state.is_terminal()).count();
        let p2 = *p;
        let tabs = h_flex()
            .id("tabs")
            .relative()
            .h(dp(36.))
            .gap(dp(2.))
            .role(Role::TabList)
            .child(motion::probe(&track, None))
            .children(View::TABS.iter().enumerate().map(|(index, name)| {
                let chosen = index == current;
                h_flex()
                    .id(("tab", index))
                    .relative()
                    .h(dp(32.))
                    .px(dp(12.))
                    .gap(dp(6.))
                    .rounded(dp(4.))
                    .cursor_pointer()
                    .role(Role::Tab)
                    .aria_label(*name)
                    .aria_selected(chosen)
                    .text_size(dp(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if chosen { p.ink } else { p.ink_muted })
                    .hover(move |s| s.bg(p2.hover).text_color(p2.ink))
                    .active(move |s| s.bg(p2.press))
                    .on_click(cx.listener(move |this, _, window, cx| this.show_tab(index, window, cx)))
                    .child(motion::probe(&track, Some(index)))
                    .child(*name)
                    .when(index == 1 && waiting > 0, |d| {
                        d.child(
                            div()
                                .min_w(dp(18.))
                                .h(dp(18.))
                                .px(dp(5.))
                                .rounded(dp(9.))
                                .bg(p.accent)
                                .text_color(p.accent_ink)
                                .text_size(dp(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(waiting.to_string()),
                        )
                    })
            }))
            // The 16 × 3 px pill, centred under the chosen tab's label.
            .when_some(mark, |row, at| {
                row.child(
                    div()
                        .absolute()
                        .left(at.origin.x + at.size.width / 2. - dp(8.))
                        .top(at.origin.y + at.size.height - dp(4.))
                        .w(dp(16.))
                        .h(dp(3.))
                        .rounded(dp(2.))
                        .bg(p.accent),
                )
            });
        h_flex()
            .h(dp(44.))
            .flex_none()
            .pl(dp(PAGE_INSET - 12.))
            .pr(dp(PAGE_INSET))
            .pb(dp(6.))
            .gap(dp(GAP))
            .child(tabs)
            // The rest of the row drags the window.
            .child(div().flex_1().h_full().when(cfg!(windows), |d| d.window_control_area(WindowControlArea::Drag)))
            .child(self.palette_trigger(p, window, cx))
    }

    // ---------------------------------------------------------------- status bar

    pub(super) fn render_status_bar(
        &self,
        p: &Palette,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let status = self.status.clone();
        let tone = status.as_ref().map(|s| s.tone).unwrap_or(Tone::Neutral);
        let ink = match tone {
            Tone::Bad => p.bad_ink,
            Tone::Good => p.good_ink,
            _ => p.ink_muted,
        };
        let text: SharedString = status
            .as_ref()
            .map(|s| s.text.clone())
            .unwrap_or_else(|| "Ready. Keep the printer's phone app closed while NuPrint prints.".into())
            .into();
        let job = self.status_job().cloned();
        let action = status.as_ref().and_then(|s| s.action);
        let update = self.update_info().map(|info| info.version.clone());
        let version_tip: SharedString = match &update {
            Some(version) => format!("NuPrint {version} is available").into(),
            None => "Updates".into(),
        };
        let (adapter_label, _, adapter_tone) = adapter_text(self.adapter);
        let p2 = *p;
        let bluetooth_dot = match self.adapter {
            AdapterStatus::Ready => p.light_good,
            AdapterStatus::Unknown => p.ink_faint,
            _ => p.light_dot(adapter_tone),
        };
        h_flex()
            .h(dp(40.))
            .flex_none()
            .px(dp(PAGE_INSET))
            .gap(dp(8.))
            .text_size(dp(SMALL))
            .child(
                pill("version", update.as_ref().map(|_| p.accent), format!("v{}", self.app_info.version), p)
                    .cursor_pointer()
                    .hover(move |s| s.text_color(p2.ink))
                    .tooltip(move |window, cx| Tooltip::new(version_tip.clone()).build(window, cx))
                    .on_click(
                        cx.listener(|this, _, window, cx| this.show_view(View::Settings(Section::Updates), window, cx)),
                    ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w(dp(80.))
                    .gap(dp(6.))
                    .text_color(ink)
                    .when(status.is_some(), |d| {
                        d.child(icon(
                            match tone {
                                Tone::Good => AppIcon::Check,
                                Tone::Bad | Tone::Warn => AppIcon::Alert,
                                _ => AppIcon::Info,
                            },
                            14.,
                            ink,
                        ))
                    })
                    .child(div().min_w(px(0.)).truncate().child(text)),
            )
            .when_some(job, |d, job| {
                let progress = sent_fraction(job.bytes_sent, job.bytes_total);
                d.child(vertical_separator(18., p))
                    .child(badge(job_label(job.state), job_tone(job.state), p))
                    .child(
                        div()
                            .max_w(dp(320.))
                            .min_w(px(0.))
                            .truncate()
                            .text_color(p.ink_muted)
                            .child(format!("{} · {}", job.title, job.printer_name)),
                    )
                    .when(job.state == JobState::Sending, |d| {
                        d.child(div().w(dp(96.)).child(progress_bar(progress, p)))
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
            .when(!self.fault.is_empty() || self.held, |d| {
                let (dot, text) =
                    if self.fault.is_empty() { (p.light_warn, "Queue held") } else { (p.light_bad, "Queue stopped") };
                d.child(
                    pill("queue-state", Some(dot), text, p)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| this.show_view(View::Queue, window, cx))),
                )
            })
            .child(
                pill("bluetooth", Some(bluetooth_dot), adapter_label, p)
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| this.show_view(View::Printers, window, cx))),
            )
    }
}

/// The words beside a printer light; busy uses the accent.
fn light_ink(tone: Tone, p: &Palette) -> gpui_kit::Hsla {
    if tone == Tone::Active { p.accent_text } else { p.tone_ink(tone) }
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
        .h(dp(34.))
        .px(dp(10.))
        .gap(dp(10.))
        .rounded(dp(4.))
        .role(Role::MenuItem)
        .when(!enabled, |d| d.opacity(0.45))
        .when(enabled, |d| d.cursor_pointer().hover(move |s| s.bg(p2.hover_strong)))
        .child(icon(name, 16., p.ink_muted))
        .child(div().flex_1().child(text))
        .child(div().text_size(dp(SMALL)).text_color(p.ink_faint).child(hint_text))
}
