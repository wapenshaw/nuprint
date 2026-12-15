//! The Settings page: a rail of sections on the left, as Windows Settings has, with an accent bar
//! that slides to the chosen one, and the section's setting cards on the right.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, AnyElement, Context, Div, FontWeight, ObjectFit, Role, SharedString, Window, div, img, px,
    uniform_list,
};

use super::motion::{self, Track};
use super::widgets::*;
use super::{GAP, PAGE_INSET};
use crate::app::NuPrint;
use crate::assets::{AppIcon, ICON_CHOICES};
use crate::labels::*;
use crate::state::*;
use crate::theme::{ACCENT_NAMES, Mode, Palette, Tone, dp};

const SECTIONS: [(Section, &str, AppIcon); 4] = [
    (Section::Appearance, "Appearance", AppIcon::Palette),
    (Section::Updates, "Updates", AppIcon::Update),
    (Section::Stats, "Statistics", AppIcon::Stats),
    (Section::Diagnostics, "Diagnostics", AppIcon::Pulse),
];

const RAIL_WIDTH: f32 = 240.;
/// Every activity log row is this tall, so the list can place rows it has not built.
const LOG_ROW: f32 = 24.;

/// The activity log's three columns.
fn log_columns(time: Div, level: Div, message: impl IntoElement) -> Div {
    h_flex()
        .w_full()
        .px(dp(10.))
        .gap(dp(12.))
        .child(time.w(dp(76.)).flex_none())
        .child(level.w(dp(48.)).flex_none())
        .child(div().flex_1().min_w(px(0.)).child(message))
}

/// One log line; a message too long for its column shows whole in a tooltip.
fn log_row(ix: usize, line: &nuprint_core::api::LogLine, p: &Palette) -> impl IntoElement + use<> {
    let (level, tone) = level_label(line.level);
    let message: SharedString = line.message.clone().into();
    log_columns(
        div().text_color(p.ink_faint).child(time_of_day(line.at_ms)),
        div().font_weight(FontWeight::BOLD).text_color(p.tone_ink(tone)).child(level),
        div()
            .id(("log-message", ix))
            .w_full()
            .truncate()
            .text_color(p.ink)
            .child(message.clone())
            .tooltip(move |window, cx| Tooltip::new(message.clone()).build(window, cx)),
    )
    .h(dp(LOG_ROW))
    .when(ix % 2 == 1, |row| row.bg(p.hover))
}

/// Setting cards keep a reading width in a wide window.
const SECTION_WIDTH: f32 = 860.;

impl NuPrint {
    pub(super) fn render_settings(
        &self,
        section: Section,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let current = SECTIONS.iter().position(|(s, ..)| *s == section).unwrap_or(0);
        let track = Track::of("settings-rail", window, cx);
        let mark = motion::mark(&track, current, ("settings-rail", "mark"), window, cx);
        let p2 = *p;
        let rail = v_flex()
            .id("settings-rail")
            .relative()
            .w(dp(RAIL_WIDTH))
            .flex_none()
            .gap(dp(4.))
            .role(Role::TabList)
            .child(motion::probe(&track, None))
            .children(SECTIONS.iter().enumerate().map(|(index, (section, label, name))| {
                let chosen = index == current;
                let section = *section;
                h_flex()
                    .id(("settings-section", index))
                    .relative()
                    .h(dp(36.))
                    .px(dp(16.))
                    .gap(dp(14.))
                    .rounded(dp(4.))
                    .cursor_pointer()
                    .role(Role::Tab)
                    .aria_label(*label)
                    .aria_selected(chosen)
                    .when(chosen, |d| d.bg(p.hover))
                    .hover(move |s| s.bg(p2.hover_strong))
                    .active(move |s| s.bg(p2.press))
                    .on_click(
                        cx.listener(move |this, _, window, cx| this.show_view(View::Settings(section), window, cx)),
                    )
                    .child(motion::probe(&track, Some(index)))
                    .child(icon(*name, 16., p.ink))
                    .child(div().text_color(p.ink).child(*label))
            }))
            // The 3 × 16 px accent bar, sliding between sections.
            .when_some(mark, |rail, at| {
                rail.child(
                    div()
                        .absolute()
                        .left(at.origin.x)
                        .top(at.origin.y + (at.size.height - dp(16.)) / 2.)
                        .w(dp(3.))
                        .h(dp(16.))
                        .rounded(dp(2.))
                        .bg(p.accent),
                )
            });
        let content: AnyElement = match section {
            Section::Appearance => self.appearance_section(p, window, cx).into_any_element(),
            Section::Updates => self.updates_section(p, cx).into_any_element(),
            Section::Stats => self.stats_section(p).into_any_element(),
            Section::Diagnostics => self.diagnostics_section(p, cx).into_any_element(),
        };
        h_flex().size_full().items_start().gap(dp(GAP + 8.)).pl(dp(PAGE_INSET - 4.)).child(rail.pt(dp(4.))).child(
            div().id(("settings-content", current)).flex_1().min_w(px(0.)).h_full().overflow_y_scrollbar().child(
                v_flex()
                    .w_full()
                    .max_w(dp(SECTION_WIDTH))
                    .pr(dp(PAGE_INSET))
                    .pb(dp(24.))
                    .gap(dp(GAP))
                    .child(page_title(SECTIONS[current].1, p).pt(dp(4.)))
                    .child(content)
                    // A new section's cards rise into place.
                    .with_animation(
                        ("settings-enter", current),
                        crate::theme::animation(crate::theme::SLOW, crate::theme::ease_out, cx),
                        |d, t| d.mt(dp(14. * (1. - t))),
                    ),
            ),
        )
    }

    // ---------------------------------------------------------------- appearance

    fn appearance_section(&self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let entity = cx.entity().downgrade();
        let modes: Vec<&str> = Mode::ALL.iter().map(|(_, label)| *label).collect();
        let current = Mode::ALL.iter().position(|(m, _)| m.index() == self.prefs.mode).unwrap_or(0);
        let mode = segmented("theme-mode", &modes, current, false, p, window, cx, {
            let entity = entity.clone();
            move |index, window, cx| {
                let _ = entity.update(cx, |this, cx| this.set_mode(Mode::ALL[index].0, window, cx));
            }
        });
        let motion = segmented(
            "motion",
            &["Match system", "On", "Off"],
            self.prefs.motion.clamp(0, 2) as usize,
            false,
            p,
            window,
            cx,
            move |index, _, cx| {
                let _ = entity.update(cx, |this, cx| this.set_motion(index as i32, cx));
            },
        );
        let swatches = h_flex().gap(dp(8.)).flex_wrap().children(ACCENT_NAMES.iter().map(|(name, index)| {
            let index = *index;
            swatch(("accent", index), name, Palette::accent_of(p.dark, index), self.prefs.accent == index as i32, p)
                .on_click(cx.listener(move |this, _, window, cx| this.set_accent(index, window, cx)))
        }));
        let p2 = *p;
        let icons =
            h_flex().gap(dp(10.)).flex_wrap().children(ICON_CHOICES.iter().enumerate().map(|(index, (label, _))| {
                let chosen = self.prefs.icon == index as i32;
                v_flex()
                    .id(("icon-choice", index))
                    .w(dp(112.))
                    .pt(dp(12.))
                    .pb(dp(10.))
                    .px(dp(6.))
                    .gap(dp(6.))
                    .items_center()
                    .rounded(dp(8.))
                    .cursor_pointer()
                    .role(Role::RadioButton)
                    .aria_label(*label)
                    .aria_selected(chosen)
                    .border(dp(if chosen { 2. } else { 1. }))
                    .border_color(if chosen { p.accent } else { p.stroke_strong })
                    .bg(if chosen { p.accent_soft } else { p.control })
                    .when(!chosen, |d| d.hover(move |s| s.bg(p2.control_hover)))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_icon(index, cx)))
                    .child(img(self.icon_images[index].clone()).size(dp(56.)).object_fit(ObjectFit::Contain))
                    .child(
                        div()
                            .font_weight(if chosen { FontWeight::SEMIBOLD } else { FontWeight::NORMAL })
                            .text_color(if chosen { p.accent_text } else { p.ink })
                            .child(*label),
                    )
            }));
        let accent_hint: SharedString = match crate::platform::system_accent() {
            Some(_) => "System follows the accent colour set in the system's settings.".into(),
            None => "System uses Fluent blue here: this system has no accent colour NuPrint can read.".into(),
        };
        v_flex()
            .gap(dp(4.))
            .child(setting_card(AppIcon::Theme, "Theme", Some("Light, dark or as the system is set".into()), p).child(mode))
            .child(
                card(p)
                    .child(setting_head(AppIcon::Palette, "Accent colour", Some(accent_hint), p))
                    .child(div().px(dp(52.)).pb(dp(16.)).child(swatches)),
            )
            .child(
                card(p)
                    .child(setting_head(
                        AppIcon::AppWindow,
                        "App icon",
                        Some("Shown as the logo in the title row. The window and taskbar keep the NuPrint icon.".into()),
                        p,
                    ))
                    .child(div().px(dp(52.)).pb(dp(16.)).child(icons)),
            )
            .child(
                setting_card(
                    AppIcon::Motion,
                    "Animations",
                    Some("Sliding indicators, page transitions and reveals. Match system follows the system's reduced motion setting.".into()),
                    p,
                )
                .child(motion),
            )
            .when(crate::platform::CAN_KEEP_ON_TOP, |d| {
                d.child(
                    setting_card(
                        AppIcon::Pin,
                        "Keep NuPrint above other windows",
                        Some("Also the pin in the title row.".into()),
                        p,
                    )
                    .child(
                        Switch::new("on-top")
                            .checked(self.prefs.on_top)
                            .on_click(cx.listener(|this, on: &bool, window, cx| this.set_on_top(*on, window, cx))),
                    ),
                )
            })
    }

    // ---------------------------------------------------------------- updates

    fn updates_section(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let job_active = self.jobs.iter().any(|j| j.state.is_active());
        let info = self.update_info().cloned();
        if crate::store::installed() {
            return v_flex().gap(dp(GAP)).child(
                panel(Some(format!("NuPrint {}", self.app_info.version).into()), p)
                    .child(muted("The Microsoft Store keeps this copy of NuPrint up to date.", p)),
            );
        }
        v_flex()
            .gap(dp(GAP))
            .child(
                panel(Some(format!("NuPrint {}", self.app_info.version).into()), p)
                    .child(
                        h_flex()
                            .gap(dp(12.))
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
                    .child(hint(
                        "A check asks GitHub, where NuPrint is published, for the newest release. Nothing about you, \
                         your printers or your documents is sent.",
                        p,
                    )),
            )
            .child(
                setting_card(AppIcon::Refresh, "Check for updates when NuPrint starts", None, p).child(
                    Switch::new("check-at-start")
                        .checked(self.prefs.check_updates)
                        .on_click(cx.listener(|this, on: &bool, _, cx| this.set_check_updates(*on, cx))),
                ),
            )
            .when_some(info, |d, info| {
                d.child(
                    panel(Some(format!("NuPrint {} is available", info.version).into()), p)
                        .when(!info.notes.is_empty(), |d| {
                            d.child(
                                div()
                                    .id("update-notes")
                                    .h(dp(180.))
                                    .overflow_y_scroll()
                                    .rounded(dp(4.))
                                    .border_1()
                                    .border_color(p.stroke)
                                    .bg(p.field)
                                    .p(dp(10.))
                                    .child(body(info.notes.clone(), p)),
                            )
                        })
                        .child(
                            h_flex()
                                .gap(dp(12.))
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

    fn diagnostics_section(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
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
        // Only the rows in view are built, however long the log grows.
        let p2 = *p;
        let rows = uniform_list(
            "activity-log",
            self.logs.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, _| {
                range.filter_map(|ix| this.logs.get(ix).map(|line| log_row(ix, line, &p2))).collect::<Vec<_>>()
            }),
        )
        .track_scroll(&self.log_scroll)
        .size_full();
        let log_table = v_flex()
            .w_full()
            .h(dp(260.))
            .rounded(dp(4.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.field)
            .overflow_hidden()
            .font_family(mono.clone())
            .text_size(dp(12.))
            .child(
                log_columns(div().child("Time (UTC)"), div().child("Level"), "Message")
                    .py(dp(6.))
                    .border_b_1()
                    .border_color(p.stroke)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink_muted),
            )
            .child(if self.logs.is_empty() {
                div().p(dp(10.)).child(muted("Nothing logged yet.", p)).into_any_element()
            } else {
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.))
                    .child(rows)
                    .vertical_scrollbar(&self.log_scroll)
                    .into_any_element()
            });
        v_flex()
            .gap(dp(GAP))
            .child(panel(Some("This app".into()), p).children(facts(app_facts.to_vec())))
            .child(
                panel(Some("Last connection check".into()), p)
                    .when(check_facts.is_empty(), |d| {
                        d.child(muted(
                            "No check yet. Use “Check connection” in the printer menu or on the Printers page.",
                            p,
                        ))
                    })
                    .children(facts(check_facts)),
            )
            .child(
                panel(Some(format!("Activity log · {}", plural(self.logs.len(), "line", "lines")).into()), p)
                    .child(log_table),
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
                            .gap(dp(12.))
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
