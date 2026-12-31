//! Plain wording and number helpers shared by the screens.

use nuprint_core::api::*;
use serde_json::Value;

use crate::theme::Tone;

pub fn job_label(state: JobState) -> &'static str {
    match state {
        JobState::Held => "Held",
        JobState::Queued => "Waiting",
        JobState::Connecting => "Connecting",
        JobState::Sending => "Sending",
        JobState::WaitingForReady => "Finishing",
        JobState::Completed => "Done · printer ready",
        JobState::TransferUnconfirmed => "Sent · output unconfirmed",
        JobState::Accepted => "Accepted",
        JobState::Failed => "Failed",
        JobState::Uncertain => "Uncertain — check paper",
        JobState::Cancelled => "Cancelled",
    }
}

pub fn job_tone(state: JobState) -> Tone {
    match state {
        JobState::Held | JobState::TransferUnconfirmed | JobState::Uncertain => Tone::Warn,
        JobState::Queued | JobState::Cancelled => Tone::Neutral,
        JobState::Connecting | JobState::Sending | JobState::WaitingForReady => Tone::Active,
        JobState::Completed | JobState::Accepted => Tone::Good,
        JobState::Failed => Tone::Bad,
    }
}

pub fn support_label(level: SupportLevel) -> &'static str {
    match level {
        SupportLevel::Candidate => "Not supported",
        SupportLevel::Experimental => "Experimental",
        SupportLevel::VerifiedBasic => "Verified",
        SupportLevel::ReleaseSupported => "Supported",
    }
}

pub fn support_tone(level: SupportLevel) -> Tone {
    match level {
        SupportLevel::Candidate => Tone::Bad,
        SupportLevel::Experimental => Tone::Warn,
        SupportLevel::VerifiedBasic | SupportLevel::ReleaseSupported => Tone::Good,
    }
}

/// (label, explanation, tone)
pub fn adapter_text(status: AdapterStatus) -> (&'static str, &'static str, Tone) {
    match status {
        AdapterStatus::Ready => ("Bluetooth is on", "Turn the printer on and keep it close, then find it.", Tone::Good),
        AdapterStatus::PoweredOff => {
            ("Bluetooth is off", "Turn Bluetooth on in the system settings, then recheck.", Tone::Warn)
        }
        AdapterStatus::Absent => {
            ("No Bluetooth adapter", "This computer has no Bluetooth Low Energy adapter NuPrint can use.", Tone::Bad)
        }
        AdapterStatus::PermissionDenied => (
            "Bluetooth is blocked",
            "Allow NuPrint to use Bluetooth in the system privacy settings, then recheck.",
            Tone::Bad,
        ),
        AdapterStatus::PermissionNotAsked => (
            "Bluetooth permission needed",
            "The system will ask for permission the first time NuPrint looks for printers.",
            Tone::Warn,
        ),
        AdapterStatus::PermissionPending => {
            ("Waiting for permission", "Answer the system's Bluetooth permission prompt.", Tone::Warn)
        }
        AdapterStatus::Unknown => {
            ("Bluetooth state unknown", "Try finding printers; the result will say what is wrong.", Tone::Neutral)
        }
    }
}

pub fn time_of_day(at_ms: i64) -> String {
    let secs = at_ms.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// A UTC day, counted from 1970-01-01, as "Dec 14".
pub fn day_label(day: i64) -> String {
    // Howard Hinnant's civil-from-days.
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {d}", MONTHS[(m - 1) as usize])
}

pub fn level_label(level: LogLevel) -> (&'static str, Tone) {
    match level {
        LogLevel::Info => ("INFO", Tone::Neutral),
        LogLevel::Warn => ("WARN", Tone::Warn),
        LogLevel::Error => ("ERROR", Tone::Bad),
        LogLevel::Debug => ("DEBUG", Tone::Neutral),
    }
}

pub fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

pub fn format_mm(mm: f32) -> String {
    let rounded = (mm * 10.0).round() / 10.0;
    if rounded.fract() == 0.0 { format!("{} mm", rounded as i64) } else { format!("{rounded:.1} mm") }
}

pub fn format_bytes(bytes: u64) -> String {
    let bytes = bytes as f64;
    if bytes >= 1_048_576.0 {
        format!("{:.1} MB", bytes / 1_048_576.0)
    } else {
        format!("{:.0} KB", (bytes / 1024.0).max(1.0))
    }
}

/// How much of a job has been sent, from 0 to 1.
pub fn sent_fraction(sent: u64, total: u64) -> f32 {
    if total == 0 { 0.0 } else { (sent as f64 / total as f64).clamp(0.0, 1.0) as f32 }
}

pub fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The first non-empty line of the text, without a leading heading mark.
pub fn title_from_text(text: &str) -> String {
    let line = text.lines().map(|l| l.trim().trim_start_matches("# ").trim()).find(|l| !l.is_empty());
    let line = line.unwrap_or("Text");
    let mut title: String = line.chars().take(40).collect();
    if line.chars().count() > 40 {
        title.push('…');
    }
    title
}

// ---------------------------------------------------------------- advanced settings

/// The settings people tune while testing; everything else is in the JSON.
pub const QUICK_FIELDS: [(&str, &[&str]); 6] = [
    ("Heat: light", &["driver", "energy", "light"]),
    ("Heat: normal", &["driver", "energy", "normal"]),
    ("Heat: dark", &["driver", "energy", "dark"]),
    ("Print speed", &["driver", "print_speed"]),
    ("Chunk size (bytes)", &["transport", "max_chunk_bytes"]),
    ("Delay between chunks (ms)", &["transport", "pacing", "chunk_delay_ms"]),
];

/// The [`QUICK_FIELDS`] this printer has, by index: heat and print speed are not settings of every
/// protocol, and adding one a driver doesn't know makes the profile invalid.
pub fn quick_fields_of(base: &Value) -> Vec<usize> {
    (0..QUICK_FIELDS.len()).filter(|i| get_path(base, QUICK_FIELDS[*i].1).is_some()).collect()
}

pub fn get_path<'a>(doc: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(doc, |node, key| node.get(*key))
}

pub fn set_path(doc: &mut Value, path: &[&str], value: u64) {
    let Some((head, rest)) = path.split_first() else { return };
    if !doc.is_object() {
        *doc = Value::Object(Default::default());
    }
    let map = doc.as_object_mut().expect("object");
    if rest.is_empty() {
        map.insert((*head).to_owned(), Value::from(value));
    } else {
        set_path(map.entry((*head).to_owned()).or_insert_with(|| Value::Object(Default::default())), rest, value);
    }
}

/// A quarter to twice the built-in normal heat; other fields have fixed limits.
pub fn quick_range(index: usize, base: Option<&Value>) -> (u64, u64) {
    match index {
        0..=2 => {
            let normal =
                base.and_then(|b| get_path(b, &["driver", "energy", "normal"])).and_then(Value::as_u64).unwrap_or(5000);
            (normal / 4, normal * 2)
        }
        3 => (1, 255),
        4 => (20, 512),
        _ => (0, 120_000),
    }
}
