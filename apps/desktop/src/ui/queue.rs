//! The Queue page: the jobs, newest first, on one card, with the queue's state above them and
//! Hold, Resume and Clear history beside the page title.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::component::{Disableable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, BoxShadow, Context, Div, ObjectFit, Window, div, hsla, img, px};
use nuprint_core::api::{JobState, JobSummary};

use super::widgets::*;
use super::{GAP, PAGE_INSET, PAGE_WIDTH};
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::Dialog;
use crate::theme::{Palette, Tone, dp};

impl NuPrint {
    pub(super) fn render_queue(&self, p: &Palette, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let waiting = self.jobs.iter().filter(|j| matches!(j.state, JobState::Queued | JobState::Held)).count();
        let has_held = self.jobs.iter().any(|j| j.state == JobState::Held);
        // Newest first.
        let mut jobs: Vec<&JobSummary> = self.jobs.iter().collect();
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_ms));
        let rows: Vec<AnyElement> = jobs
            .into_iter()
            .enumerate()
            .flat_map(|(index, job)| {
                let row = self.job_row(job, p, cx).into_any_element();
                if index == 0 { vec![row] } else { vec![separator(p).into_any_element(), row] }
            })
            .collect();
        let summary = match (waiting, self.jobs.len()) {
            (_, 0) => "No jobs yet".to_owned(),
            (0, n) => format!("Nothing waiting · {} in history", n),
            (w, n) => format!("{w} waiting · {n} in all"),
        };
        let can_clear = self.jobs.iter().any(|j| j.state.is_terminal());
        div().id("queue-page").size_full().overflow_y_scrollbar().child(
            v_flex().w_full().items_center().px(dp(PAGE_INSET)).pb(dp(24.)).child(
                v_flex()
                    .w_full()
                    .max_w(dp(PAGE_WIDTH))
                    .gap(dp(GAP))
                    .child(
                        h_flex()
                            .gap(dp(12.))
                            .pt(dp(4.))
                            .child(page_title("Queue", p))
                            .child(small(summary, p).pt(dp(6.)))
                            .child(div().flex_1())
                            .child(
                                Button::new("hold")
                                    .icon(app_icon(if self.held { AppIcon::Play } else { AppIcon::Pause }))
                                    .label(if self.held { "Resume queue" } else { "Hold queue" })
                                    .on_click(cx.listener(|this, _, window, cx| this.toggle_hold(window, cx))),
                            )
                            .child(
                                Button::new("clear")
                                    .icon(app_icon(AppIcon::Trash))
                                    .label("Clear history")
                                    .disabled(!can_clear)
                                    .on_click(cx.listener(|this, _, _, cx| this.open_dialog(Dialog::Clear, cx))),
                            ),
                    )
                    .when(!self.fault.is_empty(), |d| d.child(note("Queue stopped", self.fault.clone(), Tone::Bad, p)))
                    .when(self.held && self.fault.is_empty(), |d| {
                        d.child(note(
                            "Queue held",
                            "A job that is already printing will finish or can be cancelled, but waiting jobs \
                                 will not start until you resume.",
                            Tone::Warn,
                            p,
                        ))
                    })
                    .when(has_held && !self.held && self.fault.is_empty(), |d| {
                        d.child(note(
                            "Jobs were held after restart",
                            "Resume when ready. NuPrint never replays a half-sent job on its own, so check each \
                                 job first.",
                            Tone::Warn,
                            p,
                        ))
                    })
                    .map(|d| {
                        if rows.is_empty() {
                            d.child(
                                card(p)
                                    .items_center()
                                    .gap(dp(8.))
                                    .py(dp(48.))
                                    .px(dp(24.))
                                    .child(icon(AppIcon::Receipt, 32., p.ink_faint))
                                    .child(strong("No jobs yet", p))
                                    .child(muted("Press Print and the job appears here while it prints.", p)),
                            )
                        } else {
                            d.child(card(p).children(rows))
                        }
                    })
                    .child(hint("Printed jobs keep their details and a small preview, not their print data.", p)),
            ),
        )
    }

    fn job_row(&self, job: &JobSummary, p: &Palette, cx: &mut Context<Self>) -> Div {
        let progress = sent_fraction(job.bytes_sent, job.bytes_total);
        let terminal = job.state.is_terminal();
        let can_retry = terminal && job.content_retained && job.state != JobState::Completed;
        // The job drawn as the receipt it makes.
        let receipt = match self.thumbs.get(&job.id) {
            Some(thumb) => {
                let size = thumb.size(0);
                let ratio = size.height.0 as f32 / size.width.0.max(1) as f32;
                let height = (50. * ratio).min(84.);
                div().p(dp(3.)).child(img(thumb.clone()).w(dp(50.)).h(dp(height)).object_fit(ObjectFit::Contain))
            }
            // While the thumbnails load, a pulsing block the size the receipt will be.
            None if self.jobs_loading => div()
                .p(dp(3.))
                .child(Skeleton::new().w(dp(50.)).h(dp((job.height as f32 / 8.).clamp(20., 80.))).rounded(dp(2.))),
            None => div().h(dp((job.height as f32 / 8.).clamp(20., 80.) + 6.)),
        };
        let id = job.id.clone();
        v_flex().w_full().child(
            h_flex()
                .items_start()
                .px(dp(16.))
                .py(dp(12.))
                .gap(dp(14.))
                .child(
                    div().w(dp(56.)).flex_none().child(
                        receipt
                            .w(dp(56.))
                            .rounded(dp(2.))
                            .bg(p.paper)
                            .overflow_hidden()
                            .shadow(vec![BoxShadow::new(px(0.), dp(2.), hsla(0., 0., 0., 0.1)).blur_radius(dp(3.))]),
                    ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(dp(4.))
                        .child(
                            h_flex()
                                .gap(dp(8.))
                                .child(strong(job.title.clone(), p).flex_1().min_w(px(0.)).truncate())
                                .child(badge(job_label(job.state), job_tone(job.state), p)),
                        )
                        .child(small(
                            format!(
                                "{} · {} · {} · {}",
                                job.printer_name,
                                plural(job.copies as usize, "copy", "copies"),
                                capitalize(job.density.as_str()),
                                format_mm(job.paper_mm)
                            ),
                            p,
                        ))
                        .when(!job.state_text.is_empty(), |d| d.child(small(job.state_text.clone(), p)))
                        .when(job.state == JobState::Sending, |d| {
                            d.child(
                                v_flex()
                                    .gap(dp(4.))
                                    .child(progress_bar(progress, p))
                                    .child(hint(format!("{:.0}% sent", progress * 100.0), p)),
                            )
                        })
                        .when_some(job.error.as_ref(), |d, error| {
                            d.child(note("Error", error.message.clone(), Tone::Bad, p))
                        })
                        .when(job.partial_output_possible, |d| {
                            d.child(note(
                                "Some paper may have printed",
                                "Check the paper before printing again.",
                                Tone::Warn,
                                p,
                            ))
                        })
                        .child(
                            h_flex()
                                .gap(dp(6.))
                                .pt(dp(2.))
                                .when(!terminal, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("cancel-job", job_key(&id)))
                                            .label("Cancel")
                                            .on_click(cx.listener(move |this, _, _, cx| this.cancel_job(&id, cx))),
                                    )
                                })
                                .when(can_retry, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("retry-job", job_key(&id)))
                                            .label("Print again")
                                            .on_click(cx.listener(move |this, _, _, cx| this.retry_job(&id, cx))),
                                    )
                                })
                                .when(terminal, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("remove-job", job_key(&id)))
                                            .ghost()
                                            .label("Remove")
                                            .on_click(cx.listener(move |this, _, _, cx| this.remove_job(&id, cx))),
                                    )
                                }),
                        ),
                ),
        )
    }
}

/// A stable number for a job's element ids.
fn job_key(id: &str) -> usize {
    id.bytes().fold(5381usize, |h, b| h.wrapping_mul(33) ^ usize::from(b))
}
