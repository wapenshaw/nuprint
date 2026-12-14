//! Settings, over the dimmed window: saved printers and finding new ones, appearance, updates
//! and diagnostics.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, FontWeight, ObjectFit, SharedString, div, img, px};
use nuprint_core::api::*;

use super::widgets::*;
use crate::app::NuPrint;
use crate::assets::{AppIcon, ICON_CHOICES};
use crate::labels::*;
use crate::state::*;
use crate::theme::{ACCENT_NAMES, Mode, Palette, Tone};

const TABS: [(Page, &str, AppIcon); 4] = [
    (Page::Printers, "Printers", AppIcon::Printer),
    (Page::Appearance, "Appearance", AppIcon::Palette),
    (Page::Updates, "Updates", AppIcon::Update),
    (Page::Diagnostics, "Diagnostics", AppIcon::Pulse),
];

impl NuPrint {
    pub(super) fn render_settings(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let View::Settings(page) = self.view else { return div().into_any_element() };
        let p2 = *p;
        let nav = v_flex()
            .w(px(200.))
            .flex_none()
            .h_full()
            .px(px(10.))
            .py(px(16.))
            .gap(px(2.))
            .bg(p.bg)
            // Content masks are rectangular, so the card's rounding does not clip this.
            .rounded_l(px(13.))
            .border_r_1()
            .border_color(p.line)
            .child(
                div()
                    .px(px(10.))
                    .h(px(28.))
                    .text_size(px(SMALL))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink_muted)
                    .child("Settings"),
            )
            .children(TABS.iter().enumerate().map(|(index, (tab, label, name))| {
                let current = *tab == page;
                let tab = *tab;
                h_flex()
                    .id(("settings-tab", index))
                    .h(px(34.))
                    .px(px(10.))
                    .gap(px(10.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .when(current, |d| d.bg(p.accent))
                    .when(!current, |d| d.hover(move |s| s.bg(p2.surface_3)))
                    .on_click(cx.listener(move |this, _, window, cx| this.show_view(View::Settings(tab), window, cx)))
                    .child(icon(*name, 16., if current { p.accent_ink } else { p.ink_muted }))
                    .child(
                        div()
                            .font_weight(if current { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                            .text_color(if current { p.accent_ink } else { p.ink })
                            .child(*label),
                    )
            }));
        let content: AnyElement = match page {
            Page::Printers => self.printers_page(p, cx).into_any_element(),
            Page::Appearance => self.appearance_page(p, cx).into_any_element(),
            Page::Updates => self.updates_page(p, cx).into_any_element(),
            Page::Diagnostics => self.diagnostics_page(p, cx).into_any_element(),
        };
        let card =
            modal_card(p).w(px(880.)).max_w_full().h(px(660.)).max_h_full().child(
                h_flex().size_full().items_stretch().child(nav).child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w(px(0.))
                        .h_full()
                        .child(
                            div()
                                .id(("settings-page", page as usize))
                                .size_full()
                                .overflow_y_scrollbar()
                                .child(v_flex().px(px(24.)).pt(px(20.)).pb(px(28.)).gap(px(18.)).child(content)),
                        )
                        .child(div().absolute().top(px(14.)).right(px(14.)).child(
                            Button::new("close-settings").small().ghost().icon(app_icon(AppIcon::Close)).on_click(
                                cx.listener(|this, _, window, cx| this.show_view(View::Workspace, window, cx)),
                            ),
                        )),
                ),
            );
        let entity = cx.entity().downgrade();
        modal("settings-scrim", card, p, move |window, cx| {
            let _ = entity.update(cx, |this, cx| this.show_view(View::Workspace, window, cx));
        })
        .into_any_element()
    }

    // ---------------------------------------------------------------- printers

    fn printers_page(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let (adapter_label, adapter_text, adapter_tone) = adapter_text(self.adapter);
        let scanning = self.scan.is_some();
        let saved: Vec<Div> = self.printers.iter().map(|printer| self.printer_row(printer, p, cx)).collect();
        let devices: Vec<Div> = self.found.iter().enumerate().map(|(i, d)| self.device_row(i, d, p, cx)).collect();
        v_flex()
            .gap(px(18.))
            .child(page_title("Printers", p))
            .child(
                panel(Some("Saved printers".into()), p)
                    .when(saved.is_empty(), |d| {
                        d.child(muted("No printers saved yet. Use “Find printers” below to add one.", p))
                    })
                    .children(saved),
            )
            .child(
                panel(Some("Find printers".into()), p)
                    .child(note(adapter_label, adapter_text, adapter_tone, p))
                    .when(cfg!(target_os = "macos") && self.adapter == AdapterStatus::PermissionDenied, |d| {
                        d.child(
                            h_flex()
                                .gap(px(12.))
                                .child(
                                    Button::new("bluetooth-settings")
                                        .small()
                                        .label("Open Bluetooth settings")
                                        .on_click(cx.listener(|this, _, _, cx| this.open_bluetooth_settings(cx))),
                                )
                                .child(muted(
                                    "Turn on NuPrint there, then find printers again. If it still can't, quit and \
                                     reopen NuPrint.",
                                    p,
                                )),
                        )
                    })
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .child(if scanning {
                                Button::new("stop-scan").label("Stop scan").on_click(cx.listener(|this, _, _, cx| {
                                    this.stop_scan();
                                    cx.notify();
                                }))
                            } else {
                                Button::new("scan")
                                    .primary()
                                    .icon(app_icon(AppIcon::Search))
                                    .label("Find printers")
                                    .on_click(cx.listener(|this, _, window, cx| this.find_printers(window, cx)))
                            })
                            .child(
                                Checkbox::new("include-unknown")
                                    .label("Show unknown devices")
                                    .checked(self.include_unknown)
                                    .disabled(scanning)
                                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                        this.include_unknown = *checked;
                                        cx.notify();
                                    })),
                            )
                            .child(div().flex_1())
                            .child(
                                Button::new("recheck")
                                    .small()
                                    .ghost()
                                    .icon(app_icon(AppIcon::Refresh))
                                    .label("Recheck Bluetooth")
                                    .on_click(cx.listener(|this, _, window, cx| this.refresh_adapter(window, cx))),
                            ),
                    )
                    .when(scanning, |d| d.child(muted("Looking for printers nearby…", p)))
                    .when(!self.scan_error.is_empty(), |d| {
                        d.child(note("Error", self.scan_error.clone(), Tone::Bad, p))
                    })
                    .children(devices),
            )
            .child(hint(
                "Only one device can talk to the printer at a time. If a printer is not found or will not connect, \
                 close the printer's phone app (or turn off the phone's Bluetooth) and try again. NuPrint does not \
                 need Bluetooth pairing for supported printers.",
                p,
            ))
    }

    fn printer_row(&self, printer: &SavedPrinter, p: &Palette, cx: &mut Context<Self>) -> Div {
        let (light, _) = self.light_of(&printer.id);
        let check = self.checks.get(&printer.id);
        let checking = self.checking.as_deref() == Some(printer.id.as_str());
        let is_default = self.selected.as_ref() == Some(&printer.id);
        let id = printer.id.clone();
        let key = printer_key(&id);
        h_flex()
            .items_start()
            .px(px(14.))
            .py(px(12.))
            .gap(px(12.))
            .rounded(px(12.))
            .bg(p.surface_2)
            .child(printer_light(40., light, check.is_none_or(|c| c.paper), p))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(6.))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .flex_wrap()
                            .child(strong(printer.name.clone(), p).truncate())
                            .child(badge(support_label(printer.support), support_tone(printer.support), p))
                            .when(printer.customized, |d| d.child(badge("Edited settings", Tone::Warn, p)))
                            .when(is_default, |d| d.child(badge("Default", Tone::Active, p))),
                    )
                    .child(small(
                        format!(
                            "{}{}",
                            printer.profile_name,
                            printer.firmware.as_ref().map(|f| format!(" · firmware {f}")).unwrap_or_default()
                        ),
                        p,
                    ))
                    .when(!printer.profile_available, |d| {
                        d.child(note(
                            "Note",
                            "The saved profile for this printer is not available in this version of NuPrint, so it \
                             cannot print until the app is updated.",
                            Tone::Warn,
                            p,
                        ))
                    })
                    .when(checking, |d| d.child(body("Checking the connection… This does not print anything.", p)))
                    .when_some(check.filter(|c| !c.error.is_empty() && !checking), |d, c| {
                        d.child(note("Error", c.error.clone(), Tone::Bad, p))
                    })
                    .when_some(check.filter(|c| c.error.is_empty() && !checking), |d, c| {
                        let tone = if c.ok { Tone::Good } else { Tone::Warn };
                        d.child(
                            v_flex()
                                .gap(px(2.))
                                .p(px(10.))
                                .rounded(px(8.))
                                .bg(p.tone_bg(tone))
                                .text_color(p.tone_ink(tone))
                                .child(div().child(c.line.clone()))
                                .when(!c.flags.is_empty(), |d| d.child(div().child(format!("Status: {}", c.flags))))
                                .when(!c.firmware.is_empty(), |d| {
                                    d.child(div().text_color(p.ink_muted).child(format!("Firmware {}", c.firmware)))
                                }),
                        )
                    })
                    .child(
                        h_flex()
                            .gap(px(6.))
                            .child({
                                let id = id.clone();
                                Button::new(("check", key))
                                    .small()
                                    .label("Check connection")
                                    .disabled(self.checking.is_some())
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.check_printer(id.clone(), window, cx)
                                    }))
                            })
                            .when(!is_default, |d| {
                                let id = id.clone();
                                d.child(Button::new(("default", key)).small().label("Make default").on_click(
                                    cx.listener(move |this, _, window, cx| this.select_printer(id.clone(), window, cx)),
                                ))
                            })
                            .child({
                                let id = id.clone();
                                Button::new(("advanced", key)).small().ghost().label("Advanced").on_click(
                                    cx.listener(move |this, _, window, cx| this.ask_advanced(&id, window, cx)),
                                )
                            })
                            .child(
                                Button::new(("remove", key))
                                    .small()
                                    .ghost()
                                    .label("Remove")
                                    .on_click(cx.listener(move |this, _, _, cx| this.ask_remove(&id, cx))),
                            ),
                    ),
            )
    }

    fn device_row(&self, index: usize, device: &DiscoveredPrinter, p: &Palette, cx: &mut Context<Self>) -> Div {
        let candidate = device.candidates.first();
        let meta = format!(
            "{} · {}",
            device.rssi.map(|r| format!("Signal {r} dBm")).unwrap_or_else(|| "Signal unknown".into()),
            candidate.map(|c| c.display_name.clone()).unwrap_or_else(|| "No matching printer model".into())
        );
        let can_save = candidate.is_some() && device.saved_printer_id.is_none();
        let id = device.discovery_id.clone();
        let inspect_id = id.clone();
        h_flex()
            .px(px(14.))
            .py(px(12.))
            .gap(px(12.))
            .rounded(px(12.))
            .bg(p.surface_2)
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(4.))
                    .child(
                        h_flex()
                            .gap(px(8.))
                            .child(strong(device.name.clone().unwrap_or_else(|| "Unnamed device".into()), p).truncate())
                            .child(match candidate {
                                Some(c) => badge(support_label(c.support), support_tone(c.support), p),
                                None => badge("Unknown device", Tone::Neutral, p),
                            })
                            .when(device.saved_printer_id.is_some(), |d| d.child(badge("Saved", Tone::Active, p))),
                    )
                    .child(small(meta, p)),
            )
            .child(
                Button::new(("inspect", index))
                    .small()
                    .label("Inspect")
                    .on_click(cx.listener(move |this, _, window, cx| this.ask_inspect(&inspect_id, window, cx))),
            )
            .child(
                Button::new(("save", index))
                    .small()
                    .primary()
                    .label("Save…")
                    .disabled(!can_save)
                    .on_click(cx.listener(move |this, _, _, cx| this.ask_save(&id, cx))),
            )
    }

    // ---------------------------------------------------------------- appearance

    fn appearance_page(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity().downgrade();
        let modes: Vec<&str> = Mode::ALL.iter().map(|(_, label)| *label).collect();
        let current = Mode::ALL.iter().position(|(m, _)| m.index() == self.prefs.mode).unwrap_or(0);
        let mode = segmented("theme-mode", &modes, current, false, p, move |index, window, cx| {
            let _ = entity.update(cx, |this, cx| this.set_mode(Mode::ALL[index].0, window, cx));
        });
        let swatches = h_flex().gap(px(8.)).flex_wrap().children(ACCENT_NAMES.iter().map(|(name, index)| {
            let index = *index;
            swatch(
                ("accent", index),
                name,
                crate::theme::Palette::accent_of(p.dark, index),
                self.prefs.accent == index as i32,
                p,
            )
            .on_click(cx.listener(move |this, _, window, cx| this.set_accent(index, window, cx)))
        }));
        let p2 = *p;
        let icons = h_flex().gap(px(10.)).children(ICON_CHOICES.iter().enumerate().map(|(index, (label, _))| {
            let chosen = self.prefs.icon == index as i32;
            v_flex()
                .id(("icon-choice", index))
                .w(px(112.))
                .pt(px(12.))
                .pb(px(10.))
                .px(px(6.))
                .gap(px(6.))
                .items_center()
                .rounded(px(12.))
                .cursor_pointer()
                .border(px(if chosen { 2. } else { 1. }))
                .border_color(if chosen { p.accent } else { p.line_strong })
                .when(chosen, |d| d.bg(p.accent_soft))
                .when(!chosen, |d| d.hover(move |s| s.bg(p2.surface_2)))
                .on_click(cx.listener(move |this, _, _, cx| this.set_icon(index, cx)))
                .child(img(self.icon_images[index].clone()).size(px(56.)).object_fit(ObjectFit::Contain))
                .child(
                    div()
                        .font_weight(if chosen { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM })
                        .text_color(if chosen { p.accent_text } else { p.ink })
                        .child(*label),
                )
        }));
        v_flex()
            .gap(px(18.))
            .child(page_title("Appearance", p))
            .child(field_group("Mode", None, h_flex().child(mode), p))
            .child(field_group("Accent colour", None, swatches, p))
            .child(field_group(
                "App icon",
                None,
                v_flex()
                    .gap(px(8.))
                    .child(icons)
                    .child(hint("Shown as the logo in the toolbar. The window and taskbar keep the NuPrint icon.", p)),
                p,
            ))
    }

    // ---------------------------------------------------------------- updates

    fn updates_page(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let job_active = self.jobs.iter().any(|j| j.state.is_active());
        let info = self.update_info().cloned();
        if crate::store::installed() {
            return v_flex().gap(px(18.)).child(page_title("Updates", p)).child(
                panel(Some(format!("NuPrint {}", self.app_info.version).into()), p)
                    .child(muted("The Microsoft Store keeps this copy of NuPrint up to date.", p)),
            );
        }
        v_flex()
            .gap(px(18.))
            .child(page_title("Updates", p))
            .child(
                panel(Some(format!("NuPrint {}", self.app_info.version).into()), p)
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .child(
                                Button::new("check-updates")
                                    .label(if self.update_checking { "Checking…" } else { "Check for updates" })
                                    .loading(self.update_checking)
                                    .disabled(self.update_checking || self.update_installing)
                                    .on_click(
                                        cx.listener(|this, _, window, cx| this.check_for_update(false, window, cx)),
                                    ),
                            )
                            .when(self.update_newest, |d| d.child(muted("This is the newest version.", p))),
                    )
                    .child(
                        Checkbox::new("check-at-start")
                            .label("Check for updates when NuPrint starts")
                            .checked(self.prefs.check_updates)
                            .on_click(cx.listener(|this, on: &bool, _, cx| this.set_check_updates(*on, cx))),
                    )
                    .child(hint(
                        "A check asks GitHub, where NuPrint is published, for the newest release. Nothing about you, \
                         your printers or your documents is sent.",
                        p,
                    )),
            )
            .when_some(info, |d, info| {
                d.child(
                    panel(Some(format!("NuPrint {} is available", info.version).into()), p)
                        .when(!info.notes.is_empty(), |d| {
                            d.child(
                                div()
                                    .id("update-notes")
                                    .h(px(180.))
                                    .overflow_y_scroll()
                                    .rounded(px(8.))
                                    .border_1()
                                    .border_color(p.line)
                                    .bg(p.field)
                                    .p(px(10.))
                                    .child(body(info.notes.clone(), p)),
                            )
                        })
                        .child(
                            h_flex()
                                .gap(px(12.))
                                .when(info.can_install, |d| {
                                    d.child(
                                        Button::new("install")
                                            .primary()
                                            .label(if self.update_installing {
                                                "Installing…"
                                            } else {
                                                "Install and restart"
                                            })
                                            .loading(self.update_installing)
                                            .disabled(job_active || self.update_installing)
                                            .on_click(
                                                cx.listener(|this, _, window, cx| this.install_update(window, cx)),
                                            ),
                                    )
                                })
                                .child(
                                    Button::new("release-page")
                                        .label(if info.can_install { "Release page" } else { "Download" })
                                        .on_click(cx.listener(|this, _, _, cx| this.open_release_page(cx))),
                                ),
                        )
                        .child(hint(
                            if !info.can_install {
                                "Download the package for your system from the release page and open it to install \
                                 the update."
                            } else if job_active {
                                "A job is printing. Install the update when it has finished."
                            } else {
                                "NuPrint closes, installs the update and opens again. Waiting jobs are kept."
                            },
                            p,
                        )),
                )
            })
            .when(!self.update_error.is_empty(), |d| d.child(note("Error", self.update_error.clone(), Tone::Bad, p)))
    }

    // ---------------------------------------------------------------- diagnostics

    fn diagnostics_page(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let mono: SharedString = cx.theme().mono_font_family.clone();
        let info = &self.app_info;
        let app_facts = [
            ("Version", format!("NuPrint {}", info.version), false),
            ("Renderer", info.renderer_version.clone(), false),
            ("System", info.os.clone(), false),
            (
                "PDF",
                if info.pdf_available {
                    "Available".into()
                } else {
                    info.pdf_error.clone().unwrap_or_else(|| "Not available".into())
                },
                false,
            ),
            ("Data folder", info.data_dir.clone().unwrap_or_else(|| "In memory only".into()), true),
        ];
        let check_facts: Vec<(&str, String, bool)> = match &self.last_check {
            Some((id, c)) => vec![
                (
                    "Printer",
                    self.printers.iter().find(|pr| &pr.id == id).map(|pr| pr.name.clone()).unwrap_or_default(),
                    false,
                ),
                ("Result", (if c.ready { "Ready to print" } else { "Not ready" }).into(), false),
                ("Status", c.status_text.clone(), false),
                ("Firmware", c.firmware.clone().unwrap_or_else(|| "Unknown".into()), false),
                ("Write size", format!("{} bytes", c.max_write_len), false),
                ("Raw status", c.raw_status_hex.clone(), true),
                ("Checked at", format!("{} UTC", time_of_day(c.checked_ms)), false),
            ],
            None => Vec::new(),
        };
        let facts = |rows: Vec<(&str, String, bool)>| {
            rows.into_iter().map(|(k, v, is_mono)| fact_row(k, v, is_mono.then(|| mono.clone()), p)).collect::<Vec<_>>()
        };
        let logs: Vec<Div> = self
            .logs
            .iter()
            .map(|line| {
                let (level, tone) = level_label(line.level);
                h_flex()
                    .items_start()
                    .gap(px(8.))
                    .child(div().flex_none().text_color(p.ink_faint).child(time_of_day(line.at_ms)))
                    .child(
                        div()
                            .w(px(44.))
                            .flex_none()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.tone_ink(tone))
                            .child(level),
                    )
                    .child(div().flex_1().min_w(px(0.)).child(line.message.clone()))
            })
            .collect();
        v_flex()
            .gap(px(18.))
            .child(page_title("Diagnostics", p))
            .child(panel(Some("This app".into()), p).children(facts(app_facts.to_vec())))
            .child(
                panel(Some("Last connection check".into()), p)
                    .when(check_facts.is_empty(), |d| {
                        d.child(muted("No check yet. Use “Check connection” in the printer menu or in Printers.", p))
                    })
                    .children(facts(check_facts)),
            )
            .child(
                panel(Some("Activity log".into()), p).child(
                    code_box("activity-log", 200., p, mono.clone())
                        .when(logs.is_empty(), |d| d.child(muted("Nothing logged yet.", p)))
                        .child(v_flex().gap(px(2.)).children(logs)),
                ),
            )
            .child(
                panel(Some("Share a report".into()), p)
                    .child(muted(
                        "A report lists the app version, printer models, recent job outcomes and the log. Printer \
                         names and addresses are left out unless you include them.",
                        p,
                    ))
                    .child(
                        Checkbox::new("include-ids")
                            .label("Include printer names and addresses")
                            .checked(self.include_ids)
                            .on_click(cx.listener(|this, on: &bool, _, cx| {
                                this.include_ids = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex()
                            .gap(px(12.))
                            .child(
                                Button::new("export")
                                    .primary()
                                    .label("Export…")
                                    .disabled(self.exporting)
                                    .on_click(cx.listener(|this, _, window, cx| this.export_report(window, cx))),
                            )
                            .child(
                                Button::new("preview-report")
                                    .label("Preview report")
                                    .on_click(cx.listener(|this, _, window, cx| this.preview_report(window, cx))),
                            ),
                    )
                    .when_some(self.report.as_ref(), |d, report| match report {
                        Ok(text) => d.child(code_box("report", 220., p, mono.clone()).child(text.clone())),
                        Err(error) => d.child(note("Error", error.clone(), Tone::Bad, p)),
                    }),
            )
    }
}

/// A stable number for a printer's element ids.
fn printer_key(id: &str) -> usize {
    id.bytes().fold(5381usize, |h, b| h.wrapping_mul(33) ^ usize::from(b))
}
