//! The command palette (Ctrl+K, or Cmd+K on macOS): gpui-component's `Command` over every page,
//! action, printer and appearance choice, filtered as you type. Items bound to a key show it, and
//! the item for what is currently chosen carries a check.

use std::rc::Rc;

use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
use gpui_kit::component::kbd::Kbd;
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Action, AnimationExt as _, BoxShadow, Context, Window, div, hsla, px};
use nuprint_protocol::Density;

use super::widgets::*;
use super::{CONTEXT, OpenFile, OpenPalette, Page1, Page2, Page3, Page4, Print, SavePng};
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::capitalize;
use crate::state::*;
use crate::theme::{self, ACCENT_NAMES, CONTROL, CONTROL_TEXT, Mode, Palette, dp};

/// What a palette item does besides dispatching its action, if it has one.
#[derive(Clone)]
enum Run {
    /// The item's action does the work.
    Action,
    View(View),
    Source(SourceMode),
    Density(Density),
    Printer(String),
    FindPrinters,
    CheckPrinter(String),
    ToggleHold,
    Mode(Mode),
    Accent(usize),
    OnTop(bool),
    Onboarding,
}

/// One palette row before it becomes a `CommandItem`.
struct Entry {
    label: String,
    icon: AppIcon,
    keywords: &'static [&'static str],
    action: Option<Box<dyn Action>>,
    checked: bool,
    disabled: bool,
    run: Run,
}

impl Entry {
    fn new(label: impl Into<String>, icon: AppIcon, run: Run) -> Self {
        Self { label: label.into(), icon, keywords: &[], action: None, checked: false, disabled: false, run }
    }

    fn action(mut self, action: impl Action) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    fn keywords(mut self, keywords: &'static [&'static str]) -> Self {
        self.keywords = keywords;
        self
    }

    fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl NuPrint {
    pub(crate) fn open_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let state = cx.new(|cx| CommandState::new(window, cx));
        state.update(cx, |state, cx| state.focus(window, cx));
        self.palette = Some(state);
        self.menu_open = false;
        cx.notify();
    }

    pub(crate) fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.take().is_some() {
            self.focus.focus(window, cx);
            cx.notify();
        }
    }

    fn run_command(&mut self, run: Run, window: &mut Window, cx: &mut Context<Self>) {
        self.close_palette(window, cx);
        match run {
            Run::Action => {}
            Run::View(view) => self.show_view(view, window, cx),
            Run::Source(mode) => {
                self.show_view(View::Print, window, cx);
                self.set_source_mode(mode, window, cx);
            }
            Run::Density(density) => self.set_density(density, window, cx),
            Run::Printer(id) => self.select_printer(id, window, cx),
            Run::FindPrinters => {
                self.show_view(View::Printers, window, cx);
                self.find_printers(window, cx);
            }
            Run::CheckPrinter(id) => {
                self.show_view(View::Printers, window, cx);
                self.check_printer(id, window, cx);
            }
            Run::ToggleHold => self.toggle_hold(window, cx),
            Run::Mode(mode) => self.set_mode(mode, window, cx),
            Run::Accent(accent) => self.set_accent(accent, window, cx),
            Run::OnTop(on) => self.set_on_top(on, window, cx),
            Run::Onboarding => self.open_onboarding(cx),
        }
    }

    /// The palette's groups, each a heading and its rows.
    fn palette_groups(&self) -> Vec<(&'static str, Vec<Entry>)> {
        let mut groups = Vec::new();
        groups.push((
            "Actions",
            vec![
                Entry::new("Print", AppIcon::Printer, Run::Action).action(Print).keywords(&["send", "job"]),
                Entry::new("Open an image or PDF…", AppIcon::Open, Run::Action)
                    .action(OpenFile)
                    .keywords(&["file", "picture", "photo", "document"]),
                Entry::new("Save the preview as PNG", AppIcon::Save, Run::Action)
                    .action(SavePng)
                    .keywords(&["export", "image"]),
                Entry::new("Find printers", AppIcon::Search, Run::FindPrinters)
                    .keywords(&["scan", "bluetooth", "discover"])
                    .disabled(self.scan.is_some()),
                Entry::new("Set up a printer step by step", AppIcon::Onboard, Run::Onboarding).keywords(&[
                    "welcome",
                    "guide",
                    "onboarding",
                    "first",
                    "start",
                ]),
                match self.selected_printer() {
                    Some(printer) => Entry::new(
                        format!("Check the connection to {}", printer.name),
                        AppIcon::Refresh,
                        Run::CheckPrinter(printer.id.clone()),
                    )
                    .keywords(&["status", "firmware", "paper"])
                    .disabled(self.checking.is_some()),
                    None => Entry::new("Check the connection", AppIcon::Refresh, Run::Action).disabled(true),
                },
                Entry::new(
                    if self.held { "Resume the queue" } else { "Hold the queue" },
                    if self.held { AppIcon::Play } else { AppIcon::Pause },
                    Run::ToggleHold,
                )
                .keywords(&["pause", "jobs"]),
            ],
        ));
        groups.push((
            "Go to",
            vec![
                Entry::new("Print", AppIcon::Receipt, Run::Action).action(Page1).checked(self.view == View::Print),
                Entry::new("Queue", AppIcon::Pause, Run::Action)
                    .action(Page2)
                    .keywords(&["jobs", "history"])
                    .checked(self.view == View::Queue),
                Entry::new("Printers", AppIcon::Bluetooth, Run::Action)
                    .action(Page3)
                    .keywords(&["devices"])
                    .checked(self.view == View::Printers),
                Entry::new("Settings", AppIcon::Palette, Run::Action).action(Page4).keywords(&["preferences"]),
                Entry::new("Appearance settings", AppIcon::Palette, Run::View(View::Settings(Section::Appearance)))
                    .keywords(&["theme", "accent", "icon"]),
                Entry::new("Update settings", AppIcon::Update, Run::View(View::Settings(Section::Updates)))
                    .keywords(&["version", "upgrade"]),
                Entry::new("Statistics", AppIcon::Stats, Run::View(View::Settings(Section::Stats)))
                    .keywords(&["chart", "paper", "usage", "history"]),
                Entry::new("Diagnostics", AppIcon::Pulse, Run::View(View::Settings(Section::Diagnostics)))
                    .keywords(&["log", "report", "debug"]),
            ],
        ));
        groups.push((
            "What to print",
            SourceMode::ALL
                .iter()
                .map(|(mode, name)| {
                    Entry::new(format!("Print {}", name.to_lowercase()), AppIcon::Receipt, Run::Source(*mode))
                        .keywords(&["source", "mode"])
                        .checked(self.mode == *mode)
                })
                .collect(),
        ));
        if let Some(profile) = self.selected_profile() {
            groups.push((
                "Darkness",
                profile
                    .densities
                    .iter()
                    .map(|density| {
                        Entry::new(format!("{} darkness", capitalize(density.as_str())), AppIcon::Theme, {
                            Run::Density(*density)
                        })
                        .keywords(&["heat", "density"])
                        .checked(self.density == *density)
                    })
                    .collect(),
            ));
        }
        if !self.printers.is_empty() {
            groups.push((
                "Printer",
                self.printers
                    .iter()
                    .map(|printer| {
                        Entry::new(
                            format!("Print to {}", printer.name),
                            AppIcon::Printer,
                            Run::Printer(printer.id.clone()),
                        )
                        .keywords(&["select", "switch"])
                        .checked(self.selected.as_deref() == Some(printer.id.as_str()))
                    })
                    .collect(),
            ));
        }
        let mode = Mode::from_index(self.prefs.mode);
        let mut appearance: Vec<Entry> = Mode::ALL
            .iter()
            .map(|(m, name)| {
                let label =
                    if *m == Mode::System { "Theme: match the system".to_owned() } else { format!("{name} theme") };
                Entry::new(label, AppIcon::Theme, Run::Mode(*m))
                    .keywords(&["dark", "light", "mode"])
                    .checked(mode == *m)
            })
            .collect();
        appearance.extend(ACCENT_NAMES.iter().map(|(name, index)| {
            Entry::new(format!("{name} accent"), AppIcon::Palette, Run::Accent(*index))
                .keywords(&["colour", "color"])
                .checked(self.prefs.accent == *index as i32)
        }));
        appearance.push(
            Entry::new(
                if self.prefs.on_top { "Stop keeping NuPrint on top" } else { "Keep NuPrint above other windows" },
                AppIcon::Pin,
                Run::OnTop(!self.prefs.on_top),
            )
            .keywords(&["pin", "topmost"]),
        );
        groups.push(("Appearance", appearance));
        groups
    }

    /// The search field at the end of the tab row that opens the palette, with its shortcut.
    pub(super) fn palette_trigger(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let p2 = *p;
        h_flex()
            .id("palette-trigger")
            .flex_none()
            .w(dp(240.))
            .h(CONTROL)
            .pl(dp(10.))
            .pr(dp(6.))
            .gap(dp(8.))
            .rounded(dp(4.))
            .border_1()
            .border_color(p.stroke)
            .bg(p.control)
            .text_size(CONTROL_TEXT)
            .text_color(p.ink_faint)
            .cursor_pointer()
            .hover(move |s| s.bg(p2.control_hover))
            .role(gpui_kit::Role::Button)
            .aria_label("Search commands")
            .on_click(cx.listener(|this, _, window, cx| this.open_palette(window, cx)))
            .child(icon(AppIcon::Find, 14., p.ink_muted))
            .child(div().flex_1().child("Search commands"))
            .children(Kbd::binding_for_action(&OpenPalette, Some(CONTEXT), window))
    }

    pub(super) fn render_palette(
        &self,
        state: &gpui_kit::Entity<CommandState>,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let groups = self.palette_groups();
        let runs: Rc<Vec<Vec<Run>>> =
            Rc::new(groups.iter().map(|(_, entries)| entries.iter().map(|e| e.run.clone()).collect()).collect());
        let mut command = Command::new(state)
            .placeholder("Type a command, page, printer or setting…")
            .aria_label("Command palette")
            .highlight_matches(true)
            .max_h(dp(380.))
            .bordered(false)
            // The card behind draws the rounded background; Command's own would square its corners.
            .bg(gpui_kit::transparent_black())
            .rounded(dp(8.));
        for (heading, entries) in groups {
            command = command.group(CommandGroup::new().label(heading).items(entries.into_iter().map(|e| {
                let mut item = CommandItem::new()
                    .label(e.label)
                    .icon(app_icon(e.icon))
                    .keywords(e.keywords.iter().copied())
                    .checked(e.checked)
                    .disabled(e.disabled);
                if let Some(action) = e.action {
                    item = item.action(action);
                }
                item
            })));
        }
        let entity = cx.entity().downgrade();
        let confirm_entity = entity.clone();
        let command = command
            .on_confirm(move |index, window, cx| {
                let Some(run) = runs.get(index.section).and_then(|rows| rows.get(index.row)).cloned() else {
                    return;
                };
                let _ = confirm_entity.update(cx, |this, cx| this.run_command(run, window, cx));
            })
            .on_cancel(move |window, cx| {
                let _ = entity.update(cx, |this, cx| this.close_palette(window, cx));
            });
        let card = v_flex()
            .id("palette")
            .occlude()
            .w(dp(600.))
            .max_w_full()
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
            .aria_label("Command palette")
            .child(command)
            .with_animation("palette-enter", theme::animation(theme::NORMAL, theme::ease_out, cx), |card, t| {
                card.opacity(t).mt(dp(-12. * (1. - t)))
            });
        div()
            .id("palette-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .pt(dp(96.))
            .px(dp(32.))
            .bg(p.scrim)
            .on_click(cx.listener(|this, _, window, cx| this.close_palette(window, cx)))
            .child(card)
    }
}
