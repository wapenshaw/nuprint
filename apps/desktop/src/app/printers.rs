//! Printers: the saved list, choosing and checking one, finding new ones, and the dialogs that
//! save, remove, inspect and tune them.

use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::tree::TreeState;
use gpui_kit::{AppContext as _, Context, Window};
use nuprint_core::AppError;
use nuprint_core::api::*;
use serde_json::Value;

use super::NuPrint;
use crate::labels::{QUICK_FIELDS, get_path, quick_fields_of, set_path};
use crate::state::*;
use crate::theme::Tone;
use crate::ui::gatt_items;

/// How often a found printer's signal is sampled for its sparkline.
const SIGNAL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(400);

impl NuPrint {
    pub(crate) fn selected_printer(&self) -> Option<&SavedPrinter> {
        self.printers.iter().find(|p| Some(&p.id) == self.selected.as_ref())
    }

    /// The selected printer's profile at exactly its revision, if this version has it.
    pub(crate) fn selected_profile(&self) -> Option<&ProfileSummary> {
        selected_profile(&self.printers, &self.profiles, self.selected.as_deref())
    }

    /// Read the printers on the UI thread; used once at start, before the first preview.
    pub(super) fn load_printers_now(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let loaded = self.service.list_printers().map(|printers| (printers, self.service.profiles()));
        self.apply_printers(loaded, window, cx);
    }

    /// Reload printers together with the profile list: saving or resetting edited settings
    /// changes which profile, and which revision, a printer uses.
    pub(crate) fn refresh_printers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.printers_seq += 1;
        let seq = self.printers_seq;
        let service = self.service.clone();
        self.run_blocking(
            window,
            cx,
            move || service.list_printers().map(|printers| (printers, service.profiles())),
            move |this, loaded, window, cx| {
                // A newer reload is under way; its result is the one to show.
                if this.printers_seq == seq {
                    this.apply_printers(loaded, window, cx);
                }
            },
        );
    }

    fn apply_printers(
        &mut self,
        loaded: nuprint_core::AppResult<(Vec<SavedPrinter>, Vec<ProfileSummary>)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (printers, profiles) = match loaded {
            Ok(loaded) => loaded,
            Err(e) => return self.fail(&e, cx),
        };
        let mut selected =
            self.service.selected_printer().ok().flatten().filter(|id| printers.iter().any(|p| &p.id == id));
        if selected.is_none() {
            // The first saved printer is picked for you. Selecting reports a change, so only do it
            // when there is something to select.
            selected = printers.first().map(|p| p.id.clone());
            if selected.is_some() {
                let _ = self.service.select_printer(selected.clone());
            }
        }
        self.printers = printers;
        self.profiles = profiles;
        self.selected = selected;
        self.mark_saved_devices();
        // With no printer saved yet, the first-run guide opens once.
        if self.printers.is_empty() && !self.prefs.onboarded && !self.onboarding_offered {
            self.onboarding_offered = true;
            self.onboarding = Some(0);
        }

        if let Some(profile) = self.selected_profile().cloned() {
            let max_copies = f64::from(profile.max_copies);
            let (feed_min, feed_max) = (f64::from(profile.feed.min_mm), f64::from(profile.feed.max_mm));
            self.copies.update(cx, |s, cx| s.set_max(Some(max_copies), window, cx));
            self.feed.update(cx, |s, cx| {
                s.set_min(Some(feed_min), window, cx);
                s.set_max(Some(feed_max), window, cx);
            });
            // A newly chosen printer brings its own darkness and feed.
            if self.applied_printer != self.selected
                && let Some(printer) = self.selected_printer().cloned()
            {
                self.density = if profile.densities.contains(&printer.settings.density) {
                    printer.settings.density
                } else {
                    profile.default_density
                };
                let feed = printer.settings.feed_mm.to_string();
                self.feed.update(cx, |s, cx| s.set_value(feed, window, cx));
            }
        }
        self.applied_printer = self.selected.clone();
        self.schedule_preview(true, window, cx);
        cx.notify();
    }

    /// Found devices that match a saved printer show as saved.
    pub(super) fn mark_saved_devices(&mut self) {
        let saved: Vec<&String> = self.printers.iter().filter_map(|p| p.address.as_ref()).collect();
        for device in &mut self.found {
            if device.saved_printer_id.is_none() && device.address.as_ref().is_some_and(|a| saved.contains(&a)) {
                device.saved_printer_id = Some(String::new());
            }
        }
    }

    pub(crate) fn select_printer(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.menu_open = false;
        match self.service.select_printer(Some(id)) {
            Ok(()) => self.refresh_printers(window, cx),
            Err(e) => self.fail(&e, cx),
        }
        cx.notify();
    }

    pub(crate) fn refresh_adapter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let service = self.service.clone();
        self.run(window, cx, async move { service.adapter_status().await }, |this, status, _, _| {
            this.adapter = status;
        });
    }

    pub(crate) fn check_printer(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.checking.is_some() {
            return;
        }
        self.menu_open = false;
        self.checking = Some(id.clone());
        let service = self.service.clone();
        let printer = id.clone();
        self.run(window, cx, async move { service.check_printer(&printer).await }, move |this, result, _, cx| {
            this.checking = None;
            match result {
                Ok(check) => {
                    this.checks.insert(id.clone(), CheckView::of(&check));
                    this.last_check = Some((id, check));
                }
                Err(e) => {
                    this.checks.insert(id, CheckView::failed(e.message.clone()));
                    this.fail(&e, cx);
                }
            }
        });
        cx.notify();
    }

    pub(crate) fn find_printers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.scan.is_some() {
            return;
        }
        self.found.clear();
        self.signal.clear();
        self.scan_error.clear();
        self.scan = Some(String::new());
        // Sample each printer's signal while the scan runs, for its sparkline.
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(SIGNAL_INTERVAL).await;
                let scanning = this.update(cx, |this, cx| {
                    this.sample_signal();
                    cx.notify();
                    this.scan.is_some()
                });
                if !matches!(scanning, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        let service = self.service.clone();
        let request = StartScanRequest { duration_s: Some(8), include_unknown: Some(self.include_unknown) };
        self.run(window, cx, async move { service.start_scan(request).await }, |this, result, _, _| match result {
            Ok(started) => {
                this.adapter = started.adapter;
                // The scan may already have finished and reported it.
                if this.scan.as_deref() == Some("") {
                    this.scan = Some(started.scan_id);
                }
            }
            Err(e) => {
                this.scan = None;
                this.scan_error = e.message;
            }
        });
        cx.notify();
    }

    pub(crate) fn stop_scan(&mut self) {
        if let Some(id) = self.scan.as_deref().filter(|s| !s.is_empty()) {
            self.service.stop_scan(id);
        }
    }

    // ---------------------------------------------------------------- save

    pub(crate) fn ask_save(&mut self, discovery_id: &str, cx: &mut Context<Self>) {
        let Some(device) = self.found.iter().find(|d| d.discovery_id == discovery_id) else { return };
        let dialog = SaveDialog {
            device: device.discovery_id.clone(),
            title: format!("Add {}", device.name.clone().unwrap_or_else(|| "this printer".into())),
            candidates: device.candidates.clone(),
            choice: 0,
            ack: false,
        };
        self.open_dialog(Dialog::Save(dialog), cx);
    }

    pub(crate) fn confirm_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Save(dialog)) = &self.dialog else { return };
        let Some(candidate) = dialog.candidates.get(dialog.choice) else { return };
        let request = SavePrinterRequest {
            discovery_id: dialog.device.clone(),
            profile_id: candidate.profile_id.clone(),
            acknowledge_experimental: dialog.ack,
        };
        match self.service.save_printer(request) {
            Ok(printer) => {
                self.close_dialog(cx);
                self.notify_status(
                    format!("Saved {}. Check the connection before the first print.", printer.name),
                    Tone::Good,
                    None,
                    cx,
                );
                self.refresh_printers(window, cx);
            }
            Err(e) => self.dialog_error = e.message,
        }
        cx.notify();
    }

    // ---------------------------------------------------------------- remove

    pub(crate) fn ask_remove(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(printer) = self.printers.iter().find(|p| p.id == id) else { return };
        let dialog = Dialog::Remove { printer: printer.id.clone(), name: printer.name.clone() };
        self.open_dialog(dialog, cx);
    }

    pub(crate) fn confirm_remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Remove { printer, .. }) = &self.dialog else { return };
        let id = printer.clone();
        match self.service.remove_printer(&id) {
            Ok(()) => {
                self.checks.remove(&id);
                self.close_dialog(cx);
                self.notify_status("Printer removed.", Tone::Good, None, cx);
                self.refresh_printers(window, cx);
            }
            Err(e) => self.dialog_error = e.message,
        }
        cx.notify();
    }

    // ---------------------------------------------------------------- inspect

    pub(crate) fn ask_inspect(&mut self, discovery_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(device) = self.found.iter().find(|d| d.discovery_id == discovery_id) else { return };
        let title = format!("Inspect {}", device.name.clone().unwrap_or_else(|| "device".into()));
        let id = device.discovery_id.clone();
        self.open_dialog(Dialog::Inspect { title, result: None }, cx);
        let service = self.service.clone();
        self.run(window, cx, async move { service.inspect_device(&id).await }, |this, result, _, cx| {
            if let Some(Dialog::Inspect { result: shown, .. }) = &mut this.dialog {
                *shown = Some(
                    result
                        .map(|inspection| {
                            let items = gatt_items(&inspection);
                            Inspected { tree: cx.new(|cx| TreeState::new(cx).items(items)), inspection }
                        })
                        .map_err(|e| e.message),
                );
            }
        });
    }

    // ---------------------------------------------------------------- advanced settings

    pub(crate) fn ask_advanced(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.printers.iter().find(|p| p.id == id).map(|p| p.name.clone()) else { return };
        let doc = match self.service.printer_profile_doc(id) {
            Ok(doc) => doc,
            Err(e) => return self.fail(&e, cx),
        };
        let parsed: Option<Value> = serde_json::from_str(&doc.current_json).ok();
        let base: Option<Value> = serde_json::from_str(&doc.base_json).ok();
        let json = cx.new(|cx| TextareaState::new(window, cx).rows(9).default_value(doc.current_json.clone()));
        let quick: Vec<_> = base
            .as_ref()
            .map(quick_fields_of)
            .unwrap_or_default()
            .into_iter()
            .map(|index| {
                let path = QUICK_FIELDS[index].1;
                let value = parsed.as_ref().and_then(|p| get_path(p, path)).map(field_text).unwrap_or_default();
                (index, cx.new(|cx| InputState::new(window, cx).default_value(value)))
            })
            .collect();
        let mut subscriptions = vec![cx.subscribe_in(&json, window, |this, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::Change) {
                this.adv_json_edited(window, cx);
            }
        })];
        for (position, (_, field)) in quick.iter().enumerate() {
            subscriptions.push(cx.subscribe_in(field, window, move |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.adv_quick_edited(position, window, cx);
                }
            }));
        }
        let dialog = AdvancedDialog {
            printer: id.to_owned(),
            title: format!("Advanced settings for {name}"),
            base,
            doc,
            json,
            quick,
            _subscriptions: subscriptions,
        };
        self.open_dialog(Dialog::Advanced(Box::new(dialog)), cx);
    }

    /// The JSON changed: show its values in the quick fields.
    fn adv_json_edited(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Advanced(dialog)) = &self.dialog else { return };
        let parsed: Option<Value> = serde_json::from_str(&dialog.json.read(cx).value()).ok().filter(Value::is_object);
        if let Some(parsed) = parsed {
            for (index, field) in &dialog.quick {
                let value = get_path(&parsed, QUICK_FIELDS[*index].1).map(field_text).unwrap_or_default();
                if field.read(cx).value() != value.as_str() {
                    field.update(cx, |s, cx| s.set_value(value, window, cx));
                }
            }
        }
        cx.notify();
    }

    /// A quick field changed: write a whole number into the JSON.
    fn adv_quick_edited(&mut self, position: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Advanced(dialog)) = &self.dialog else { return };
        let (index, field) = &dialog.quick[position];
        let typed = field.read(cx).value();
        let mut parsed: Option<Value> =
            serde_json::from_str(&dialog.json.read(cx).value()).ok().filter(Value::is_object);
        if let (Some(doc), Ok(n)) = (parsed.as_mut(), typed.trim().parse::<u64>()) {
            set_path(doc, QUICK_FIELDS[*index].1, n);
            if let Ok(pretty) = serde_json::to_string_pretty(doc) {
                dialog.json.update(cx, |s, cx| s.set_value(pretty, window, cx));
            }
        }
        cx.notify();
    }

    pub(crate) fn adv_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Advanced(dialog)) = &self.dialog else { return };
        let request =
            SavePrinterProfileRequest { printer_id: dialog.printer.clone(), json: dialog.json.read(cx).value().into() };
        match self.service.save_printer_profile(request) {
            Ok(printer) => {
                self.close_dialog(cx);
                self.notify_status(
                    format!(
                        "Saved the settings for {}. Print a short test strip before relying on them.",
                        printer.name
                    ),
                    Tone::Good,
                    None,
                    cx,
                );
                self.applied_printer = None;
                self.refresh_printers(window, cx);
            }
            Err(e) => self.dialog_error = e.message,
        }
        cx.notify();
    }

    pub(crate) fn adv_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Advanced(dialog)) = &self.dialog else { return };
        match self.service.reset_printer_profile(&dialog.printer) {
            Ok(printer) => {
                self.close_dialog(cx);
                self.notify_status(format!("{} uses its built-in settings again.", printer.name), Tone::Good, None, cx);
                self.applied_printer = None;
                self.refresh_printers(window, cx);
            }
            Err(e) => self.dialog_error = e.message,
        }
        cx.notify();
    }

    /// Write the printer's saved settings as a complete profile file the owner can keep or share.
    pub(crate) fn adv_export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Dialog::Advanced(dialog)) = &self.dialog else { return };
        let printer = dialog.printer.clone();
        let name = format!("{}-custom.json", dialog.doc.base_profile_id);
        let service = self.service.clone();
        let export = async move {
            let picked = tokio::task::spawn_blocking(move || {
                rfd::FileDialog::new()
                    .set_title("Export printer profile")
                    .set_file_name(name)
                    .add_filter("Printer profile", &["json"])
                    .save_file()
            })
            .await
            .ok()
            .flatten()?;
            Some(service.save_printer_profile_file(&printer, &picked).await)
        };
        self.run(window, cx, export, |this, outcome, _, cx| match outcome {
            Some(Ok(())) => this.notify_status("Saved the printer profile file.", Tone::Good, None, cx),
            Some(Err(e)) => {
                this.dialog_error = e.message;
                cx.notify();
            }
            None => {}
        });
    }

    /// On macOS, where Bluetooth access is granted per app: open its Privacy & Security pane.
    pub(crate) fn open_bluetooth_settings(&mut self, cx: &mut Context<Self>) {
        let opened = std::process::Command::new("/usr/bin/open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Bluetooth")
            .status();
        if let Err(e) = opened {
            self.fail(&AppError::internal(e), cx);
        }
    }
}

/// The profile a printer prints with: exactly its saved revision, or none when this version of
/// NuPrint does not have it.
pub(crate) fn selected_profile<'a>(
    printers: &[SavedPrinter],
    profiles: &'a [ProfileSummary],
    selected: Option<&str>,
) -> Option<&'a ProfileSummary> {
    let printer = printers.iter().find(|p| Some(p.id.as_str()) == selected)?;
    if !printer.profile_available {
        return None;
    }
    profiles.iter().find(|p| p.id == printer.profile_id && p.revision == printer.profile_revision)
}

/// A JSON value as a quick field shows it.
fn field_text(value: &Value) -> String {
    value.to_string().trim_matches('"').to_owned()
}

/// An inspection as plain text, for copying.
pub(crate) fn inspection_text(inspection: &DeviceInspection) -> String {
    let mut out = String::new();
    for service in &inspection.services {
        out += &format!("Service {}\n", service.uuid);
        for ch in &service.characteristics {
            out += &format!("  {}  [{}]\n", ch.uuid, ch.properties.join(", "));
        }
    }
    out += &format!("\nWrite size: {} bytes\n", inspection.max_write_len);
    let models = if inspection.compatible.is_empty() {
        "none".to_owned()
    } else {
        inspection.compatible.iter().map(|m| m.display_name.clone()).collect::<Vec<_>>().join(", ")
    };
    out += &format!("Matching models: {models}\n");
    for rejected in &inspection.rejected {
        out += &format!("Rejected: {rejected}\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use nuprint_core::profile::ProfileRegistry;

    fn printer(profile_id: &str, profile_revision: u32) -> SavedPrinter {
        SavedPrinter {
            id: "p1".into(),
            name: "Test printer".into(),
            backend_id: "mock".into(),
            address: None,
            profile_id: profile_id.into(),
            profile_revision,
            profile_name: "Edited".into(),
            support: SupportLevel::Experimental,
            firmware: None,
            last_seen_ms: None,
            settings: PrinterSettings { density: Density::Normal, feed_mm: 12 },
            profile_available: true,
            customized: true,
        }
    }

    #[test]
    fn the_selected_printer_gets_exactly_its_profile_revision() {
        let builtin = ProfileRegistry::builtin().unwrap().summaries().remove(0);
        let custom = |revision| ProfileSummary { id: "custom:p1".into(), revision, ..builtin.clone() };
        let mut profiles = vec![builtin.clone(), custom(1), custom(2)];
        let mut printers = vec![printer("custom:p1", 2)];
        let revision = |printers: &[SavedPrinter], profiles: &[ProfileSummary], selected| {
            selected_profile(printers, profiles, selected).map(|p| (p.id.clone(), p.revision))
        };
        assert_eq!(revision(&printers, &profiles, Some("p1")), Some(("custom:p1".into(), 2)));

        // A revision the catalog has not loaded yet selects nothing rather than an older one.
        printers[0].profile_revision = 3;
        assert!(revision(&printers, &profiles, Some("p1")).is_none());
        profiles.push(custom(3));
        assert_eq!(revision(&printers, &profiles, Some("p1")).map(|r| r.1), Some(3));

        printers[0].profile_available = false;
        assert!(revision(&printers, &profiles, Some("p1")).is_none());
        printers[0].profile_available = true;
        assert!(revision(&printers, &profiles, None).is_none());
    }
}
