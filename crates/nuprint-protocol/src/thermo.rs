//! `thermo-5a55`: the command set of the Lidl Tronic "Mini Pocket Printer" IAN 558978, which
//! advertises itself as `Thermo Printer`. Commands start with `5A`, image packets with `55`.
//!
//! Independently implemented from the findings of MIT-licensed projects and checked against one
//! project's recording of the official app; docs/thermo-printer-protocol.md names them and records
//! what was observed on hardware. NuPrint has not been tested on one of these printers yet.
//!
//! The printer wants a [`Handshake`] on every connection. It reports its status by itself, about
//! every two seconds, and has no command that asks for it. A page is a run of numbered packets:
//! when its buffer is full it drops what follows and later names the packet it wants next
//! ([`ProtocolEvent::ResumeFrom`]), and it says when the whole page is printed
//! ([`ProtocolEvent::PacketsPrinted`]).
//!
//! ```
//! use nuprint_protocol::thermo::{ThermoDriver, ThermoParams};
//! use nuprint_protocol::{Density, MonoBitmap, PrintRequest};
//!
//! let driver = ThermoDriver::new(ThermoParams::reference())?;
//! let page = MonoBitmap::from_fn(384, 5, |x, y| (x, y) == (0, 0))?;
//! let job = driver.encode_job(&PrintRequest { bitmap: &page, density: Density::Normal, trailing_feed_mm: 0 })?;
//!
//! assert_eq!(job.density, [0x5A, 0x0C, 3]);
//! // Two rows per packet and an even number of packets: 5 rows make 4. One dot in the fullest row.
//! assert_eq!(job.start, [0x5A, 0x04, 0, 4, 0, 0, 1, 0, 0, 0, 0, 0]);
//! assert_eq!(job.packets.len(), 4 * 100);
//! assert_eq!(job.packets[..4], [0x55, 0, 0, 0x80]); // the leftmost dot is the highest bit
//! assert_eq!(job.packets[100..103], [0x55, 0, 1]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::driver::{
    CompletionPolicy, Density, DeviceInfo, DiagnosticQuery, ExchangePlan, FeedCapability, FlowControl, Handshake,
    MAX_EDITED_FEED_MM, NotificationDecoder, PlanStep, PrintRequest, PrinterDriver, ProtocolError, ProtocolEvent,
    StatusFlag, StatusReport, StatusTiming, check_raster,
};

pub const PROTOCOL_ID: &str = "thermo-5a55";
pub const PROTOCOL_VERSION: u32 = 1;

const COMMAND: u8 = 0x5A;
const PACKET: u8 = 0x55;

mod opcode {
    pub const INFO: u8 = 0x01;
    pub const STATUS: u8 = 0x02;
    pub const FEED: u8 = 0x03;
    pub const JOB: u8 = 0x04;
    pub const RESUME: u8 = 0x05;
    pub const PRINTED: u8 = 0x06;
    pub const PAUSE: u8 = 0x08;
    pub const CHALLENGE: u8 = 0x0A;
    pub const ANSWER: u8 = 0x0B;
    pub const DENSITY: u8 = 0x0C;
}

/// Most frames are zero-padded to this length, in both directions.
const FRAME_BYTES: usize = 12;
const CHALLENGE_BYTES: usize = 10;
const ID_BYTES: usize = 6;

const WIDTH_DOTS: u32 = 384;
/// Image bytes in a packet: two rows.
const PAYLOAD_BYTES: usize = 96;
/// Marker, index, image bytes and a closing zero.
const PACKET_BYTES: usize = PAYLOAD_BYTES + 4;
/// The official app always sends an even number of packets; whether the printer minds is unknown.
const PACKET_MULTIPLE: usize = 2;
/// Two rows per packet, and a packet count that is even and fits 16 bits.
const MAX_ROWS: u32 = 2 * (u16::MAX as u32 - 1);
/// The info reply's last byte on a printer that wants 104 image bytes per packet. Nobody has
/// reported one, so NuPrint does not print on it.
const WIDE_PACKETS: u8 = 0xA4;
/// Levels run from 0, light, to 6. Clients are warned never to send a higher one.
const MAX_DENSITY_LEVEL: u8 = 6;

/// Model parameters supplied by a reviewed profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThermoParams {
    pub width_dots: u32,
    pub max_height: u32,
    /// The printer's darkness level per named preset.
    pub density_level: BTreeMap<Density, u8>,
    pub feed: FeedCapability,
    /// `settle_ms` lets the feed the printer does by itself after a page finish.
    pub timing: StatusTiming,
}

impl ThermoParams {
    /// Values for the printer (docs/thermo-printer-protocol.md). Its profile should supply these
    /// explicitly; this exists for tests and as a review reference.
    pub fn reference() -> Self {
        Self {
            width_dots: WIDTH_DOTS,
            max_height: 4000,
            density_level: BTreeMap::from([(Density::Light, 1), (Density::Normal, 3), (Density::Dark, 6)]),
            feed: FeedCapability { min_mm: 0, max_mm: 30, default_mm: 0, calibrated_reduced: false },
            timing: StatusTiming {
                status_timeout_ms: 6000,
                settle_ms: 2000,
                ready_poll_ms: 100,
                ready_deadline_ms: 60_000,
            },
        }
    }

    /// Check that these settings can drive the protocol at all.
    ///
    /// # Errors
    ///
    /// A message naming the first problem: another width than the packets are made for, a height
    /// bound of zero or beyond the packet counter, no normal darkness, an unknown darkness level,
    /// or feed bounds that are inconsistent or do not fit the feed command.
    pub fn validate(&self) -> Result<(), String> {
        if self.width_dots != WIDTH_DOTS {
            return Err(format!("{PROTOCOL_ID} width must be {WIDTH_DOTS} dots"));
        }
        if !(1..=MAX_ROWS).contains(&self.max_height) || !self.density_level.contains_key(&Density::Normal) {
            return Err(format!(
                "{PROTOCOL_ID} profile needs a height bound of 1–{MAX_ROWS} and a normal darkness level"
            ));
        }
        if self.density_level.values().any(|level| *level > MAX_DENSITY_LEVEL) {
            return Err(format!("{PROTOCOL_ID} darkness levels are 0–{MAX_DENSITY_LEVEL}"));
        }
        if self.feed.min_mm > self.feed.max_mm
            || !self.feed.contains(self.feed.default_mm)
            || self.feed.max_mm > u16::from(u8::MAX)
        {
            return Err(format!("{PROTOCOL_ID} feed bounds are inconsistent"));
        }
        Ok(())
    }

    /// Extra limits for values an owner edited, on top of [`Self::validate`].
    ///
    /// # Errors
    ///
    /// A message, written for the person editing, naming the first value outside its limit.
    pub fn check_edit(&self) -> Result<(), String> {
        if self.feed.max_mm > MAX_EDITED_FEED_MM {
            return Err(format!("feed.max_mm must be at most {MAX_EDITED_FEED_MM}."));
        }
        self.timing.check_edit()
    }
}

/// A `5A` frame padded to its usual length.
fn command(opcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(FRAME_BYTES);
    frame.extend_from_slice(&[COMMAND, opcode]);
    frame.extend_from_slice(payload);
    frame.resize(FRAME_BYTES, 0);
    frame
}

/// CRC-16/XMODEM.
fn crc16(data: impl IntoIterator<Item = u8>) -> u16 {
    data.into_iter().fold(0, |crc, byte| {
        (0..8).fold(
            crc ^ (u16::from(byte) << 8),
            |crc, _| {
                if crc & 0x8000 == 0 { crc << 1 } else { (crc << 1) ^ 0x1021 }
            },
        )
    })
}

/// The exchange that opens a connection. Both sides work out a CRC of each challenge byte and the
/// printer's ID; the printer shows the low bytes and expects the high ones back. The printer tells
/// everyone its ID, so this proves nothing, and its half of the answer is not checked.
struct ThermoHandshake {
    challenge: [u8; CHALLENGE_BYTES],
    id: Option<[u8; ID_BYTES]>,
}

impl Handshake for ThermoHandshake {
    fn start(&self) -> Vec<u8> {
        command(opcode::INFO, &[])
    }

    fn answer(&mut self, reply: &[u8]) -> Result<Option<Vec<u8>>, ProtocolError> {
        let refused = |why: &str| Err(ProtocolError::Handshake(why.into()));
        match (reply, self.id) {
            ([COMMAND, opcode::INFO, _, _, id @ .., _, packets], None) => {
                if *packets == WIDE_PACKETS {
                    return refused("it takes another size of image packet");
                }
                let Ok(id) = id.try_into() else { return refused("its introduction has an unknown length") };
                self.id = Some(id);
                Ok(Some(command(opcode::CHALLENGE, &self.challenge)))
            }
            ([COMMAND, opcode::CHALLENGE, ..], Some(id)) => {
                let high = self.challenge.map(|byte| crc16([byte].into_iter().chain(id)).to_be_bytes()[0]);
                Ok(Some(command(opcode::ANSWER, &high)))
            }
            ([COMMAND, opcode::ANSWER, 0x01, ..], Some(_)) => Ok(None),
            ([COMMAND, opcode::ANSWER, ..], _) => refused("it did not accept the answer"),
            _ => refused("it answered out of turn"),
        }
    }
}

/// Every notification is one frame.
struct ThermoDecoder;

impl NotificationDecoder for ThermoDecoder {
    fn feed(&mut self, data: &[u8]) -> Vec<ProtocolEvent> {
        let event = match data {
            [COMMAND, opcode::INFO, major, minor, ..] => {
                let info = DeviceInfo { firmware: Some(format!("{major}.{minor}")), raw: data[..4].to_vec() };
                return vec![ProtocolEvent::DeviceInfo(info), ProtocolEvent::Handshake(data.to_vec())];
            }
            [COMMAND, opcode::CHALLENGE | opcode::ANSWER, ..] => ProtocolEvent::Handshake(data.to_vec()),
            [COMMAND, opcode::STATUS, _battery, lid, charging, heat, low_battery, ..] => {
                let flags = [
                    (lid, StatusFlag::CoverOpen),
                    (heat, StatusFlag::Overheated),
                    (low_battery, StatusFlag::LowPower),
                    (charging, StatusFlag::Charging),
                ];
                let flags = flags.into_iter().filter(|(value, _)| **value != 0).map(|(_, flag)| flag).collect();
                ProtocolEvent::Status(StatusReport { raw: data.to_vec(), flags })
            }
            [COMMAND, opcode::PAUSE, ..] => ProtocolEvent::FlowPause,
            [COMMAND, opcode::RESUME, high, low, ..] => ProtocolEvent::ResumeFrom(u16::from_be_bytes([*high, *low])),
            [COMMAND, opcode::PRINTED, high, low, ..] => {
                ProtocolEvent::PacketsPrinted(u16::from_be_bytes([*high, *low]))
            }
            // Echoes of the job, feed and darkness commands.
            [COMMAND, opcode, rest @ ..] => ProtocolEvent::Unhandled { opcode: *opcode, payload: rest.to_vec() },
            [first, rest @ ..] => ProtocolEvent::Unhandled { opcode: *first, payload: rest.to_vec() },
            [] => return Vec::new(),
        };
        vec![event]
    }
}

/// The writes of one page, in the order they are sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThermoJob {
    pub density: Vec<u8>,
    pub start: Vec<u8>,
    /// Numbered packets of 100 bytes, back to back. Each is a write of its own.
    pub packets: Vec<u8>,
    pub end: Vec<u8>,
    /// Extra paper on top of what the printer feeds by itself.
    pub feed: Option<Vec<u8>>,
}

pub struct ThermoDriver {
    params: ThermoParams,
}

impl ThermoDriver {
    /// # Errors
    ///
    /// The message from [`ThermoParams::validate`] when the parameters are inconsistent.
    pub fn new(params: ThermoParams) -> Result<Self, String> {
        params.validate()?;
        Ok(Self { params })
    }

    /// # Errors
    ///
    /// [`ProtocolError::FeedOutOfRange`], [`ProtocolError::UnsupportedDensity`] or
    /// [`ProtocolError::InvalidRaster`]. All checks run before any byte is produced.
    pub fn encode_job(&self, request: &PrintRequest<'_>) -> Result<ThermoJob, ProtocolError> {
        let p = &self.params;
        p.feed.check(request.trailing_feed_mm)?;
        let level = *p
            .density_level
            .get(&request.density)
            .ok_or_else(|| ProtocolError::UnsupportedDensity(request.density.as_str().into()))?;
        let bitmap = request.bitmap;
        check_raster(bitmap, p.width_dots, p.max_height)?;

        let image = bitmap.data();
        let count = image.len().div_ceil(PAYLOAD_BYTES).next_multiple_of(PACKET_MULTIPLE);
        let index = |n: usize| u16::try_from(n).map(u16::to_be_bytes).map_err(|_| ProtocolError::PayloadTooLarge(n));
        let [high, low] = index(count)?;
        let mut packets = Vec::with_capacity(count * PACKET_BYTES);
        for n in 0..count {
            packets.push(PACKET);
            packets.extend_from_slice(&index(n)?);
            let start = image.len().min(n * PAYLOAD_BYTES);
            packets.extend_from_slice(&image[start..image.len().min(start + PAYLOAD_BYTES)]);
            // Blank rows after the image, then the closing zero.
            packets.resize((n + 1) * PACKET_BYTES, 0);
        }
        let fullest = bitmap.rows().map(|row| row.iter().map(|byte| byte.count_ones()).sum()).max().unwrap_or(0u32);
        let fullest = u8::try_from(fullest).unwrap_or(u8::MAX);
        // `validate` keeps every accepted distance within a byte.
        let feed = u8::try_from(request.trailing_feed_mm).unwrap_or(u8::MAX);
        Ok(ThermoJob {
            density: vec![COMMAND, opcode::DENSITY, level],
            start: command(opcode::JOB, &[high, low, 0, 0, fullest]),
            packets,
            end: command(opcode::JOB, &[high, low, 1]),
            feed: (feed > 0).then(|| vec![COMMAND, opcode::FEED, feed, 0, 0]),
        })
    }
}

impl PrinterDriver for ThermoDriver {
    fn protocol_id(&self) -> &'static str {
        PROTOCOL_ID
    }

    fn protocol_version(&self) -> u32 {
        PROTOCOL_VERSION
    }

    fn new_decoder(&self) -> Box<dyn NotificationDecoder> {
        Box::new(ThermoDecoder)
    }

    fn handshake(&self, nonce: [u8; 16]) -> Option<Box<dyn Handshake>> {
        let mut challenge = [0; CHALLENGE_BYTES];
        challenge.copy_from_slice(&nonce[..CHALLENGE_BYTES]);
        Some(Box::new(ThermoHandshake { challenge, id: None }))
    }

    fn flow_control(&self) -> FlowControl {
        FlowControl::PauseResume
    }

    /// Nothing to send: the next report comes by itself.
    fn status_query(&self) -> Option<Vec<Vec<u8>>> {
        Some(Vec::new())
    }

    fn status_timeout(&self) -> Duration {
        Duration::from_millis(self.params.timing.status_timeout_ms)
    }

    /// The handshake already read the firmware version.
    fn diagnostic_queries(&self) -> Vec<DiagnosticQuery> {
        Vec::new()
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
        let job = self.encode_job(request)?;
        let t = &self.params.timing;
        let mut steps = vec![
            PlanStep::RequireReady { timeout: self.status_timeout() },
            PlanStep::SendPrintData { bytes: job.density },
            PlanStep::SendPrintData { bytes: job.start },
            PlanStep::SendPackets { bytes: job.packets, packet_len: PACKET_BYTES },
            PlanStep::SendPrintData { bytes: job.end },
            // The printer feeds paper by itself now. A feed command sent during that replaces the
            // rest of it instead of adding to it.
            PlanStep::Settle(Duration::from_millis(t.settle_ms)),
        ];
        steps.extend(job.feed.map(|bytes| PlanStep::SendPrintData { bytes }));
        steps.push(PlanStep::PollUntilReady {
            interval: Duration::from_millis(t.ready_poll_ms),
            deadline: Duration::from_millis(t.ready_deadline_ms),
            query_timeout: self.status_timeout(),
        });
        Ok(ExchangePlan { steps, completion: CompletionPolicy::StatusConfirmedReady })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::MonoBitmap;

    fn driver() -> ThermoDriver {
        ThermoDriver::new(ThermoParams::reference()).unwrap()
    }

    fn encode(bitmap: &MonoBitmap, density: Density, trailing_feed_mm: u16) -> Result<ThermoJob, ProtocolError> {
        driver().encode_job(&PrintRequest { bitmap, density, trailing_feed_mm })
    }

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
    }

    /// The official app and a real printer, as recorded in mvidner/thermal-printer-ble (MIT).
    #[test]
    fn the_handshake_matches_a_recording_of_the_official_app() {
        let mut nonce = [0; 16];
        nonce[..10].copy_from_slice(&hex("1fab781525fba7222070"));
        let mut handshake = driver().handshake(nonce).unwrap();
        assert_eq!(handshake.start(), hex("5a0100000000000000000000"));
        for (reply, next) in [
            ("5a010003260813008cb30100", Some("5a0a1fab781525fba7222070")),
            ("5a0a60d23e2ea345b9e70493", Some("5a0b4e7de4bde4972ffd9d77")),
            ("5a0b01000000000000000000", None),
        ] {
            assert_eq!(handshake.answer(&hex(reply)), Ok(next.map(hex)), "{reply}");
        }
        assert_eq!(crc16(*b"123456789"), 0x31C3);
    }

    #[test]
    fn a_handshake_that_goes_wrong_is_refused() {
        let info = hex("5a010003260813008cb30100");
        let after_info = |reply: &str| {
            let mut handshake = driver().handshake([7; 16]).unwrap();
            handshake.answer(&info).unwrap();
            handshake.answer(&hex(reply))
        };
        assert_matches!(after_info("5a0b00000000000000000000"), Err(ProtocolError::Handshake(_)));
        assert_matches!(after_info("5a010003260813008cb30100"), Err(ProtocolError::Handshake(_)));
        for first in ["5a0100032608130000a4", "5a010003260813008cb301a4", "5a0a60d23e2ea345b9e70493", "5a01", ""] {
            let mut handshake = driver().handshake([7; 16]).unwrap();
            assert_matches!(handshake.answer(&hex(first)), Err(ProtocolError::Handshake(_)), "{first}");
        }
    }

    #[test]
    fn packets_carry_every_row_once_and_pad_to_an_even_count() {
        for (rows, count) in [(1u32, 2usize), (4, 2), (5, 4), (546, 274)] {
            let bitmap = MonoBitmap::from_fn(384, rows, |x, y| (x + y) % 7 == 0).unwrap();
            let job = encode(&bitmap, Density::Dark, 0).unwrap();
            assert_eq!(job.density, [0x5A, 0x0C, 6]);
            assert_eq!(job.packets.len(), count * PACKET_BYTES, "{rows} rows");
            let mut image = Vec::new();
            for (n, packet) in job.packets.chunks(PACKET_BYTES).enumerate() {
                assert_eq!(
                    (packet[0], packet[1..3].to_vec(), packet[99]),
                    (0x55, (n as u16).to_be_bytes().to_vec(), 0)
                );
                image.extend_from_slice(&packet[3..99]);
            }
            let (printed, blank) = image.split_at(bitmap.data().len());
            assert_eq!(printed, bitmap.data());
            assert!(blank.iter().all(|byte| *byte == 0));
            let [high, low] = (count as u16).to_be_bytes();
            assert_eq!(job.start, [0x5A, 0x04, high, low, 0, 0, 55, 0, 0, 0, 0, 0]);
            assert_eq!(job.end, [0x5A, 0x04, high, low, 1, 0, 0, 0, 0, 0, 0, 0]);
        }
        // The fullest row does not fit its byte.
        let solid = MonoBitmap::from_fn(384, 1, |_, _| true).unwrap();
        assert_eq!(encode(&solid, Density::Normal, 0).unwrap().start[6], 0xFF);
    }

    #[test]
    fn extra_feed_waits_for_the_printers_own() {
        let bitmap = MonoBitmap::new(384, 1).unwrap();
        assert_eq!(encode(&bitmap, Density::Normal, 0).unwrap().feed, None);
        let request = PrintRequest { bitmap: &bitmap, density: Density::Normal, trailing_feed_mm: 12 };
        let steps = driver().plan_job(&request).unwrap().steps;
        let [.., PlanStep::Settle(_), PlanStep::SendPrintData { bytes }, PlanStep::PollUntilReady { .. }] = &steps[..]
        else {
            panic!("{steps:?}")
        };
        assert_eq!(bytes, &[0x5A, 0x03, 12, 0, 0]);
    }

    #[test]
    fn replies_are_told_apart() {
        let mut decoder = driver().new_decoder();
        let mut one = |text: &str| decoder.feed(&hex(text)).pop().unwrap();
        // Recorded while idle and while printing; the eighth byte is the darkness level.
        for ready in ["5a025e000000000303250000", "5a025c000000000603252323"] {
            assert_matches!(one(ready), ProtocolEvent::Status(s) if s.is_ready());
        }
        assert_matches!(one("5a025e010000000303692323"), ProtocolEvent::Status(s) if s.flags == [StatusFlag::CoverOpen]);
        assert_matches!(one("5a025e000001000303252323"), ProtocolEvent::Status(s) if s.flags == [StatusFlag::Overheated]);
        assert_matches!(one("5a0203000000010303252323"), ProtocolEvent::Status(s) if s.flags == [StatusFlag::LowPower]);
        assert_eq!(one("5a0800000000000000000000"), ProtocolEvent::FlowPause);
        assert_eq!(one("5a05005f0100000000000000"), ProtocolEvent::ResumeFrom(0x5F));
        assert_eq!(one("5a0601280100000000000000"), ProtocolEvent::PacketsPrinted(296));
        for noise in ["5a0c06000000000000000000", "5a0401280000ff0000000000", "5a02", "5a05", "68656c6c6f"] {
            assert_matches!(one(noise), ProtocolEvent::Unhandled { .. }, "{noise}");
        }
        let info = decoder.feed(&hex("5a010003260813008cb30100"));
        assert_matches!(&info[0], ProtocolEvent::DeviceInfo(i) if i.firmware.as_deref() == Some("0.3"));
        assert_matches!(&info[1], ProtocolEvent::Handshake(_));
        assert!(decoder.feed(&[]).is_empty());
    }

    #[test]
    fn rejects_what_the_printer_cannot_print() {
        let page = MonoBitmap::new(384, 1).unwrap();
        assert_eq!(encode(&page, Density::Normal, 31), Err(ProtocolError::FeedOutOfRange { min: 0, max: 30 }));
        for (width, height) in [(376, 1), (384, 4001)] {
            let bitmap = MonoBitmap::new(width, height).unwrap();
            assert_matches!(encode(&bitmap, Density::Normal, 0), Err(ProtocolError::InvalidRaster(_)));
        }
        let invalid = |change: fn(&mut ThermoParams)| {
            let mut params = ThermoParams::reference();
            change(&mut params);
            ThermoDriver::new(params).is_err()
        };
        assert!(invalid(|p| p.width_dots = 576));
        assert!(invalid(|p| p.max_height = MAX_ROWS + 1));
        assert!(invalid(|p| _ = p.density_level.insert(Density::Dark, 7)));
        assert!(invalid(|p| p.feed.max_mm = 256));
    }
}
