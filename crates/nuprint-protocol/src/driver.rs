//! Protocol-independent driver contract (docs/printer-support.md).
//!
//! A driver turns a canonical bitmap plus validated print settings into an ordered
//! [`ExchangePlan`] and interprets notification bytes as [`ProtocolEvent`]s. It never
//! performs I/O; the session in `nuprint-core` executes plans over a transport.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::MonoBitmap;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("{0}")]
    InvalidRaster(String),
    #[error("darkness preset '{0}' is not available for this printer")]
    UnsupportedDensity(String),
    #[error("Extra feed must be a whole number from {min} to {max} mm")]
    FeedOutOfRange { min: u16, max: u16 },
    #[error("packet payload of {0} bytes is too large")]
    PayloadTooLarge(usize),
    #[error("the printer did not finish the handshake: {0}")]
    Handshake(String),
}

/// Named heat/density presets. Profiles decide which are offered; there is no free heat value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Light,
    Normal,
    Dark,
}

impl Density {
    pub fn as_str(self) -> &'static str {
        match self {
            Density::Light => "light",
            Density::Normal => "normal",
            Density::Dark => "dark",
        }
    }
}

/// Parses `light`, `normal` or `dark`; anything else is [`ProtocolError::UnsupportedDensity`].
///
/// ```
/// use nuprint_protocol::{Density, ProtocolError};
///
/// assert_eq!("dark".parse::<Density>(), Ok(Density::Dark));
/// assert_eq!("Dark".parse::<Density>(), Err(ProtocolError::UnsupportedDensity("Dark".into())));
/// ```
impl std::str::FromStr for Density {
    type Err = ProtocolError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "light" => Ok(Density::Light),
            "normal" => Ok(Density::Normal),
            "dark" => Ok(Density::Dark),
            other => Err(ProtocolError::UnsupportedDensity(other.to_owned())),
        }
    }
}

/// One canonical page plus print-time settings. Feed applies after this page only when
/// `trailing_feed_mm` is non-zero; callers pass zero for all but the final page/copy.
#[derive(Debug, Clone, Copy)]
pub struct PrintRequest<'a> {
    pub bitmap: &'a MonoBitmap,
    pub density: Density,
    pub trailing_feed_mm: u16,
}

/// What evidence a model provides that a job finished (docs/technical-spec.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompletionPolicy {
    /// A fresh status reply after draining reports idle/ready.
    StatusConfirmedReady,
    /// The model acknowledges acceptance but not paper completion.
    AcknowledgedAcceptance,
    /// Write-only model: bounded drain, output unconfirmed.
    UnconfirmedTransfer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanStep {
    /// Send the status query and require a fresh, valid, non-blocking, idle report.
    RequireReady { timeout: Duration },
    /// Stream print bytes. The session chunks them, paces, honours flow control and
    /// checks for blocking faults between chunks. Frames may span chunks, but every step
    /// starts a write of its own.
    SendPrintData { bytes: Vec<u8> },
    /// Stream numbered packets of `packet_len` bytes, each a write of its own, until the printer
    /// reports them printed ([`ProtocolEvent::PacketsPrinted`]). It can go back to an earlier one
    /// at any time ([`ProtocolEvent::ResumeFrom`]).
    SendPackets { bytes: Vec<u8>, packet_len: usize },
    /// Fixed wait (e.g. letting the printer buffer drain).
    Settle(Duration),
    /// Query status until idle and writable, or fail as uncertain after `deadline`.
    PollUntilReady { interval: Duration, deadline: Duration, query_timeout: Duration },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExchangePlan {
    pub steps: Vec<PlanStep>,
    pub completion: CompletionPolicy,
}

impl ExchangePlan {
    pub fn print_bytes(&self) -> usize {
        self.steps
            .iter()
            .map(|step| match step {
                PlanStep::SendPrintData { bytes } | PlanStep::SendPackets { bytes, .. } => bytes.len(),
                _ => 0,
            })
            .sum()
    }
}

/// Status fields. Unknown bits are retained in `raw` rather than guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusFlag {
    PaperOut,
    CoverOpen,
    Overheated,
    LowPower,
    Charging,
    Printing,
}

impl StatusFlag {
    pub fn label(self) -> &'static str {
        match self {
            StatusFlag::PaperOut => "Out of paper",
            StatusFlag::CoverOpen => "Cover open",
            StatusFlag::Overheated => "Print head too hot",
            StatusFlag::LowPower => "Battery low",
            StatusFlag::Charging => "Charging",
            StatusFlag::Printing => "Printing",
        }
    }

    /// Faults that must stop a print before or during transfer.
    pub fn is_blocking(self) -> bool {
        matches!(self, StatusFlag::PaperOut | StatusFlag::CoverOpen | StatusFlag::Overheated | StatusFlag::LowPower)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusReport {
    pub raw: Vec<u8>,
    pub flags: Vec<StatusFlag>,
}

impl StatusReport {
    /// The first fault that must stop a print, if any.
    pub fn blocking_fault(&self) -> Option<StatusFlag> {
        self.flags.iter().copied().find(|f| f.is_blocking())
    }

    pub fn is_busy(&self) -> bool {
        self.flags.contains(&StatusFlag::Printing)
    }

    pub fn is_ready(&self) -> bool {
        self.blocking_fault().is_none() && !self.is_busy()
    }

    pub fn text(&self) -> String {
        if self.flags.is_empty() {
            "Ready".to_owned()
        } else {
            self.flags.iter().map(|f| f.label()).collect::<Vec<_>>().join(", ")
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// Best-effort firmware string parsed from the reply; `raw` is authoritative.
    pub firmware: Option<String>,
    pub raw: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolEvent {
    Status(StatusReport),
    FlowPause,
    FlowResume,
    /// The printer accepts this many more writes; see [`FlowControl::Credits`].
    FlowCredit(u8),
    /// The most bytes the printer takes in one write on this connection.
    PacketLimit(u16),
    /// The printer has room again and wants the packets from this index on: it dropped any later
    /// ones it was sent.
    ResumeFrom(u16),
    /// The printer has printed this many packets, the whole page.
    PacketsPrinted(u16),
    /// A reply for the [`Handshake`]. It can identify the printer, so it is kept out of the logs.
    Handshake(Vec<u8>),
    DeviceInfo(DeviceInfo),
    /// Valid frame the driver does not interpret; kept for diagnostics.
    Unhandled {
        opcode: u8,
        payload: Vec<u8>,
    },
}

/// How a printer keeps the sender from overrunning its buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowControl {
    /// Send until [`ProtocolEvent::FlowPause`], continue after [`ProtocolEvent::FlowResume`].
    PauseResume,
    /// Each write uses up one credit from [`ProtocolEvent::FlowCredit`] and waits for one when
    /// there are none. Commands of at most `free_command_bytes` are sent without waiting.
    Credits { free_command_bytes: usize },
}

/// Reassembles fragmented notifications for one characteristic.
pub trait NotificationDecoder: Send {
    fn feed(&mut self, data: &[u8]) -> Vec<ProtocolEvent>;
}

/// What a printer wants to exchange on every connection before it takes commands.
pub trait Handshake: Send {
    /// The first write.
    fn start(&self) -> Vec<u8>;
    /// The write that follows `reply`, or `None` once the printer has accepted.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::Handshake`] when the printer refuses or `reply` is not what comes next.
    fn answer(&mut self, reply: &[u8]) -> Result<Option<Vec<u8>>, ProtocolError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticQuery {
    pub name: &'static str,
    /// Sent in order, each as a write of its own.
    pub writes: Vec<Vec<u8>>,
    /// Best-effort queries do not fail diagnostics when unanswered.
    pub required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FeedCapability {
    pub min_mm: u16,
    pub max_mm: u16,
    pub default_mm: u16,
    /// Whether a non-default distance has physical calibration evidence.
    pub calibrated_reduced: bool,
}

impl FeedCapability {
    /// Whether `mm` is an accepted extra-feed distance.
    pub fn contains(&self, mm: u16) -> bool {
        (self.min_mm..=self.max_mm).contains(&mm)
    }

    pub(crate) fn check(&self, mm: u16) -> Result<(), ProtocolError> {
        if self.contains(mm) {
            Ok(())
        } else {
            Err(ProtocolError::FeedOutOfRange { min: self.min_mm, max: self.max_mm })
        }
    }
}

/// Require exactly the profile width and between one row and the profile's maximum height.
pub(crate) fn check_raster(bitmap: &MonoBitmap, width: u32, max_height: u32) -> Result<(), ProtocolError> {
    if bitmap.width() != width || !(1..=max_height).contains(&bitmap.height()) {
        return Err(ProtocolError::InvalidRaster(format!(
            "Expected a monochrome {width}-dot-wide image, 1–{max_height} rows (got {} × {})",
            bitmap.width(),
            bitmap.height()
        )));
    }
    Ok(())
}

/// How long to wait for status replies and for the printer to drain, from a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusTiming {
    pub status_timeout_ms: u64,
    pub settle_ms: u64,
    pub ready_poll_ms: u64,
    pub ready_deadline_ms: u64,
}

impl StatusTiming {
    pub(crate) fn check_edit(&self) -> Result<(), String> {
        if !(MIN_EDITED_WAIT_MS..=MAX_EDITED_STATUS_WAIT_MS).contains(&self.status_timeout_ms)
            || self.ready_poll_ms < MIN_EDITED_POLL_MS
        {
            return Err(format!(
                "status_timeout_ms must be {MIN_EDITED_WAIT_MS}–{MAX_EDITED_STATUS_WAIT_MS} and ready_poll_ms at least {MIN_EDITED_POLL_MS}."
            ));
        }
        if self.ready_deadline_ms < self.ready_poll_ms || self.ready_deadline_ms > MAX_EDITED_READY_DEADLINE_MS {
            return Err(format!("ready_deadline_ms must be from ready_poll_ms up to {MAX_EDITED_READY_DEADLINE_MS}."));
        }
        if self.settle_ms > MAX_EDITED_READY_DEADLINE_MS {
            return Err(format!("settle_ms must be at most {MAX_EDITED_READY_DEADLINE_MS}."));
        }
        Ok(())
    }
}

/// More than this much extra paper per job is never intended.
pub(crate) const MAX_EDITED_FEED_MM: u16 = 50;
/// A status reply cannot arrive faster than this...
const MIN_EDITED_WAIT_MS: u64 = 500;
/// ...and one that has not arrived after this long is not coming.
const MAX_EDITED_STATUS_WAIT_MS: u64 = 60_000;
/// Polling faster than this only spins.
const MIN_EDITED_POLL_MS: u64 = 100;
const MAX_EDITED_READY_DEADLINE_MS: u64 = 600_000;

pub trait PrinterDriver: Send + Sync {
    fn protocol_id(&self) -> &'static str;
    fn protocol_version(&self) -> u32;
    fn new_decoder(&self) -> Box<dyn NotificationDecoder>;
    /// The handshake for a new connection, if the model has one. `nonce` is fresh random data.
    fn handshake(&self, _nonce: [u8; 16]) -> Option<Box<dyn Handshake>> {
        None
    }
    fn flow_control(&self) -> FlowControl;
    /// Sent in order, each as a write of its own. Empty for a model that reports its status
    /// regularly by itself; `None` for write-only models without a status.
    fn status_query(&self) -> Option<Vec<Vec<u8>>>;
    /// How long to wait for a fresh reply to [`Self::status_query`].
    fn status_timeout(&self) -> Duration;
    /// Non-printing queries used by diagnostics (status is issued separately).
    fn diagnostic_queries(&self) -> Vec<DiagnosticQuery>;
    fn densities(&self) -> Vec<Density>;
    fn feed(&self) -> FeedCapability;
    fn width_dots(&self) -> u32;
    fn max_height(&self) -> u32;
    /// Validate and encode completely before any transport is opened.
    ///
    /// # Errors
    ///
    /// A [`ProtocolError`] when the raster size, density or feed is not valid for this model.
    fn plan_job(&self, request: &PrintRequest<'_>) -> Result<ExchangePlan, ProtocolError>;
}
