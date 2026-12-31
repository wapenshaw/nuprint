//! Plain state shared by the screens: preferences, views, dialogs and the activity log.

use std::collections::VecDeque;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::component::tree::TreeState;
use gpui_kit::{Entity, Subscription};
use nuprint_core::api::*;
use serde::{Deserialize, Serialize};

use crate::theme::{DEFAULT_ACCENT, Tone};

/// Missing fields (from an older version's file) take their defaults.
#[derive(Serialize, Deserialize, Clone, Copy)]
#[serde(default)]
pub(crate) struct Prefs {
    /// 0 follows the system, 1 light, 2 dark.
    pub(crate) mode: i32,
    /// An index into the accent palettes; 5, the system accent, is the default.
    pub(crate) accent: i32,
    pub(crate) icon: i32,
    /// Check for a newer release at start. Off until the user turns it on.
    pub(crate) check_updates: bool,
    /// 0 follows the system's reduced-motion setting, 1 always animates, 2 never does.
    pub(crate) motion: i32,
    /// The window stays above other windows (Windows only).
    pub(crate) on_top: bool,
    /// Where the window was when it last closed.
    pub(crate) window: Option<SavedWindow>,
    /// The first-run guide was finished or skipped, so it does not open by itself.
    pub(crate) onboarded: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            mode: 0,
            accent: DEFAULT_ACCENT as i32,
            icon: 0,
            check_updates: false,
            motion: 0,
            on_top: false,
            window: None,
            onboarded: false,
        }
    }
}

impl Prefs {
    /// The preferences saved in `data_dir`, or the defaults.
    pub(crate) fn load(data_dir: &std::path::Path) -> Self {
        std::fs::read(data_dir.join("prefs.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub(crate) fn save(&self, data_dir: &std::path::Path) {
        if let Ok(json) = serde_json::to_vec(self) {
            let _ = std::fs::write(data_dir.join("prefs.json"), json);
        }
    }
}

/// The window's place and size in logical pixels, and whether it was maximized.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub(crate) struct SavedWindow {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) width: f32,
    pub(crate) height: f32,
    pub(crate) maximized: bool,
}

/// The page the window shows: one per tab.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum View {
    Print,
    Queue,
    Printers,
    Settings(Section),
}

impl View {
    /// The tabs, in order, with their names; Settings opens at its last section.
    pub(crate) const TABS: [&'static str; 4] = ["Print", "Queue", "Printers", "Settings"];

    pub(crate) fn tab(self) -> usize {
        match self {
            View::Print => 0,
            View::Queue => 1,
            View::Printers => 2,
            View::Settings(_) => 3,
        }
    }
}

/// The sections of the Settings page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Section {
    Appearance,
    Updates,
    Stats,
    Diagnostics,
}

/// What to print.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SourceMode {
    Text,
    Image,
    Pdf,
    TestPattern,
}

impl SourceMode {
    pub(crate) const ALL: [(SourceMode, &'static str); 4] = [
        (SourceMode::Text, "Text"),
        (SourceMode::Image, "Image"),
        (SourceMode::Pdf, "PDF"),
        (SourceMode::TestPattern, "Test pattern"),
    ];
}

/// The line in the status bar, with an optional button that opens a view.
#[derive(Clone)]
pub(crate) struct Status {
    pub(crate) text: String,
    pub(crate) tone: Tone,
    pub(crate) action: Option<(&'static str, View)>,
}

/// What the last connection check of one printer showed.
#[derive(Clone, Default)]
pub(crate) struct CheckView {
    pub(crate) ok: bool,
    pub(crate) line: String,
    pub(crate) flags: String,
    pub(crate) firmware: String,
    pub(crate) error: String,
    pub(crate) paper: bool,
}

impl CheckView {
    pub(crate) fn of(check: &PrinterCheck) -> Self {
        Self {
            ok: check.ready,
            line: if check.ready { "Ready to print.".into() } else { format!("Not ready: {}", check.status_text) },
            flags: check.flags.iter().map(|f| f.label()).collect::<Vec<_>>().join(", "),
            firmware: check.firmware.clone().unwrap_or_default(),
            error: String::new(),
            paper: !check.flags.contains(&StatusFlag::PaperOut),
        }
    }

    pub(crate) fn failed(message: String) -> Self {
        Self { error: message, paper: true, ..Self::default() }
    }
}

/// A dialog over the window.
pub(crate) enum Dialog {
    Save(SaveDialog),
    Remove { printer: String, name: String },
    Clear,
    Inspect { title: String, result: Option<Result<Inspected, String>> },
    Advanced(Box<AdvancedDialog>),
}

/// A read-only inspection and the tree that shows its services.
pub(crate) struct Inspected {
    pub(crate) inspection: DeviceInspection,
    pub(crate) tree: Entity<TreeState>,
}

pub(crate) struct SaveDialog {
    pub(crate) device: String,
    pub(crate) title: String,
    pub(crate) candidates: Vec<ProfileMatch>,
    pub(crate) choice: usize,
    pub(crate) ack: bool,
}

impl SaveDialog {
    pub(crate) fn level(&self) -> Option<SupportLevel> {
        self.candidates.get(self.choice).map(|c| c.support)
    }
}

pub(crate) struct AdvancedDialog {
    pub(crate) printer: String,
    pub(crate) title: String,
    pub(crate) doc: PrinterProfileDoc,
    pub(crate) base: Option<serde_json::Value>,
    pub(crate) json: Entity<TextareaState>,
    /// The boxes shown, each with its index in `QUICK_FIELDS`.
    pub(crate) quick: Vec<(usize, Entity<InputState>)>,
    pub(crate) _subscriptions: Vec<Subscription>,
}

/// The activity log keeps this many of the newest lines.
pub(crate) const MAX_LOG_LINES: usize = 500;

/// Add `line` to the log in sequence order. Log events can arrive out of order (two threads log at
/// once and the later sequence number is delivered first), and the start-up snapshot can repeat
/// the first events, so a line is placed by its sequence number and a repeat is skipped. Past
/// `max` lines the oldest go.
pub(crate) fn add_log(log: &mut VecDeque<LogLine>, line: LogLine, max: usize) {
    let Err(at) = log.binary_search_by_key(&line.seq, |l| l.seq) else { return };
    log.insert(at, line);
    while log.len() > max {
        log.pop_front();
    }
}

/// How much of the job you sent has gone to the printer, for the paper feeding out of the
/// preview's slot. Progress events carry the running count, but the job's saved record is
/// updated only after each copy's data, and a phase change, such as waiting for the printer
/// after sending or between copies, carries that older count. So for one job the feed only
/// moves forward; another job starts its own.
#[derive(Default)]
pub(crate) struct Feed {
    job: String,
    sent: f32,
}

impl Feed {
    pub(crate) fn observe(&mut self, job_id: &str, bytes_sent: u64, bytes_total: u64) {
        let fraction = crate::labels::sent_fraction(bytes_sent, bytes_total);
        if self.job == job_id {
            self.sent = self.sent.max(fraction);
        } else {
            job_id.clone_into(&mut self.job);
            self.sent = fraction;
        }
    }

    /// The share of `job_id`'s data sent so far, from 0 to 1.
    pub(crate) fn sent(&self, job_id: &str) -> f32 {
        if self.job == job_id { self.sent } else { 0. }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_feed_holds_while_the_printer_gets_ready_between_copies() {
        let mut feed = Feed::default();
        // Two copies of 100 bytes each. Each step is (event's bytes sent, expected feed).
        let steps = [
            (0, 0.),     // Connecting, saved record
            (50, 0.25),  // progress, copy 1
            (100, 0.5),  // progress, copy 1 sent
            (0, 0.5),    // waiting for ready: the saved record still says 0
            (100, 0.5),  // sending copy 2: saved after copy 1
            (150, 0.75), // progress, copy 2
            (200, 1.),   // progress, all sent
            (100, 1.),   // waiting for ready: saved after copy 1 only
        ];
        for (sent, expected) in steps {
            feed.observe("job-1", sent, 200);
            assert_eq!(feed.sent("job-1"), expected, "after an event with {sent} bytes sent");
        }
        // The next job starts from its own progress.
        feed.observe("job-2", 0, 300);
        assert_eq!(feed.sent("job-2"), 0.);
        assert_eq!(feed.sent("job-1"), 0.);
    }

    fn line(seq: u64) -> LogLine {
        LogLine { seq, at_ms: 0, level: LogLevel::Info, message: format!("line {seq}") }
    }

    fn seqs(log: &VecDeque<LogLine>) -> Vec<u64> {
        log.iter().map(|l| l.seq).collect()
    }

    #[test]
    fn a_line_delivered_after_a_newer_one_is_kept_in_order() {
        let mut log = VecDeque::new();
        add_log(&mut log, line(2), 10);
        // Sequence 1 was assigned first but its event arrived second.
        add_log(&mut log, line(1), 10);
        assert_eq!(seqs(&log), [1, 2]);
    }

    #[test]
    fn repeated_lines_are_shown_once() {
        let mut log = VecDeque::new();
        // The start-up snapshot and an event can carry the same line.
        for seq in [3, 1, 3, 1, 4] {
            add_log(&mut log, line(seq), 10);
        }
        assert_eq!(seqs(&log), [1, 3, 4]);
    }

    #[test]
    fn only_the_newest_lines_stay() {
        let mut log = VecDeque::new();
        // The newest line arrives first, then older ones past the cap.
        add_log(&mut log, line(501), 500);
        for seq in 1..=500 {
            add_log(&mut log, line(seq), 500);
        }
        assert_eq!(seqs(&log), (2..=501).collect::<Vec<_>>());
    }
}
