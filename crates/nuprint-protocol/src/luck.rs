//! `luckprinter`: the ESC/POS-like command set of the LuckPrinter SDK, as spoken by the Lidl
//! Tronic / SilverCrest "Mini Pocket Printer" 5890, the Luck Jingle S1 and their siblings.
//!
//! Independently implemented from the findings of MIT-licensed projects; docs/luckprinter-protocol.md
//! names them and records which parts they observed on hardware and which they only read in the
//! vendor SDK. NuPrint has not been tested on one of these printers yet.
//!
//! Three rules decide whether a page prints. A job starts with an enable command and a *separate*
//! wake-up write, or the printer accepts everything and does nothing. Large writes wait for the
//! credits the printer grants ([`FlowControl::Credits`]) and stay within the size it announces
//! ([`ProtocolEvent::PacketLimit`]). And the raster is cut the way the model wants it: the 5890
//! drops one large command, while the S1 leaves a blank stripe between two.
//!
//! ```
//! use nuprint_protocol::luck::{LuckDriver, LuckParams};
//! use nuprint_protocol::{Density, MonoBitmap, PrintRequest};
//!
//! let driver = LuckDriver::new(LuckParams::pocket_5890_reference())?;
//! let page = MonoBitmap::from_fn(384, 25, |x, y| (x, y) == (0, 0))?;
//! let commands = driver.encode_job(&PrintRequest { bitmap: &page, density: Density::Normal, trailing_feed_mm: 10 })?;
//!
//! assert_eq!(commands[0], [0x10, 0xFF, 0xF1, 0x03]); // enable
//! assert_eq!(commands[1], [0; 12]); // wake-up, a write of its own
//! // 25 rows make a band of 24 and one of 1; the leftmost dot is the highest bit.
//! assert_eq!(commands[3][..9], [0x1D, 0x76, 0x30, 0, 48, 0, 24, 0, 0x80]);
//! assert_eq!(commands[4][..8], [0x1D, 0x76, 0x30, 0, 48, 0, 1, 0]);
//! assert_eq!(commands[5], [0x1B, 0x4A, 80]); // 10 mm of feed
//! assert_eq!(commands[6], [0x10, 0xFF, 0xF1, 0x45]); // stop
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::driver::{
    CompletionPolicy, Density, DeviceInfo, DiagnosticQuery, ExchangePlan, FeedCapability, FlowControl,
    MAX_EDITED_FEED_MM, NotificationDecoder, PlanStep, PrintRequest, PrinterDriver, ProtocolError, ProtocolEvent,
    StatusFlag, StatusReport, StatusTiming, check_raster,
};

pub const PROTOCOL_ID: &str = "luckprinter";
pub const PROTOCOL_VERSION: u32 = 1;

const ENABLE: [u8; 4] = [0x10, 0xFF, 0xF1, 0x03];
const WAKE: [u8; 12] = [0; 12];
const STOP: [u8; 4] = [0x10, 0xFF, 0xF1, 0x45];
const SET_DENSITY: [u8; 4] = [0x10, 0xFF, 0x10, 0x00];
const RASTER: [u8; 4] = [0x1D, 0x76, 0x30, 0x00];
const FEED_DOTS: [u8; 2] = [0x1B, 0x4A];
const READ_STATUS: [u8; 3] = [0x10, 0xFF, 0x40];
const READ_MODEL: [u8; 4] = [0x10, 0xFF, 0x20, 0xF0];
const READ_FIRMWARE: [u8; 4] = [0x10, 0xFF, 0x20, 0xF1];
const READ_BATTERY: [u8; 4] = [0x10, 0xFF, 0x50, 0xF1];

/// Commands up to this length are sent without a credit, as the clients tested on hardware do:
/// the first credits may only arrive once the printer is awake.
const FREE_COMMAND_BYTES: usize = 63;
/// The SDK's levels: 0 light, 1 medium, 2 dark.
const MAX_DENSITY_LEVEL: u8 = 2;
/// Shortest printable run read as a model or firmware name: one S1 reports just `S1`.
const MIN_TEXT_REPLY: usize = 2;

/// Model parameters supplied by a reviewed profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LuckParams {
    pub width_dots: u32,
    pub max_height: u32,
    /// The printer's darkness level per named preset.
    pub density_level: BTreeMap<Density, u8>,
    /// Rows per raster command. A model that wants the whole page in one uses `max_height`.
    pub band_rows: u16,
    /// Whether queries, not only jobs, need the enable and wake-up commands around them.
    pub activate_queries: bool,
    pub feed_dots_per_mm: u16,
    pub feed: FeedCapability,
    pub timing: StatusTiming,
}

impl LuckParams {
    /// Values for the 5890 pocket printer (docs/luckprinter-protocol.md). Profiles should supply
    /// these explicitly; this exists for tests and as a review reference.
    pub fn pocket_5890_reference() -> Self {
        Self {
            width_dots: 384,
            max_height: 4000,
            density_level: BTreeMap::from([(Density::Light, 0), (Density::Normal, 1), (Density::Dark, 2)]),
            band_rows: 24,
            activate_queries: true,
            feed_dots_per_mm: 8,
            feed: FeedCapability { min_mm: 0, max_mm: 30, default_mm: 10, calibrated_reduced: false },
            timing: StatusTiming {
                status_timeout_ms: 5000,
                settle_ms: 2000,
                ready_poll_ms: 1000,
                ready_deadline_ms: 60_000,
            },
        }
    }

    /// Check that these settings can drive the protocol at all.
    ///
    /// # Errors
    ///
    /// A message naming the first problem: a width that is not a whole number of bytes or does
    /// not fit the raster header, no height bound or normal darkness, an unknown darkness level,
    /// empty bands, or inconsistent feed bounds.
    pub fn validate(&self) -> Result<(), String> {
        let row_bytes = self.width_dots / 8;
        if row_bytes == 0 || !self.width_dots.is_multiple_of(8) || row_bytes > u32::from(u16::MAX) {
            return Err("luckprinter width must be a multiple of 8 dots that fits the raster header".into());
        }
        if self.max_height == 0 || !self.density_level.contains_key(&Density::Normal) {
            return Err("luckprinter profile needs a height bound and a normal darkness level".into());
        }
        if self.density_level.values().any(|level| *level > MAX_DENSITY_LEVEL) {
            return Err(format!("luckprinter darkness levels are 0–{MAX_DENSITY_LEVEL}"));
        }
        if self.band_rows == 0 {
            return Err("band_rows must be at least 1".into());
        }
        if self.feed.min_mm > self.feed.max_mm || !self.feed.contains(self.feed.default_mm) {
            return Err("luckprinter feed bounds are inconsistent".into());
        }
        Ok(())
    }

    /// Extra limits for values an owner edited, on top of [`Self::validate`].
    ///
    /// # Errors
    ///
    /// A message, written for the person editing, naming the first value outside its limit.
    pub fn check_edit(&self) -> Result<(), String> {
        if self.feed_dots_per_mm == 0 {
            return Err("feed_dots_per_mm must be at least 1.".into());
        }
        if self.feed.max_mm > MAX_EDITED_FEED_MM {
            return Err(format!("feed.max_mm must be at most {MAX_EDITED_FEED_MM}."));
        }
        self.timing.check_edit()
    }
}

/// SDK status bits. Of these, only `00` (ready, paper present) is well proven on hardware.
fn status_flags(value: u8) -> Vec<StatusFlag> {
    [
        (0x04, StatusFlag::PaperOut),
        (0x02, StatusFlag::CoverOpen),
        (0x50, StatusFlag::Overheated),
        (0x08, StatusFlag::LowPower),
        (0x20, StatusFlag::Charging),
        (0x01, StatusFlag::Printing),
    ]
    .into_iter()
    .filter(|(bits, _)| value & bits != 0)
    .map(|(_, flag)| flag)
    .collect()
}

/// SDK codes for a fault the printer reports by itself, as `FF nn`.
fn fault_flag(code: u8) -> Option<StatusFlag> {
    match code {
        0x01 => Some(StatusFlag::PaperOut),
        0x02 => Some(StatusFlag::CoverOpen),
        0x03 | 0x13 => Some(StatusFlag::Overheated),
        0x04 => Some(StatusFlag::LowPower),
        _ => None,
    }
}

/// Replies have no framing: each notification is one reply, told apart by length and content.
#[derive(Default)]
struct LuckDecoder {
    model: Option<String>,
}

impl NotificationDecoder for LuckDecoder {
    fn feed(&mut self, data: &[u8]) -> Vec<ProtocolEvent> {
        let event = match data {
            [] => return Vec::new(),
            // Never a reply, although it can arrive between a query and its answer.
            [0x01, credits] => ProtocolEvent::FlowCredit(*credits),
            [0x02, low, high] if (*low, *high) != (0, 0) => {
                ProtocolEvent::PacketLimit(u16::from_le_bytes([*low, *high]))
            }
            // The top bit is no status: a lone `AA` ends a job, like `AA 0D 0A`.
            [status] if status & 0x80 == 0 => {
                ProtocolEvent::Status(StatusReport { raw: vec![*status], flags: status_flags(*status) })
            }
            [first, rest @ ..] => {
                if let ([0xFF, code], Some(flag)) = (data, rest.first().copied().and_then(fault_flag)) {
                    ProtocolEvent::Status(StatusReport { raw: vec![0xFF, *code], flags: vec![flag] })
                } else if let Some(text) = text_reply(data) {
                    ProtocolEvent::DeviceInfo(self.device_info(text, data))
                } else {
                    // Battery (`00 nn`), `OK` and `AA`.
                    ProtocolEvent::Unhandled { opcode: *first, payload: rest.to_vec() }
                }
            }
        };
        vec![event]
    }
}

impl LuckDecoder {
    /// The model (`A2Y`) and firmware (`V1.06LY`) arrive as separate replies; report what is known.
    fn device_info(&mut self, text: String, raw: &[u8]) -> DeviceInfo {
        let is_firmware = text.strip_prefix('V').is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
        let firmware = match &self.model {
            Some(model) if is_firmware => format!("{model} {text}"),
            _ => text.clone(),
        };
        if !is_firmware {
            self.model = Some(text);
        }
        DeviceInfo { firmware: Some(firmware), raw: raw.to_vec() }
    }
}

fn text_reply(data: &[u8]) -> Option<String> {
    let text: String = data.iter().filter(|b| matches!(b, b' '..=b'~')).map(|b| char::from(*b)).collect();
    let text = text.trim();
    (text.len() >= MIN_TEXT_REPLY && !text.starts_with("OK")).then(|| text.to_owned())
}

pub struct LuckDriver {
    params: LuckParams,
}

impl LuckDriver {
    /// # Errors
    ///
    /// The message from [`LuckParams::validate`] when the parameters are inconsistent.
    pub fn new(params: LuckParams) -> Result<Self, String> {
        params.validate()?;
        Ok(Self { params })
    }

    /// `queries` as this model answers them, each a write of its own. An activation covers all
    /// of them in one write, as clients tested on a 5890 send them.
    fn query_writes(&self, queries: &[&[u8]]) -> Vec<Vec<u8>> {
        if self.params.activate_queries {
            vec![ENABLE.to_vec(), WAKE.to_vec(), queries.concat(), STOP.to_vec()]
        } else {
            queries.iter().map(|query| query.to_vec()).collect()
        }
    }

    /// The commands of one page in order. Each must start a Bluetooth write of its own.
    ///
    /// # Errors
    ///
    /// [`ProtocolError::FeedOutOfRange`], [`ProtocolError::UnsupportedDensity`] or
    /// [`ProtocolError::InvalidRaster`]. All checks run before any byte is produced.
    pub fn encode_job(&self, request: &PrintRequest<'_>) -> Result<Vec<Vec<u8>>, ProtocolError> {
        let p = &self.params;
        p.feed.check(request.trailing_feed_mm)?;
        let level = *p
            .density_level
            .get(&request.density)
            .ok_or_else(|| ProtocolError::UnsupportedDensity(request.density.as_str().into()))?;
        let bitmap = request.bitmap;
        check_raster(bitmap, p.width_dots, p.max_height)?;

        let mut out = vec![ENABLE.to_vec(), WAKE.to_vec(), [&SET_DENSITY[..], &[level]].concat()];
        let stride = bitmap.stride();
        let row_bytes = u16::try_from(stride).map_err(|_| ProtocolError::PayloadTooLarge(stride))?;
        for band in bitmap.data().chunks(stride * usize::from(p.band_rows)) {
            // At most `band_rows`, so it fits.
            let rows = (band.len() / stride) as u16;
            out.push([&RASTER[..], &row_bytes.to_le_bytes(), &rows.to_le_bytes(), band].concat());
        }
        let mut remaining = u32::from(request.trailing_feed_mm) * u32::from(p.feed_dots_per_mm);
        while remaining > 0 {
            let dots = u8::try_from(remaining).unwrap_or(u8::MAX);
            out.push([&FEED_DOTS[..], &[dots]].concat());
            remaining -= u32::from(dots);
        }
        out.push(STOP.to_vec());
        Ok(out)
    }
}

impl PrinterDriver for LuckDriver {
    fn protocol_id(&self) -> &'static str {
        PROTOCOL_ID
    }

    fn protocol_version(&self) -> u32 {
        PROTOCOL_VERSION
    }

    fn new_decoder(&self) -> Box<dyn NotificationDecoder> {
        Box::new(LuckDecoder::default())
    }

    fn flow_control(&self) -> FlowControl {
        FlowControl::Credits { free_command_bytes: FREE_COMMAND_BYTES }
    }

    fn status_query(&self) -> Option<Vec<Vec<u8>>> {
        Some(self.query_writes(&[&READ_STATUS]))
    }

    fn status_timeout(&self) -> Duration {
        Duration::from_millis(self.params.timing.status_timeout_ms)
    }

    fn diagnostic_queries(&self) -> Vec<DiagnosticQuery> {
        let writes = self.query_writes(&[&READ_MODEL, &READ_FIRMWARE, &READ_BATTERY]);
        vec![DiagnosticQuery { name: "device_info", writes, required: false }]
    }

    fn densities(&self) -> Vec<Density> {
        self.params.density_level.keys().copied().collect()
    }

    fn feed(&self) -> FeedCapability {
        self.params.feed
    }

    fn width_dots(&self) -> u32 {
        self.params.width_dots
    }

    fn max_height(&self) -> u32 {
        self.params.max_height
    }

    fn plan_job(&self, request: &PrintRequest<'_>) -> Result<ExchangePlan, ProtocolError> {
        let commands = self.encode_job(request)?;
        let t = &self.params.timing;
        let deadline = Duration::from_millis(t.ready_deadline_ms);
        let mut steps = Vec::with_capacity(commands.len() + 3);
        steps.push(PlanStep::RequireReady { timeout: self.status_timeout() });
        steps.extend(commands.into_iter().map(|bytes| PlanStep::SendPrintData { bytes }));
        steps.push(PlanStep::Settle(Duration::from_millis(t.settle_ms)));
        steps.push(PlanStep::PollUntilReady {
            interval: Duration::from_millis(t.ready_poll_ms),
            deadline,
            // Commands run in order, so the reply can wait behind rows still being printed.
            query_timeout: deadline,
        });
        Ok(ExchangePlan { steps, completion: CompletionPolicy::StatusConfirmedReady })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::MonoBitmap;

    fn driver() -> LuckDriver {
        LuckDriver::new(LuckParams::pocket_5890_reference()).unwrap()
    }

    fn encode(bitmap: &MonoBitmap, density: Density, trailing_feed_mm: u16) -> Result<Vec<Vec<u8>>, ProtocolError> {
        driver().encode_job(&PrintRequest { bitmap, density, trailing_feed_mm })
    }

    #[test]
    fn bands_carry_every_row_once_in_canonical_bit_order() {
        let bitmap = MonoBitmap::from_fn(384, 60, |x, y| (x + y) % 7 == 0).unwrap();
        let commands = encode(&bitmap, Density::Dark, 0).unwrap();
        assert_eq!(commands[2], [0x10, 0xFF, 0x10, 0x00, 2]);
        let bands: Vec<_> = commands.iter().filter(|c| c.starts_with(&RASTER)).collect();
        assert_eq!(bands.iter().map(|b| b[6]).collect::<Vec<_>>(), [24, 24, 12]);
        let rows: Vec<u8> = bands.iter().flat_map(|b| b[8..].iter().copied()).collect();
        assert_eq!(rows, bitmap.data());
    }

    #[test]
    fn a_whole_page_can_be_one_raster_command() {
        let mut params = LuckParams::pocket_5890_reference();
        params.band_rows = 4000;
        let bitmap = MonoBitmap::from_fn(384, 1000, |x, y| x == y % 384).unwrap();
        let request = PrintRequest { bitmap: &bitmap, density: Density::Normal, trailing_feed_mm: 0 };
        let commands = LuckDriver::new(params).unwrap().encode_job(&request).unwrap();
        let bands: Vec<_> = commands.iter().filter(|c| c.starts_with(&RASTER)).collect();
        assert_eq!(bands.len(), 1);
        assert_eq!(bands[0][4..8], [48, 0, 0xE8, 0x03]);
        assert_eq!(&bands[0][8..], bitmap.data());
    }

    #[test]
    fn feed_is_omitted_at_zero_and_split_above_one_byte() {
        let bitmap = MonoBitmap::new(384, 1).unwrap();
        let feeds = |driver: &LuckDriver, mm| -> Vec<u8> {
            let request = PrintRequest { bitmap: &bitmap, density: Density::Normal, trailing_feed_mm: mm };
            let commands = driver.encode_job(&request).unwrap();
            assert_eq!(commands.last().unwrap(), &STOP);
            commands.iter().filter(|c| c.starts_with(&FEED_DOTS)).map(|c| c[2]).collect()
        };
        assert!(feeds(&driver(), 0).is_empty());
        assert_eq!(feeds(&driver(), 30), [240]);
        let mut params = LuckParams::pocket_5890_reference();
        params.feed.max_mm = 50;
        assert_eq!(feeds(&LuckDriver::new(params).unwrap(), 50), [255, 145]);
    }

    #[test]
    fn replies_are_told_apart_by_content() {
        let mut decoder = driver().new_decoder();
        let mut one = |data: &[u8]| decoder.feed(data).pop().unwrap();
        assert_eq!(one(&[0x01, 0x04]), ProtocolEvent::FlowCredit(4));
        assert_matches!(one(&[0x00]), ProtocolEvent::Status(s) if s.is_ready());
        assert_matches!(one(&[0x04]), ProtocolEvent::Status(s) if s.flags == [StatusFlag::PaperOut]);
        assert_matches!(one(&[0x40]), ProtocolEvent::Status(s) if s.flags == [StatusFlag::Overheated]);
        assert_matches!(one(&[0x01]), ProtocolEvent::Status(s) if s.is_busy());
        assert_matches!(one(&[0xFF, 0x01]), ProtocolEvent::Status(s) if s.flags == [StatusFlag::PaperOut]);
        assert_eq!(one(&[0x02, 0x64, 0x00]), ProtocolEvent::PacketLimit(100));
        assert_eq!(one(&[0x02, 0x2C, 0x01]), ProtocolEvent::PacketLimit(300));
        // Battery, acknowledgement, both ends of a job, and an unknown fault code.
        for noise in [&[0x00, 0x62][..], b"OK", b"OK\r\n", &[0xAA], &[0xAA, 0x0D, 0x0A], &[0xFF, 0x7F]] {
            assert_matches!(one(noise), ProtocolEvent::Unhandled { .. }, "{noise:02X?}");
        }
        assert_matches!(one(b"A2Y"), ProtocolEvent::DeviceInfo(i) if i.firmware.as_deref() == Some("A2Y"));
        assert_matches!(one(b"V1.06LY"), ProtocolEvent::DeviceInfo(i) if i.firmware.as_deref() == Some("A2Y V1.06LY"));
        assert_matches!(one(b"S1"), ProtocolEvent::DeviceInfo(i) if i.firmware.as_deref() == Some("S1"));
        assert_matches!(one(b"C&Co 3128\0"), ProtocolEvent::DeviceInfo(i) if i.firmware.as_deref() == Some("C&Co 3128"));
    }

    #[test]
    fn rejects_what_the_printer_cannot_print() {
        let page = MonoBitmap::new(384, 1).unwrap();
        assert_eq!(encode(&page, Density::Normal, 31), Err(ProtocolError::FeedOutOfRange { min: 0, max: 30 }));
        for (width, height) in [(376, 1), (384, 4001)] {
            let bitmap = MonoBitmap::new(width, height).unwrap();
            assert_matches!(encode(&bitmap, Density::Normal, 0), Err(ProtocolError::InvalidRaster(_)));
        }
        let invalid = |change: fn(&mut LuckParams)| {
            let mut params = LuckParams::pocket_5890_reference();
            change(&mut params);
            LuckDriver::new(params).is_err()
        };
        assert!(invalid(|p| p.band_rows = 0));
        assert!(invalid(|p| p.width_dots = 380));
        assert!(invalid(|p| _ = p.density_level.insert(Density::Dark, 3)));
        assert!(invalid(|p| p.feed.default_mm = 31));
    }
}
