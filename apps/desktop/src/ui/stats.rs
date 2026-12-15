//! Charts: each printer's signal while finding printers, and the Statistics section's paper used
//! per day and jobs by outcome. They are drawn from the jobs NuPrint already keeps; nothing is
//! recorded for them.

use gpui_kit::component::chart::{BarChart, LineChart, PieChart};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Div, Hsla, SharedString, div};
use nuprint_core::api::JobState;

use super::widgets::*;
use crate::app::NuPrint;
use crate::labels::*;
use crate::theme::{Palette, Tone, dp};

/// How many signal samples a device keeps: about 16 seconds at one sample every 400 ms.
pub(crate) const SIGNAL_SAMPLES: usize = 40;
/// The weakest and strongest signal a sparkline shows, in dBm.
const SIGNAL_RANGE: (f64, f64) = (-100., -30.);
/// How many days the paper chart covers, ending today.
const DAYS: i64 = 14;
const DAY_MS: i64 = 86_400_000;

/// What became of a job, for the outcome chart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Printed,
    Waiting,
    Uncertain,
    Failed,
    Cancelled,
}

impl Outcome {
    const ALL: [Outcome; 5] =
        [Outcome::Printed, Outcome::Waiting, Outcome::Uncertain, Outcome::Failed, Outcome::Cancelled];

    fn of(state: JobState) -> Self {
        match state {
            JobState::Completed | JobState::TransferUnconfirmed | JobState::Accepted => Outcome::Printed,
            JobState::Uncertain => Outcome::Uncertain,
            JobState::Failed => Outcome::Failed,
            JobState::Cancelled => Outcome::Cancelled,
            _ => Outcome::Waiting,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Outcome::Printed => "Sent",
            Outcome::Waiting => "Waiting",
            Outcome::Uncertain => "Uncertain",
            Outcome::Failed => "Failed",
            Outcome::Cancelled => "Cancelled",
        }
    }

    fn color(self, p: &Palette) -> Hsla {
        match self {
            Outcome::Printed => p.tone_ink(Tone::Good),
            Outcome::Waiting => p.accent,
            Outcome::Uncertain => p.tone_ink(Tone::Warn),
            Outcome::Failed => p.tone_ink(Tone::Bad),
            Outcome::Cancelled => p.ink_faint,
        }
    }
}

impl NuPrint {
    /// Record each found printer's latest signal, so its sparkline moves even between the
    /// scanner's reports, which come only when the signal changes noticeably.
    pub(crate) fn sample_signal(&mut self) {
        for device in &self.found {
            let Some(rssi) = device.rssi else { continue };
            let samples = self.signal.entry(device.discovery_id.clone()).or_default();
            if samples.len() == SIGNAL_SAMPLES {
                samples.pop_front();
            }
            samples.push_back(f64::from(rssi));
        }
    }

    /// A found printer's signal over the scan so far, once there are two samples to join.
    pub(super) fn signal_sparkline(&self, discovery_id: &str, p: &Palette) -> Option<Div> {
        let samples = self.signal.get(discovery_id).filter(|s| s.len() >= 2)?;
        let data: Vec<(usize, f64)> = samples.iter().copied().enumerate().collect();
        let id = SharedString::from(format!("signal-{discovery_id}"));
        Some(
            div().w(dp(112.)).h(dp(32.)).flex_none().px(dp(6.)).py(dp(4.)).rounded(dp(4.)).bg(p.hover).child(
                LineChart::new(data)
                    .id(id)
                    .accessibility_label(SharedString::from("Signal strength during this scan"))
                    .x(|(i, _)| i.to_string())
                    .y(|(_, rssi)| *rssi)
                    .y_domain(SIGNAL_RANGE.0, SIGNAL_RANGE.1)
                    .point_count(SIGNAL_SAMPLES)
                    .stroke(p.accent)
                    .x_axis(false)
                    .y_axis(false)
                    .grid(false)
                    .interactive(false)
                    .appear(false),
            ),
        )
    }

    pub(super) fn stats_section(&self, p: &Palette) -> Div {
        let jobs = &self.jobs;
        let printed: Vec<_> = jobs.iter().filter(|j| Outcome::of(j.state) == Outcome::Printed).collect();
        let paper: f32 = printed.iter().map(|j| j.paper_mm).sum();
        let today = now_ms().div_euclid(DAY_MS);
        let days: Vec<(String, f64)> = (today - DAYS + 1..=today)
            .map(|day| {
                let mm: f32 =
                    printed.iter().filter(|j| j.created_ms.div_euclid(DAY_MS) == day).map(|j| j.paper_mm).sum();
                (day_label(day), f64::from(mm))
            })
            .collect();
        let outcomes: Vec<(Outcome, usize)> = Outcome::ALL
            .iter()
            .map(|o| (*o, jobs.iter().filter(|j| Outcome::of(j.state) == *o).count()))
            .filter(|(_, n)| *n > 0)
            .collect();
        let p2 = *p;

        let summary = h_flex()
            .gap(dp(GAP_STAT))
            .child(stat("Jobs", jobs.len().to_string(), p))
            .child(stat("Sent to a printer", printed.len().to_string(), p))
            .child(stat("Paper used", format_length(paper), p));
        let bars = BarChart::new(days)
            .id("paper-per-day")
            .accessibility_label(SharedString::from("Paper used per day, last 14 days"))
            .band(|(label, _)| SharedString::from(label.clone()))
            .value(|(_, mm)| *mm)
            .fill(move |_, _, _, _| p2.accent)
            .corner_radii(gpui_kit::Corners { top_left: dp(3.), top_right: dp(3.), ..Default::default() })
            .value_axis(true)
            .value_tick_format(|mm| format!("{mm:.0}"))
            .tooltip_value(|_, mm| SharedString::from(format_mm(mm as f32)))
            .band_tick_count(7);
        let legend = v_flex().gap(dp(8.)).children(outcomes.iter().map(|(o, n)| {
            h_flex()
                .gap(dp(8.))
                .child(div().size(dp(10.)).rounded(dp(2.)).bg(o.color(p)))
                .child(div().text_color(p.ink).child(o.label()))
                .child(div().text_color(p.ink_muted).child(n.to_string()))
        }));
        let pie = PieChart::new(outcomes.clone())
            .id("jobs-by-outcome")
            .accessibility_label(SharedString::from("Jobs by outcome"))
            .value(|(_, n)| *n as f32)
            .color(move |(o, _)| o.color(&p2))
            .inner_radius_ratio(0.6)
            .pad_angle(0.03)
            .tooltip_name(|(o, _)| SharedString::from(o.label()))
            .tooltip_value(|(_, n), _, share| SharedString::from(format!("{n} · {:.0}%", share * 100.)));

        v_flex()
            .gap(dp(16.))
            .child(muted(
                "Drawn from the jobs in your queue. Removing jobs or clearing finished ones removes them from these \
                 charts too. Paper is NuPrint's estimate for jobs sent to a printer, not a measurement.",
                p,
            ))
            .child(panel(None, p).child(summary))
            .child(panel(Some("Paper used per day, in mm".into()), p).child(if printed.is_empty() {
                muted("Nothing sent to a printer yet.", p)
            } else {
                div().h(dp(200.)).w_full().child(bars)
            }))
            .child(panel(Some("Jobs by outcome".into()), p).child(if outcomes.is_empty() {
                muted("No jobs yet.", p)
            } else {
                h_flex().gap(dp(24.)).child(div().size(dp(180.)).flex_none().child(pie)).child(legend)
            }))
    }
}

const GAP_STAT: f32 = 40.;

/// A large number with its name under it.
fn stat(label: &str, value: String, p: &Palette) -> Div {
    v_flex()
        .gap(dp(2.))
        .child(div().text_size(dp(28.)).font_weight(gpui_kit::FontWeight::SEMIBOLD).text_color(p.ink).child(value))
        .child(small(label.to_string(), p))
}

/// Millimetres up to a metre, then metres.
fn format_length(mm: f32) -> String {
    if mm >= 1000. { format!("{:.2} m", mm / 1000.) } else { format_mm(mm) }
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}
