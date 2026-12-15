//! The queue: reloading jobs with their small previews, hold, cancel, retry, remove and clear.

use std::collections::HashSet;

use gpui_kit::{Context, Window};
use nuprint_core::api::*;

use super::{NuPrint, decode_png};
use crate::state::*;
use crate::theme::Tone;

impl NuPrint {
    /// Reload the jobs on a blocking thread: it reads the store and decodes new job previews.
    pub(crate) fn refresh_jobs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.jobs_seq += 1;
        self.jobs_loading = true;
        let seq = self.jobs_seq;
        let service = self.service.clone();
        let cached: HashSet<String> = self.thumbs.keys().cloned().collect();
        self.run_blocking(
            window,
            cx,
            move || {
                let queue = service.list_jobs()?;
                let thumbs: Vec<_> = queue
                    .jobs
                    .iter()
                    .filter(|job| !cached.contains(&job.id))
                    .filter_map(|job| Some((job.id.clone(), decode_png(&service.job_page_png(&job.id)?)?)))
                    .collect();
                Ok::<_, nuprint_core::AppError>((queue, thumbs))
            },
            move |this, loaded, _, cx| {
                if this.jobs_seq != seq {
                    return;
                }
                this.jobs_loading = false;
                match loaded {
                    Ok((queue, thumbs)) => {
                        this.thumbs.extend(thumbs);
                        this.thumbs.retain(|id, _| queue.jobs.iter().any(|j| &j.id == id));
                        this.held = queue.held;
                        this.fault = queue.fault.map(|f| f.message).unwrap_or_default();
                        this.jobs = queue.jobs;
                    }
                    Err(e) => this.fail(&e, cx),
                }
            },
        );
    }

    /// The job the status bar shows: the one you last sent, or the newest one still going.
    pub(crate) fn status_job(&self) -> Option<&JobSummary> {
        self.tracked
            .as_ref()
            .and_then(|id| self.jobs.iter().find(|j| &j.id == id))
            .or_else(|| self.jobs.iter().filter(|j| !j.state.is_terminal()).max_by_key(|j| j.created_ms))
    }

    pub(crate) fn toggle_hold(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let result = if self.held { self.service.resume_queue() } else { self.service.hold_queue() };
        match result {
            Ok(_) => self.refresh_jobs(window, cx),
            Err(e) => self.fail(&e, cx),
        }
    }

    pub(crate) fn cancel_job(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Err(e) = self.service.cancel_job(id) {
            self.fail(&e, cx);
        }
    }

    /// The status bar's Cancel: the job it shows.
    pub(crate) fn cancel_status_job(&mut self, cx: &mut Context<Self>) {
        if let Some(id) = self.status_job().filter(|j| !j.state.is_terminal()).map(|j| j.id.clone()) {
            self.cancel_job(&id, cx);
        }
    }

    pub(crate) fn retry_job(&mut self, id: &str, cx: &mut Context<Self>) {
        match self.service.retry_job(id, uuid::Uuid::new_v4().to_string()) {
            Ok(job) => {
                self.tracked = Some(job.id.clone());
                self.notify_status(
                    format!("Added “{}” to the queue again.", job.title),
                    Tone::Good,
                    Some(("View queue", View::Queue)),
                    cx,
                );
            }
            Err(e) => self.fail(&e, cx),
        }
    }

    pub(crate) fn remove_job(&mut self, id: &str, cx: &mut Context<Self>) {
        self.thumbs.remove(id);
        if let Err(e) = self.service.remove_job(id) {
            self.fail(&e, cx);
        }
    }

    pub(crate) fn confirm_clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_dialog(cx);
        match self.service.clear_history() {
            Ok(()) => self.refresh_jobs(window, cx),
            Err(e) => self.fail(&e, cx),
        }
    }
}
