//! The window, after Argus: a title row with the printer picker and the caption buttons, a tab row
//! with each page's own controls, the page, and a status bar, all over the system backdrop. Dialogs
//! and the printer menu open on top.

mod chrome;
mod dialogs;
mod gatt;
mod inspector;
mod motion;
mod onboarding;
mod palette;
mod preview;
mod printers;
mod queue;
mod settings;
mod stats;
pub(crate) mod widgets;

use gpui_kit::component::resizable::{h_resizable, resizable_panel};
use gpui_kit::component::{ActiveTheme as _, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, AnyElement, App, Context, ExternalPaths, FontWeight, KeyBinding, MouseButton, Render, Window,
    actions, container_query, div, px,
};

use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::state::*;
use crate::theme::{self, BODY, Palette, SLOW, dp};
pub(crate) use gatt::gatt_items;
use widgets::*;

/// The inspector's width on the Print page; the preview takes the rest.
pub(crate) const INSPECTOR_WIDTH: f32 = 300.;
/// The space between the window's edge and the page's cards, and between cards.
pub(crate) const PAGE_INSET: f32 = 16.;
pub(crate) const GAP: f32 = 12.;
/// Pages of reading width (Queue, Printers, Settings) centre in a wide window.
pub(crate) const PAGE_WIDTH: f32 = 1000.;

actions!(
    nuprint,
    [
        OpenFile,
        Print,
        SavePng,
        OpenSettings,
        OpenPalette,
        CloseOverlay,
        NextPage,
        PreviousPage,
        Page1,
        Page2,
        Page3,
        Page4
    ]
);

pub(super) const CONTEXT: &str = "NuPrint";

pub(crate) fn bind_keys(cx: &mut App) {
    // Cmd on macOS, Ctrl elsewhere.
    let mac = cfg!(target_os = "macos");
    let key = |cmd: &'static str, ctrl: &'static str| if mac { cmd } else { ctrl };
    cx.bind_keys([
        KeyBinding::new(key("cmd-o", "ctrl-o"), OpenFile, Some(CONTEXT)),
        KeyBinding::new(key("cmd-p", "ctrl-p"), Print, Some(CONTEXT)),
        KeyBinding::new(key("cmd-s", "ctrl-s"), SavePng, Some(CONTEXT)),
        KeyBinding::new(key("cmd-,", "ctrl-,"), OpenSettings, Some(CONTEXT)),
        // The later binding is the one shown next to the palette's search field.
        KeyBinding::new(key("cmd-shift-p", "ctrl-shift-p"), OpenPalette, Some(CONTEXT)),
        KeyBinding::new(key("cmd-k", "ctrl-k"), OpenPalette, Some(CONTEXT)),
        KeyBinding::new(key("cmd-1", "ctrl-1"), Page1, Some(CONTEXT)),
        KeyBinding::new(key("cmd-2", "ctrl-2"), Page2, Some(CONTEXT)),
        KeyBinding::new(key("cmd-3", "ctrl-3"), Page3, Some(CONTEXT)),
        KeyBinding::new(key("cmd-4", "ctrl-4"), Page4, Some(CONTEXT)),
        KeyBinding::new("ctrl-tab", NextPage, Some(CONTEXT)),
        KeyBinding::new("ctrl-shift-tab", PreviousPage, Some(CONTEXT)),
        KeyBinding::new("escape", CloseOverlay, Some(CONTEXT)),
    ]);
}

impl Render for NuPrint {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *theme::palette(cx);
        let font = cx.theme().font_family.clone();
        let page = self.render_page(&p, window, cx);
        let tab = self.view.tab();
        v_flex()
            .id("nuprint")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenFile, window, cx| {
                if this.dialog.is_none() {
                    this.show_view(View::Print, window, cx);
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
                    this.show_view(View::Settings(this.section), window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenPalette, window, cx| {
                if this.palette.is_some() {
                    this.close_palette(window, cx);
                } else {
                    this.open_palette(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Page1, window, cx| this.show_tab(0, window, cx)))
            .on_action(cx.listener(|this, _: &Page2, window, cx| this.show_tab(1, window, cx)))
            .on_action(cx.listener(|this, _: &Page3, window, cx| this.show_tab(2, window, cx)))
            .on_action(cx.listener(|this, _: &Page4, window, cx| this.show_tab(3, window, cx)))
            .on_action(cx.listener(|this, _: &NextPage, window, cx| this.show_tab(this.view.tab() + 1, window, cx)))
            .on_action(cx.listener(|this, _: &PreviousPage, window, cx| {
                this.show_tab(this.view.tab() + View::TABS.len() - 1, window, cx)
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| this.close_overlay(window, cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                if this.dialog.is_none() {
                    this.open_dropped(paths.paths(), window, cx);
                }
            }))
            .relative()
            .size_full()
            .bg(p.window)
            .text_color(p.ink)
            .text_size(dp(BODY))
            .font_family(font)
            .font_features(theme::tabular())
            .child(self.render_title_row(&p, window, cx))
            .child(self.render_tab_row(&p, window, cx))
            .child(div().relative().flex_1().min_h(px(0.)).child(
                // Each page slides up into place as it opens, as Argus's pages do.
                div().id(("page", tab)).absolute().inset_0().child(page).with_animation(
                    ("page-enter", tab),
                    theme::animation(SLOW, theme::ease_out, cx),
                    |page, t| page.top(dp(18. * (1. - t))),
                ),
            ))
            .child(self.render_status_bar(&p, window, cx))
            .child(drop_target(&p))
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
            .when_some(self.onboarding, |root, step| root.child(self.render_onboarding(step, &p, cx)))
            .when(self.dialog.is_some(), |root| root.child(self.render_dialog(&p, window, cx)))
            .when_some(self.palette.clone(), |root, state| root.child(self.render_palette(&state, &p, cx)))
    }
}

impl NuPrint {
    fn render_page(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.view {
            View::Print => self.render_print_page(p, window, cx),
            View::Queue => self.render_queue(p, window, cx).into_any_element(),
            View::Printers => self.render_printers(p, window, cx).into_any_element(),
            View::Settings(section) => self.render_settings(section, p, window, cx).into_any_element(),
        }
    }
}

impl NuPrint {
    /// The Print page decides its layout from its own width, not the window's: wide, the inspector
    /// and the preview sit side by side with a handle between them that resizes the inspector;
    /// narrow, the preview takes the page and the inspector slides in over it as a sheet.
    fn render_print_page(&mut self, p: &Palette, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let inspector = self.render_inspector(p, window, cx).into_any_element();
        let preview = self.render_preview(p, window, cx).into_any_element();
        let split = self.print_split.clone();
        let narrow = self.narrow.clone();
        let sheet_open = self.sheet_open;
        let close = cx.listener(|this, _: &gpui_kit::ClickEvent, _, cx| {
            this.sheet_open = false;
            cx.notify();
        });
        let slide = theme::animation(SLOW, theme::ease_out, cx);
        let fade = theme::animation(theme::NORMAL, theme::ease_out, cx);
        let (scrim, dialog) = (p.scrim, p.dialog);
        let view = cx.entity().downgrade();
        div()
            .size_full()
            .px(dp(PAGE_INSET))
            .pb(dp(GAP))
            .child(container_query(move |size, _, cx| {
                let is_narrow = size.width < dp(NARROW_PRINT_WIDTH);
                if narrow.replace(is_narrow) != is_narrow {
                    // The preview's header shows the sheet's button only when narrow.
                    cx.defer(move |cx| {
                        let _ = view.update(cx, |_, cx| cx.notify());
                    });
                }
                if !is_narrow {
                    return h_resizable("print-split")
                        .with_state(&split)
                        .child(
                            resizable_panel()
                                .size(dp(INSPECTOR_WIDTH))
                                .size_range(dp(260.)..dp(520.))
                                .fixed()
                                .child(div().size_full().pr(dp(GAP / 2.)).child(inspector)),
                        )
                        .child(resizable_panel().child(div().size_full().pl(dp(GAP / 2.)).child(preview)))
                        .into_any_element();
                }
                div()
                    .relative()
                    .size_full()
                    .child(preview)
                    .when(sheet_open, |page| {
                        page.child(
                            div()
                                .id("sheet-scrim")
                                .absolute()
                                .inset_0()
                                .occlude()
                                .rounded(dp(8.))
                                .bg(scrim)
                                .on_click(close)
                                .with_animation("sheet-scrim", fade, |d, t| d.opacity(t)),
                        )
                        .child(
                            div()
                                .id("sheet")
                                .occlude()
                                .absolute()
                                .top_0()
                                .bottom_0()
                                .w(dp(INSPECTOR_WIDTH))
                                .max_w_full()
                                .shadow(vec![
                                    gpui_kit::BoxShadow::new(px(0.), dp(8.), gpui_kit::hsla(0., 0., 0., 0.3))
                                        .blur_radius(dp(32.)),
                                ])
                                .rounded(dp(8.))
                                .bg(dialog)
                                .child(inspector)
                                .with_animation("sheet-enter", slide, |d, t| d.left(dp(-INSPECTOR_WIDTH * (1. - t)))),
                        )
                    })
                    .into_any_element()
            }))
            .into_any_element()
    }
}

/// Below this page width the inspector becomes a sheet over the preview.
const NARROW_PRINT_WIDTH: f32 = 680.;

/// What dropping files on the window shows: invisible until files are dragged over it.
fn drop_target(p: &Palette) -> impl IntoElement {
    let p2 = *p;
    div()
        .id("drop-target")
        .absolute()
        .inset_0()
        .p(dp(PAGE_INSET))
        .opacity(0.)
        .drag_over::<ExternalPaths>(move |style, _, _, _| style.opacity(1.).bg(p2.scrim.opacity(0.5)))
        .child(
            v_flex()
                .size_full()
                .items_center()
                .justify_center()
                .gap(dp(10.))
                .rounded(dp(8.))
                .border_2()
                .border_dashed()
                .border_color(p.accent)
                .bg(p.flyout.opacity(0.9))
                .child(icon(AppIcon::Drop, 36., p.accent_text))
                .child(div().text_size(dp(theme::SUBTITLE)).font_weight(FontWeight::SEMIBOLD).child("Drop to print"))
                .child(muted("An image or a PDF opens on the Print page.", p)),
        )
}
