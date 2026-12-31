//! Confirmation and editing dialogs, as Fluent's content dialog: a title, the body and a footer
//! band of buttons on a raised card, centred over the dimmed window. The scrim fades and the card
//! rises in; both close at once.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::input::{Input, Textarea};
use gpui_kit::component::radio::Radio;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{ActiveTheme as _, Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnimationExt as _, AnyElement, BoxShadow, Context, Div, FontWeight, SharedString, Window, div, hsla, px,
};
use nuprint_core::api::SupportLevel;
use serde_json::Value;

use super::widgets::*;
use crate::app::NuPrint;
use crate::labels::*;
use crate::state::*;
use crate::theme::{Palette, Tone, dp};

impl NuPrint {
    pub(super) fn render_dialog(
        &self,
        p: &Palette,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let Some(dialog) = &self.dialog else { return div().into_any_element() };
        let (title, width, body, footer): (SharedString, f32, Vec<AnyElement>, Vec<AnyElement>) = match dialog {
            Dialog::Save(save) => self.save_dialog(save, p, cx),
            Dialog::Remove { name, .. } => (
                format!("Remove {name}?").into(),
                480.,
                vec![
                    muted(
                        "NuPrint forgets this printer and its settings. Jobs already in the history stay. You can \
                         add it again by finding it.",
                        p,
                    )
                    .into_any_element(),
                ],
                vec![
                    cancel(cx),
                    Button::new("confirm-remove")
                        .danger()
                        .label("Remove printer")
                        .on_click(cx.listener(|this, _, window, cx| this.confirm_remove(window, cx)))
                        .into_any_element(),
                ],
            ),
            Dialog::Clear => (
                "Clear history?".into(),
                480.,
                vec![
                    muted(
                        "Finished and cancelled jobs are removed from the list. Jobs that are waiting or printing stay.",
                        p,
                    )
                    .into_any_element(),
                ],
                vec![
                    cancel(cx),
                    Button::new("confirm-clear")
                        .danger()
                        .label("Clear history")
                        .on_click(cx.listener(|this, _, window, cx| this.confirm_clear(window, cx)))
                        .into_any_element(),
                ],
            ),
            Dialog::Inspect { title, result } => {
                let mono = cx.theme().mono_font_family.clone();
                let mut buttons = vec![close(cx)];
                let content = match result {
                    None => muted("Connecting to read the device's services… This does not print anything.", p)
                        .into_any_element(),
                    Some(Ok(view)) => {
                        let text = crate::app::inspection_text(&view.inspection);
                        buttons.insert(
                            0,
                            Button::new("copy-inspection")
                                .label("Copy as text")
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(text.clone()))
                                })
                                .into_any_element(),
                        );
                        let inspection = &view.inspection;
                        let models = if inspection.compatible.is_empty() {
                            "None".to_owned()
                        } else {
                            inspection.compatible.iter().map(|m| m.display_name.clone()).collect::<Vec<_>>().join(", ")
                        };
                        v_flex()
                            .gap(dp(12.))
                            .child(muted("Hover over a service or characteristic to see what it is for.", p))
                            .child(
                                div()
                                    .h(dp(280.))
                                    .rounded(dp(4.))
                                    .border_1()
                                    .border_color(p.stroke)
                                    .bg(p.field)
                                    .p(dp(4.))
                                    .text_size(dp(13.))
                                    .child(super::gatt::gatt_tree(view, p)),
                            )
                            .child(fact_row("Write size", format!("{} bytes", inspection.max_write_len), None, p))
                            .child(fact_row("Matching models", models, None, p))
                            .children(
                                inspection.rejected.iter().map(|r| fact_row("Rejected", r.clone(), None, p)),
                            )
                            .into_any_element()
                    }
                    Some(Err(error)) => {
                        code_box("inspect", 260., p, mono).text_color(p.bad_ink).child(error.clone()).into_any_element()
                    }
                };
                (title.clone().into(), 680., vec![content], buttons)
            }
            Dialog::Advanced(adv) => self.advanced_dialog(adv, p, cx),
        };
        let card = v_flex()
            .id("dialog")
            .occlude()
            .w(dp(width))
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
            .aria_label(title.clone())
            .child(
                div()
                    .px(dp(24.))
                    .pt(dp(22.))
                    .pb(dp(10.))
                    .text_size(dp(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.ink)
                    .child(title),
            )
            .child(
                div().id("dialog-body").flex_1().min_h(px(0.)).overflow_y_scrollbar().child(
                    v_flex()
                        .px(dp(24.))
                        .pt(dp(4.))
                        .pb(dp(22.))
                        .gap(dp(14.))
                        .children(body)
                        .when(!self.dialog_error.is_empty(), |d| {
                            d.child(note("Error", self.dialog_error.clone(), Tone::Bad, p))
                        }),
                ),
            )
            .child(
                h_flex()
                    .px(dp(24.))
                    .py(dp(20.))
                    .gap(dp(8.))
                    .justify_end()
                    .bg(p.dialog_footer)
                    .border_t_1()
                    .border_color(p.stroke)
                    .children(footer),
            )
            .with_animation(
                "dialog-enter",
                crate::theme::animation(crate::theme::SLOW, crate::theme::ease_out, cx),
                |card, t| card.opacity(t).mt(dp(24. * (1. - t))),
            );
        div()
            .id("dialog-scrim")
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .p(dp(32.))
            .bg(p.scrim)
            .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)))
            .child(card)
            .with_animation(
                "scrim-enter",
                crate::theme::animation(crate::theme::NORMAL, crate::theme::ease_out, cx),
                |scrim, t| scrim.opacity(t),
            )
            .into_any_element()
    }

    fn save_dialog(
        &self,
        save: &SaveDialog,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> (SharedString, f32, Vec<AnyElement>, Vec<AnyElement>) {
        let level = save.level();
        let note_text = match level {
            Some(SupportLevel::Candidate) => "NuPrint does not support this model yet, so it cannot be saved.",
            Some(SupportLevel::Experimental) => {
                "Support for this model is experimental: it may print wrongly or waste paper."
            }
            _ => "",
        };
        let experimental = level == Some(SupportLevel::Experimental);
        let can_save = level.is_some_and(|l| l != SupportLevel::Candidate) && (!experimental || save.ack);
        let mut body = vec![
            muted("Choose what kind of printer this is. NuPrint uses it to pick the right settings.", p)
                .into_any_element(),
        ];
        body.extend(save.candidates.iter().enumerate().map(|(index, choice)| {
            Radio::new(("save-choice", index))
                .label(format!("{}  ·  {}", choice.display_name, support_label(choice.support)))
                .checked(save.choice == index)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if let Some(Dialog::Save(save)) = &mut this.dialog {
                        save.choice = index;
                        save.ack = false;
                    }
                    cx.notify();
                }))
                .into_any_element()
        }));
        if !note_text.is_empty() {
            body.push(note("Note", note_text, Tone::Warn, p).into_any_element());
        }
        if experimental {
            body.push(
                Checkbox::new("save-ack")
                    .label("I understand this printer has not been fully verified with NuPrint.")
                    .checked(save.ack)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        if let Some(Dialog::Save(save)) = &mut this.dialog {
                            save.ack = *on;
                        }
                        cx.notify();
                    }))
                    .into_any_element(),
            );
        }
        let footer = vec![
            cancel(cx),
            Button::new("confirm-save")
                .primary()
                .label("Save printer")
                .disabled(!can_save)
                .on_click(cx.listener(|this, _, window, cx| this.confirm_save(window, cx)))
                .into_any_element(),
        ];
        (save.title.clone().into(), 480., body, footer)
    }

    fn advanced_dialog(
        &self,
        adv: &AdvancedDialog,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> (SharedString, f32, Vec<AnyElement>, Vec<AnyElement>) {
        let json = adv.json.read(cx).value();
        let parsed_ok = serde_json::from_str::<Value>(&json).is_ok_and(|v| v.is_object());
        let mut any_invalid = !parsed_ok;
        let fields: Vec<Div> = adv
            .quick
            .iter()
            .map(|(index, field)| {
                let value = field.read(cx).value();
                let (lo, hi) = quick_range(*index, adv.base.as_ref());
                let invalid =
                    !value.is_empty() && value.trim().parse::<u64>().ok().is_none_or(|n| !(lo..=hi).contains(&n));
                any_invalid |= invalid;
                v_flex().gap(dp(4.)).child(field_label(QUICK_FIELDS[*index].0, p)).child(Input::new(field)).when(
                    invalid,
                    |d| {
                        d.child(
                            div()
                                .text_size(dp(crate::theme::SMALL))
                                .text_color(p.bad_ink)
                                .child(format!("Use {lo} to {hi}")),
                        )
                    },
                )
            })
            .collect();
        let changed = json != adv.doc.current_json.as_str();
        let mono = cx.theme().mono_font_family.clone();
        let row_count = fields.len().div_ceil(3);
        let mut rows = fields.into_iter();
        let grid = v_flex().gap(dp(12.)).children((0..row_count).map(|_| {
            h_flex()
                .gap(dp(16.))
                .items_start()
                .children(rows.by_ref().take(3).map(|field| field.flex_1().min_w(px(0.))))
        }));
        let body = vec![
            note(
                "Careful",
                "These settings control how NuPrint talks to this printer. Wrong values can waste paper or make \
                 printing fail. “Reset to defaults” always brings the built-in settings back.",
                Tone::Warn,
                p,
            )
            .into_any_element(),
            grid.into_any_element(),
            field_group(
                "All settings (JSON)",
                None,
                v_flex()
                    .gap(dp(4.))
                    .child(Textarea::new(&adv.json).h(dp(190.)).font_family(mono).text_size(dp(12.5)))
                    .when(!parsed_ok, |d| {
                        d.child(div().text_size(dp(crate::theme::SMALL)).text_color(p.bad_ink).child("Not valid JSON"))
                    }),
                p,
            )
            .into_any_element(),
        ];
        let footer = vec![
            Button::new("adv-export")
                .ghost()
                .label("Export profile…")
                .tooltip("Writes the saved settings as a complete profile file you can keep or share")
                .on_click(cx.listener(|this, _, window, cx| this.adv_export(window, cx)))
                .into_any_element(),
            Button::new("adv-reset")
                .label("Reset to defaults")
                .disabled(!adv.doc.customized)
                .on_click(cx.listener(|this, _, window, cx| this.adv_reset(window, cx)))
                .into_any_element(),
            div().flex_1().into_any_element(),
            cancel(cx),
            Button::new("adv-save")
                .primary()
                .label("Save settings")
                .disabled(!changed || any_invalid)
                .on_click(cx.listener(|this, _, window, cx| this.adv_save(window, cx)))
                .into_any_element(),
        ];
        (adv.title.clone().into(), 680., body, footer)
    }
}

fn cancel(cx: &mut Context<NuPrint>) -> AnyElement {
    Button::new("dialog-cancel")
        .label("Cancel")
        .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)))
        .into_any_element()
}

fn close(cx: &mut Context<NuPrint>) -> AnyElement {
    Button::new("dialog-done")
        .label("Close")
        .on_click(cx.listener(|this, _, _, cx| this.close_dialog(cx)))
        .into_any_element()
}
