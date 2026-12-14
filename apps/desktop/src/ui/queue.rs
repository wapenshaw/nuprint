//! The queue, slid in from the right over the workspace. Not modal: the toolbar and status bar
//! stay usable. Escape, the close button or a click on the dimmed workspace closes it.

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::{Disableable as _, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationExt as _, BoxShadow, Context, Div, ObjectFit, div, hsla, img, px};
use nuprint_core::api::{JobState, JobSummary};

use super::widgets::*;
use crate::app::NuPrint;
use crate::assets::AppIcon;
use crate::labels::*;
use crate::state::*;
use crate::theme::{Palette, Tone};

const DRAWER_WIDTH: f32 = 460.;

impl NuPrint {
    pub(super) fn render_queue(&self, p: &Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        if self.view != View::Queue {
            return div().into_any_element();
        }
        let waiting = self.jobs.iter().filter(|j| matches!(j.state, JobState::Queued | JobState::Held)).count();
        let has_held = self.jobs.iter().any(|j| j.state == JobState::Held);
        let can_clear = self.jobs.iter().any(|j| j.state.is_terminal());
        // Newest first.
        let mut jobs: Vec<&JobSummary> = self.jobs.iter().collect();
        jobs.sort_by_key(|job| std::cmp::Reverse(job.created_ms));
        let cards: Vec<Div> = jobs.into_iter().map(|job| self.job_card(job, p, cx)).collect();
        let drawer = v_flex()
            .absolute()
            .top_0()
            .bottom_0()
            .right_0()
            .w(px(DRAWER_WIDTH))
            .occlude()
            .bg(p.surface)
            .border_l_1()
            .border_color(p.line)
            .shadow(vec![BoxShadow::new(px(-12.), px(0.), hsla(0., 0., 0., 0.16)).blur_radius(px(16.))])
            .child(
                h_flex()
                    .pl(px(18.))
                    .pr(px(12.))
                    .py(px(12.))
                    .gap(px(8.))
                    .child(heading("Queue", p))
                    .child(
                        small(if waiting == 0 { "Nothing waiting".into() } else { format!("{waiting} waiting") }, p)
                            .flex_1(),
                    )
                    .child(
                        Button::new("hold")
                            .small()
                            .label(if self.held { "Resume queue" } else { "Hold queue" })
                            .on_click(cx.listener(|this, _, window, cx| this.toggle_hold(window, cx))),
                    )
                    .child(
                        Button::new("close-queue")
                            .small()
                            .ghost()
                            .icon(app_icon(AppIcon::Close))
                            .on_click(cx.listener(|this, _, window, cx| this.show_view(View::Workspace, window, cx))),
                    ),
            )
            .child(separator(p))
            .child(
                div().id("queue-list").flex_1().min_h(px(0.)).overflow_y_scrollbar().child(
                    v_flex()
                        .p(px(12.))
                        .gap(px(10.))
                        .when(!self.fault.is_empty(), |d| {
                            d.child(note("Queue stopped", self.fault.clone(), Tone::Bad, p))
                        })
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
                        .when(cards.is_empty(), |d| {
                            d.child(
                                muted("No jobs yet. Press Print and the job appears here while it prints.", p)
                                    .py(px(28.))
                                    .px(px(12.))
                                    .text_center(),
                            )
                        })
                        .children(cards),
                ),
            )
            .child(separator(p))
            .child(
                h_flex()
                    .pl(px(18.))
                    .pr(px(12.))
                    .py(px(10.))
                    .gap(px(8.))
                    .child(
                        hint("Printed jobs keep their details and a small preview, not their print data.", p)
                            .flex_1()
                            .min_w(px(0.)),
                    )
                    .child(
                        Button::new("clear")
                            .small()
                            .label("Clear history")
                            .disabled(!can_clear)
                            .on_click(cx.listener(|this, _, _, cx| this.open_dialog(Dialog::Clear, cx))),
                    ),
            )
            .with_animation(
                "drawer",
                Animation::new(std::time::Duration::from_millis(200)).with_easing(gpui_kit::ease_out_quint()),
                |drawer, t| drawer.right(px(-DRAWER_WIDTH * (1. - t))),
            );
        div()
            .absolute()
            .top(px(52.))
            .bottom(px(40.))
            .left_0()
            .right_0()
            .child(
                div()
                    .id("queue-scrim")
                    .absolute()
                    .inset_0()
                    .bg(p.scrim.opacity(0.22))
                    .occlude()
                    .on_click(cx.listener(|this, _, window, cx| this.show_view(View::Workspace, window, cx))),
            )
            .child(drawer)
            .into_any_element()
    }

    fn job_card(&self, job: &JobSummary, p: &Palette, cx: &mut Context<Self>) -> Div {
        let progress = sent_fraction(job.bytes_sent, job.bytes_total);
        let terminal = job.state.is_terminal();
        let can_retry = terminal && job.content_retained && job.state != JobState::Completed;
        // The job drawn as the receipt it makes.
        let receipt = match self.thumbs.get(&job.id) {
            Some(thumb) => {
                let size = thumb.size(0);
                let ratio = size.height.0 as f32 / size.width.0.max(1) as f32;
                let height = (50. * ratio).min(84.);
                div().p(px(3.)).child(img(thumb.clone()).w(px(50.)).h(px(height)).object_fit(ObjectFit::Contain))
            }
            None => div().h(px((job.height as f32 / 8.).clamp(20., 80.) + 6.)),
        };
        let id = job.id.clone();
        v_flex().w_full().child(
            h_flex()
                .items_start()
                .p(px(10.))
                .gap(px(12.))
                .rounded(px(12.))
                .border_1()
                .border_color(p.line)
                .bg(p.surface)
                .child(
                    div().w(px(56.)).flex_none().child(
                        receipt
                            .w(px(56.))
                            .rounded(px(2.))
                            .bg(p.paper)
                            .overflow_hidden()
                            .shadow(vec![BoxShadow::new(px(0.), px(2.), hsla(0., 0., 0., 0.1)).blur_radius(px(3.))]),
                    ),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(4.))
                        .child(
                            h_flex()
                                .gap(px(8.))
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
                                    .gap(px(4.))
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
                                .gap(px(6.))
                                .pt(px(2.))
                                .when(!terminal, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("cancel-job", job_key(&id)))
                                            .small()
                                            .label("Cancel")
                                            .on_click(cx.listener(move |this, _, _, cx| this.cancel_job(&id, cx))),
                                    )
                                })
                                .when(can_retry, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("retry-job", job_key(&id)))
                                            .small()
                                            .label("Print again")
                                            .on_click(cx.listener(move |this, _, _, cx| this.retry_job(&id, cx))),
                                    )
                                })
                                .when(terminal, |d| {
                                    let id = id.clone();
                                    d.child(
                                        Button::new(("remove-job", job_key(&id)))
                                            .small()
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
