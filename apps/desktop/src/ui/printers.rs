//! The Printers page: the saved printers, each on its card with its last check, and finding new
//! ones, with Find printers and Show unknown devices beside that section's label.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::shimmer::ShimmerText;
use gpui_kit::component::spinner::Spinner;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnimationExt as _, AnyElement, Context, Div, Window, div, px};
use nuprint_core::api::*;

use super::motion;
use super::widgets::*;
use super::{GAP, PAGE_INSET, PAGE_WIDTH};
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::theme::{Palette, Tone, dp};

impl NuPrint {
    pub(super) fn render_printers(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (adapter_label, adapter_explanation, adapter_tone) = adapter_text(self.adapter);
        let scanning = self.scan.is_some();
        let saved: Vec<Div> = self.printers.iter().map(|printer| self.printer_card(printer, p, window, cx)).collect();
        let devices: Vec<AnyElement> = self
            .found
            .iter()
            .enumerate()
            .flat_map(|(index, device)| {
                // Each device fades in as the scan finds it.
                let row = self
                    .device_row(index, device, p, cx)
                    .with_animation(
                        ("device-enter", index),
                        crate::theme::animation(crate::theme::NORMAL, crate::theme::ease_out, cx),
                        |row, t| row.opacity(t),
                    )
                    .into_any_element();
                if index == 0 { vec![row] } else { vec![separator(p).into_any_element(), row] }
            })
            .collect();
        let p2 = *p;
        div().id("printers-page").size_full().overflow_y_scrollbar().child(
            v_flex().w_full().items_center().px(dp(PAGE_INSET)).pb(dp(24.)).child(
                v_flex()
                    .w_full()
                    .max_w(dp(PAGE_WIDTH))
                    .gap(dp(GAP))
                    .child(page_title("Printers", p).pt(dp(4.)))
                    .child(section_label("Saved printers", p))
                    .when(saved.is_empty(), |d| {
                        d.child(
                            card(p)
                                .items_center()
                                .gap(dp(8.))
                                .py(dp(32.))
                                .child(icon(AppIcon::Printer, 32., p.ink_faint))
                                .child(strong("No printers saved yet", p))
                                .child(muted("Turn the printer on and keep it close, then press Find printers.", p)),
                        )
                    })
                    .children(saved)
                    .child(
                        h_flex()
                            .gap(dp(16.))
                            .child(section_label("Find printers", p))
                            .child(div().flex_1())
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
                            }),
                    )
                    .child(
                        setting_card(
                            if self.adapter == AdapterStatus::Ready {
                                AppIcon::Bluetooth
                            } else {
                                AppIcon::BluetoothOff
                            },
                            adapter_label,
                            Some(adapter_explanation.into()),
                            p,
                        )
                        .child(div().size(dp(8.)).rounded(dp(4.)).bg(if self.adapter == AdapterStatus::Unknown {
                            p2.ink_faint
                        } else {
                            p2.light_dot(adapter_tone)
                        }))
                        .when(cfg!(target_os = "macos") && self.adapter == AdapterStatus::PermissionDenied, |d| {
                            d.child(
                                Button::new("bluetooth-settings")
                                    .label("Open Bluetooth settings")
                                    .on_click(cx.listener(|this, _, _, cx| this.open_bluetooth_settings(cx))),
                            )
                        })
                        .child(
                            Button::new("recheck")
                                .icon(app_icon(AppIcon::Refresh))
                                .label("Recheck")
                                .disabled(scanning)
                                .on_click(cx.listener(|this, _, window, cx| this.refresh_adapter(window, cx))),
                        ),
                    )
                    .when(cfg!(target_os = "macos") && self.adapter == AdapterStatus::PermissionDenied, |d| {
                        d.child(hint(
                            "Turn on NuPrint in the Bluetooth privacy settings, then find printers again. If it still \
                             can't, quit and reopen NuPrint.",
                            p,
                        ))
                    })
                    .when(scanning, |d| {
                        d.child(
                            card(p)
                                .child(
                                    h_flex()
                                        .gap(dp(12.))
                                        .px(dp(16.))
                                        .h(dp(48.))
                                        .child(Spinner::new().color(p.accent))
                                        .child(
                                            ShimmerText::new("Looking for printers nearby…")
                                                .id("scanning")
                                                .highlight_color(p.accent_text),
                                        ),
                                )
                                // Until the first printer answers, rows pulse where it will appear.
                                .when(devices.is_empty(), |c| {
                                    c.child(separator(p)).child(skeleton_row()).child(skeleton_row())
                                }),
                        )
                    })
                    .when(!self.scan_error.is_empty(), |d| {
                        d.child(note("Error", self.scan_error.clone(), Tone::Bad, p))
                    })
                    .when(!devices.is_empty(), |d| d.child(card(p).children(devices)))
                    .child(hint(
                        "Only one device can talk to the printer at a time. If a printer is not found or will not \
                         connect, close the printer's phone app (or turn off the phone's Bluetooth) and try again. \
                         NuPrint does not need Bluetooth pairing for supported printers.",
                        p,
                    )),
            ),
        )
    }

    fn printer_card(&self, printer: &SavedPrinter, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let (light, light_label) = self.light_of(&printer.id);
        let check = self.checks.get(&printer.id);
        let checking = self.checking.as_deref() == Some(printer.id.as_str());
        let is_default = self.selected.as_ref() == Some(&printer.id);
        let id = printer.id.clone();
        let key = printer_key(&id);
        // The last check's result opens under the printer and closes while a new check runs.
        let result = check.filter(|c| !checking && c.error.is_empty()).map(|c| {
            let tone = if c.ok { Tone::Good } else { Tone::Warn };
            v_flex()
                .pt(dp(4.))
                .child(
                    v_flex()
                        .gap(dp(2.))
                        .px(dp(12.))
                        .py(dp(10.))
                        .rounded(dp(4.))
                        .border_1()
                        .border_color(p.stroke)
                        .bg(p.tone_bg(tone))
                        .text_color(p.tone_ink(tone))
                        .child(div().child(c.line.clone()))
                        .when(!c.flags.is_empty(), |d| d.child(div().child(format!("Status: {}", c.flags))))
                        .when(!c.firmware.is_empty(), |d| {
                            d.child(div().text_color(p.ink_muted).child(format!("Firmware {}", c.firmware)))
                        }),
                )
                .into_any_element()
        });
        let open = result.is_some();
        let revealed =
            motion::reveal(("check-result", key), open, result.unwrap_or_else(|| div().into_any_element()), window, cx);
        card(p).child(
            h_flex()
                .items_start()
                .px(dp(16.))
                .py(dp(14.))
                .gap(dp(14.))
                .child(printer_light(40., light, check.is_none_or(|c| c.paper), p))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(dp(6.))
                        .child(
                            h_flex()
                                .gap(dp(8.))
                                .flex_wrap()
                                .child(strong(printer.name.clone(), p).truncate())
                                .child(badge(support_label(printer.support), support_tone(printer.support), p))
                                .when(printer.customized, |d| d.child(badge("Edited settings", Tone::Warn, p)))
                                .when(is_default, |d| d.child(badge("Default", Tone::Active, p))),
                        )
                        .child(small(
                            format!(
                                "{}{} · {}",
                                printer.profile_name,
                                printer.firmware.as_ref().map(|f| format!(" · firmware {f}")).unwrap_or_default(),
                                light_label
                            ),
                            p,
                        ))
                        .when(!printer.profile_available, |d| {
                            d.child(note(
                                "Note",
                                "The saved profile for this printer is not available in this version of NuPrint, so \
                                 it cannot print until the app is updated.",
                                Tone::Warn,
                                p,
                            ))
                        })
                        .when(checking, |d| {
                            d.child(
                                h_flex().gap(dp(8.)).child(Spinner::new().small().color(p.accent)).child(
                                    ShimmerText::new("Checking the connection… This does not print anything.")
                                        .id(("checking", key))
                                        .highlight_color(p.accent_text),
                                ),
                            )
                        })
                        .when_some(check.filter(|c| !c.error.is_empty() && !checking), |d, c| {
                            d.child(note("Error", c.error.clone(), Tone::Bad, p))
                        })
                        .children(revealed)
                        .child(
                            h_flex()
                                .gap(dp(6.))
                                .pt(dp(2.))
                                .child({
                                    let id = id.clone();
                                    Button::new(("check", key))
                                        .icon(app_icon(AppIcon::Refresh))
                                        .label("Check connection")
                                        .disabled(self.checking.is_some())
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.check_printer(id.clone(), window, cx)
                                        }))
                                })
                                .when(!is_default, |d| {
                                    let id = id.clone();
                                    d.child(Button::new(("default", key)).label("Make default").on_click(cx.listener(
                                        move |this, _, window, cx| this.select_printer(id.clone(), window, cx),
                                    )))
                                })
                                .child({
                                    let id = id.clone();
                                    Button::new(("advanced", key)).ghost().label("Advanced").on_click(
                                        cx.listener(move |this, _, window, cx| this.ask_advanced(&id, window, cx)),
                                    )
                                })
                                .child(
                                    Button::new(("remove", key))
                                        .ghost()
                                        .label("Remove")
                                        .on_click(cx.listener(move |this, _, _, cx| this.ask_remove(&id, cx))),
                                ),
                        ),
                ),
        )
    }

    pub(super) fn device_row(
        &self,
        index: usize,
        device: &DiscoveredPrinter,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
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
            .px(dp(16.))
            .py(dp(12.))
            .gap(dp(14.))
            .child(icon(if candidate.is_some() { AppIcon::Printer } else { AppIcon::Bluetooth }, 20., p.ink_muted))
            .child(
                v_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(dp(2.))
                    .child(
                        h_flex()
                            .gap(dp(8.))
                            .child(strong(device.name.clone().unwrap_or_else(|| "Unnamed device".into()), p).truncate())
                            .child(match candidate {
                                Some(c) => badge(support_label(c.support), support_tone(c.support), p),
                                None => badge("Unknown device", Tone::Neutral, p),
                            })
                            .when(device.saved_printer_id.is_some(), |d| d.child(badge("Saved", Tone::Active, p))),
                    )
                    .child(small(meta, p)),
            )
            .children(self.signal_sparkline(&device.discovery_id, p))
            .child(
                Button::new(("inspect", index))
                    .icon(app_icon(AppIcon::Tree))
                    .label("Inspect")
                    .on_click(cx.listener(move |this, _, window, cx| this.ask_inspect(&inspect_id, window, cx))),
            )
            .child(
                Button::new(("save", index))
                    .primary()
                    .label("Save…")
                    .disabled(!can_save)
                    .on_click(cx.listener(move |this, _, _, cx| this.ask_save(&id, cx))),
            )
    }
}

/// A stable number for a printer's element ids.
fn printer_key(id: &str) -> usize {
    id.bytes().fold(5381usize, |h, b| h.wrapping_mul(33) ^ usize::from(b))
}
