//! Settings pages with work of their own: updates and the diagnostics report.

use gpui_kit::{Context, Window};
use nuprint_core::AppError;
use nuprint_core::api::UpdateInfo;

use super::{FoundUpdate, NuPrint};
use crate::state::*;
use crate::theme::Tone;
use crate::update;

impl NuPrint {
    /// Ask for the newest release and show it on the Updates page. The check at start shows only a
    /// found update, as a status line; a failure there stays quiet.
    pub(crate) fn check_for_update(&mut self, at_start: bool, window: &mut Window, cx: &mut Context<Self>) {
        if !at_start {
            self.update_checking = true;
            self.update_newest = false;
            self.update_error.clear();
        }
        let check =
            async { tokio::task::spawn_blocking(update::check).await.unwrap_or_else(|e| Err(AppError::internal(e))) };
        self.run(window, cx, check, move |this, result, _, cx| {
            this.update_checking = false;
            match result {
                Ok(found) => {
                    this.update = found.map(|(info, update)| FoundUpdate { info, update });
                    if !at_start {
                        this.update_newest = this.update.is_none();
                    } else if let Some(found) = &this.update {
                        let text = format!("NuPrint {} is available.", found.info.version);
                        let action = Some(("See what’s new", View::Settings(Section::Updates)));
                        this.notify_status(text, Tone::Neutral, action, cx);
                    }
                }
                Err(e) if !at_start => this.update_error = e.message,
                Err(_) => {}
            }
        });
    }

    pub(crate) fn set_check_updates(&mut self, on: bool, cx: &mut Context<Self>) {
        self.prefs.check_updates = on;
        self.save_prefs();
        cx.notify();
    }

    pub(crate) fn update_info(&self) -> Option<&UpdateInfo> {
        self.update.as_ref().map(|u| &u.info)
    }

    pub(crate) fn install_update(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // One install at a time.
        if self.update_installing {
            return;
        }
        let Some(found) = self.update.as_ref().map(|u| u.update.clone()) else { return };
        self.update_installing = true;
        self.update_error.clear();
        let service = self.service.clone();
        self.run(window, cx, async move { update::install(&service, found).await }, |this, result, _, cx| {
            match result {
                // Restarting closes this process, and its data folder, before the new version starts.
                Ok(()) => cx.restart(),
                Err(e) => {
                    this.update_installing = false;
                    this.update_error = e.message;
                }
            }
        });
        cx.notify();
    }

    pub(crate) fn open_release_page(&mut self, cx: &mut Context<Self>) {
        let Some(version) = self.update_info().map(|i| i.version.clone()) else { return };
        if let Err(e) = webbrowser::open(&nuprint_core::update::release_url(&version)) {
            self.update_error = format!("NuPrint could not open the browser: {e}");
            cx.notify();
        }
    }

    pub(crate) fn preview_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let service = self.service.clone();
        let include = self.include_ids;
        self.run(window, cx, async move { service.diagnostics_report(include).await }, |this, result, _, _| {
            this.report = Some(
                result.map(|report| serde_json::to_string_pretty(&report).unwrap_or_default()).map_err(|e| e.message),
            );
        });
    }

    pub(crate) fn export_report(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.exporting {
            return;
        }
        self.exporting = true;
        let service = self.service.clone();
        let include = self.include_ids;
        let export = async move {
            let picked = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new().set_file_name("nuprint-diagnostics.json").save_file()
            })
            .await
            .ok()
            .flatten()?;
            Some(service.export_diagnostics(&picked, include).await)
        };
        self.run(window, cx, export, |this, outcome, _, cx| {
            this.exporting = false;
            match outcome {
                Some(Ok(())) => this.notify_status("Saved the diagnostics report.", Tone::Good, None, cx),
                Some(Err(e)) => this.fail(&e, cx),
                None => {}
            }
        });
        cx.notify();
    }
}
