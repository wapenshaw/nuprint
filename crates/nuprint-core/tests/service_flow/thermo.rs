//! Job flows against a simulated `Thermo Printer`. As on hardware it takes nothing before the
//! handshake, reports its status by itself every two seconds, buffers about 60 packets, drops what
//! comes while the buffer is full and then asks for the first packet it dropped.
//! Offline: no Bluetooth, no paper.

use std::collections::VecDeque;
use std::sync::Mutex;

use super::*;

const PROFILE: &str = "tronic-558978-thermo-384";
const BUFFER_PACKETS: usize = 60;
const PACKETS_PER_SECOND: u64 = 40;
/// The ID in the info reply, which is also the printer's Bluetooth address.
const ID: [u8; 6] = [0x26, 0x08, 0x13, 0x00, 0x8C, 0xB3];
const ID_HEX: &str = "260813008cb3";

/// What goes wrong, if anything.
#[derive(Clone, Copy, PartialEq)]
enum Trouble {
    None,
    LidOpen,
    /// The lid opens once this many packets are printed.
    LidOpensAfter(usize),
    RefusesHandshake,
    /// Pauses at the first full buffer and never continues.
    StopsWhenFull,
    /// Reports the page printed after this many packets.
    EndsAfter(usize),
    /// Pauses on the last packet of each page and never asks to continue, as nothing is left.
    EndsPaused,
}

#[derive(Default)]
struct Printer {
    challenge: Vec<u8>,
    authenticated: bool,
    /// Packets in the running job, and the next one it takes.
    expected: usize,
    wanted: usize,
    paused: bool,
    pauses: usize,
    dropped: usize,
    buffer: VecDeque<Vec<u8>>,
    printed: usize,
    lid_open: bool,
    level: u8,
    /// The rows of each finished page.
    pages: Vec<Vec<u8>>,
    rows: Vec<u8>,
    feeds: Vec<u8>,
}

/// CRC-16/XMODEM, one bit at a time, written apart from the driver's.
fn crc(data: &[u8]) -> u16 {
    let mut crc = 0u32;
    for bit in data.iter().flat_map(|byte| (0..8).rev().map(move |i| byte >> i & 1)).chain([0; 16]) {
        crc = crc << 1 | u32::from(bit);
        if crc & 0x1_0000 != 0 {
            crc ^= 0x1_1021;
        }
    }
    crc as u16
}

fn proof(challenge: &[u8]) -> Vec<[u8; 2]> {
    challenge.iter().map(|byte| crc(&[&[*byte][..], &ID].concat()).to_be_bytes()).collect()
}

fn frame(bytes: &[u8]) -> Notification {
    let mut data = bytes.to_vec();
    data.resize(12, 0);
    Notification { endpoint: Endpoint { service: short_uuid(0xFFE6), characteristic: short_uuid(0xFFE2) }, data }
}

impl Printer {
    fn receive(&mut self, data: &[u8], trouble: Trouble) -> Vec<Notification> {
        match data {
            [0x5A, 0x01, ..] => return vec![frame(&[&[0x5A, 0x01, 0, 3][..], &ID, &[1, 0]].concat())],
            [0x5A, 0x0A, challenge @ ..] => {
                self.challenge = challenge.to_vec();
                let low: Vec<u8> = proof(challenge).iter().map(|[_, low]| *low).collect();
                return vec![frame(&[&[0x5A, 0x0A][..], &low].concat())];
            }
            [0x5A, 0x0B, answer @ ..] => {
                let high: Vec<u8> = proof(&self.challenge).iter().map(|[high, _]| *high).collect();
                self.authenticated = answer == high && trouble != Trouble::RefusesHandshake;
                return vec![frame(&[0x5A, 0x0B, u8::from(self.authenticated)])];
            }
            _ => assert!(self.authenticated, "{data:02X?} before the handshake"),
        }
        match data {
            [0x5A, 0x0C, level] => {
                self.level = *level;
                vec![frame(data)]
            }
            [0x5A, 0x03, mm, 0, 0] => {
                self.feeds.push(*mm);
                vec![frame(data)]
            }
            [0x5A, 0x04, high, low, 0, 0, _, ..] => {
                self.expected = usize::from(u16::from_be_bytes([*high, *low]));
                (self.wanted, self.printed, self.paused) = (0, 0, false);
                self.rows.clear();
                vec![frame(data)]
            }
            [0x5A, 0x04, _, _, 1, ..] => vec![frame(data)],
            [0x55, high, low, rows @ .., 0] => {
                assert_eq!(rows.len(), 96, "whole packets only");
                let index = usize::from(u16::from_be_bytes([*high, *low]));
                if self.paused {
                    self.dropped += 1;
                    return vec![];
                }
                assert_eq!(index, self.wanted, "packets in order");
                self.buffer.push_back(rows.to_vec());
                self.wanted += 1;
                let ends_paused = trouble == Trouble::EndsPaused && self.wanted == self.expected;
                if self.buffer.len() < BUFFER_PACKETS && !ends_paused {
                    return vec![];
                }
                self.paused = true;
                self.pauses += 1;
                vec![frame(&[0x5A, 0x08])]
            }
            other => panic!("unknown write {other:02X?}"),
        }
    }

    /// Print one packet, if there is one.
    fn print(&mut self, trouble: Trouble) -> Option<Notification> {
        if self.lid_open || (self.paused && trouble == Trouble::StopsWhenFull) {
            return None;
        }
        self.rows.extend(self.buffer.pop_front()?);
        self.printed += 1;
        if trouble == Trouble::LidOpensAfter(self.printed) {
            self.lid_open = true;
        }
        if self.printed == self.expected || trouble == Trouble::EndsAfter(self.printed) {
            self.pages.push(std::mem::take(&mut self.rows));
            let [high, low] = (self.expected as u16).to_be_bytes();
            return Some(frame(&[0x5A, 0x06, high, low, 1]));
        }
        let nothing_left = trouble == Trouble::EndsPaused && self.wanted == self.expected;
        if self.paused && self.buffer.len() < BUFFER_PACKETS / 2 && !nothing_left {
            self.paused = false;
            let [high, low] = (self.wanted as u16).to_be_bytes();
            return Some(frame(&[0x5A, 0x05, high, low, 1]));
        }
        None
    }

    fn status(&self) -> Notification {
        frame(&[0x5A, 0x02, 94, u8::from(self.lid_open), 0, 0, 0, self.level, 3, 0x25, 0x23, 0x23])
    }
}

fn switch_on(trouble: Trouble, max_write: usize) -> (Harness, Arc<Mutex<Printer>>) {
    let printer = Printer { lid_open: trouble == Trouble::LidOpen, level: 3, ..Printer::default() };
    let printer = Arc::new(Mutex::new(printer));
    let info = |id, properties| CharacteristicInfo { uuid: short_uuid(id), properties };
    let write = CharProps { read: true, write_without_response: true, ..CharProps::default() };
    let device = MockDevice {
        advertisement: Advertisement {
            backend_id: "id-thermo".into(),
            local_name: Some("Thermo Printer".into()),
            address: None,
            rssi: Some(-50),
            services: vec![],
            manufacturer_ids: vec![],
        },
        services: vec![ServiceInfo {
            uuid: short_uuid(0xFFE6),
            characteristics: vec![
                info(0xFFE1, write),
                info(0xFFE2, CharProps { notify: true, ..CharProps::default() }),
            ],
        }],
        max_write,
        hook: Arc::new({
            let printer = printer.clone();
            move || {
                let printer = printer.clone();
                // Every connection starts over.
                printer.lock().unwrap().authenticated = false;
                let hook: WriteHook = Box::new(move |_, data| Ok(printer.lock().unwrap().receive(data, trouble)));
                hook
            }
        }),
    };
    let h = start(vec![device], None);
    tokio::spawn({
        let (printer, transport) = (printer.clone(), h.transport.clone());
        async move {
            let mut tick = tokio::time::interval(Duration::from_millis(1000 / PACKETS_PER_SECOND));
            let mut n = 0u64;
            loop {
                tick.tick().await;
                n += 1;
                let mut out = Vec::new();
                {
                    let mut printer = printer.lock().unwrap();
                    out.extend(printer.print(trouble));
                    if n.is_multiple_of(2 * PACKETS_PER_SECOND) {
                        out.push(printer.status());
                    }
                }
                for notification in out {
                    transport.inject(notification).await;
                }
            }
        }
    });
    (h, printer)
}

async fn save(h: &Harness) -> SavedPrinter {
    let found = h.service.find_first_supported(Duration::from_secs(5)).await.unwrap();
    assert_eq!(found.candidates[0].profile_id, PROFILE);
    let request = SavePrinterRequest {
        discovery_id: found.discovery_id,
        profile_id: PROFILE.into(),
        acknowledge_experimental: true,
    };
    h.service.save_printer(request).unwrap()
}

/// A page several times as long as the printer's buffer.
async fn long_page(h: &Harness) -> (PreviewResult, MonoBitmap) {
    let text = (1..=25).map(|n| format!("line {n}\n")).collect::<String>();
    let source = SourceSpec::Text(TextSpec { text, ..TextSpec::default() });
    let request = PreviewRequest { generation: 1, profile_id: PROFILE.into(), source };
    let preview = h.service.render_preview(request).await.unwrap();
    let bitmap = h.service.preview_bitmap(&preview.snapshot_id).unwrap();
    assert!(bitmap.height() as usize > 6 * BUFFER_PACKETS, "{} rows", bitmap.height());
    (preview, MonoBitmap::from_packed(bitmap.width(), bitmap.height(), bitmap.data().to_vec()).unwrap())
}

async fn print_long_page(trouble: Trouble) -> (JobSummary, Arc<Mutex<Printer>>, Harness) {
    let (mut h, printer) = switch_on(trouble, 244);
    let saved = save(&h).await;
    let (preview, _) = long_page(&h).await;
    let done = h.wait_terminal(&h.enqueue(&preview, &saved, "k", 0).id).await;
    (done, printer, h)
}

#[tokio::test(start_paused = true)]
async fn prints_every_row_once_although_the_printer_drops_packets() {
    let (mut h, printer) = switch_on(Trouble::None, 244);
    let saved = save(&h).await;
    assert_eq!(saved.settings.feed_mm, 0);
    let (preview, bitmap) = long_page(&h).await;
    let job = h
        .service
        .enqueue(EnqueueRequest {
            snapshot_id: preview.snapshot_id.clone(),
            printer_id: saved.id.clone(),
            copies: 2,
            density: D::Dark,
            feed_mm: 7,
            idempotency_key: "k1".into(),
            title: "Note".into(),
        })
        .unwrap();
    let mut progress = Vec::new();
    let done = loop {
        match h.events.recv().await.unwrap() {
            AppEvent::JobProgress { bytes_sent, bytes_total, .. } => progress.push((bytes_sent, bytes_total)),
            AppEvent::JobChanged { job: changed, .. } if changed.id == job.id && changed.state.is_terminal() => {
                break changed;
            }
            _ => {}
        }
    };
    assert_eq!(done.state, JobState::Completed, "{:?}", done.error);
    assert_eq!(done.bytes_sent, done.bytes_total);
    assert!(progress.is_sorted(), "sending again does not move progress back: {progress:?}");

    let printer = printer.lock().unwrap();
    assert!(printer.pauses >= 4 && printer.dropped > 0, "{} pauses, {} dropped", printer.pauses, printer.dropped);
    assert_eq!(printer.pages.len(), 2);
    for page in &printer.pages {
        let (rows, blank) = page.split_at(bitmap.data().len());
        assert_eq!(rows, bitmap.data());
        assert!(blank.len() < 4 * 48 && blank.iter().all(|byte| *byte == 0));
    }
    assert_eq!(printer.level, 6);
    assert_eq!(printer.feeds, [7], "only the last copy feeds");
}

#[tokio::test(start_paused = true)]
async fn a_pause_at_the_end_of_a_page_does_not_spoil_the_job() {
    let (done, printer, _h) = print_long_page(Trouble::EndsPaused).await;
    assert_eq!(done.state, JobState::Completed, "{:?}", done.error);
    let printer = printer.lock().unwrap();
    assert!(printer.paused, "the printer never asked to continue");
    assert_eq!(printer.pages.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn an_open_lid_stops_a_job_before_or_during_printing() {
    let (done, printer, _h) = print_long_page(Trouble::LidOpen).await;
    assert_eq!((done.state, done.bytes_sent), (JobState::Failed, 0));
    assert_eq!(done.error.unwrap().code, ErrorCode::CoverOpen);
    assert!(printer.lock().unwrap().pages.is_empty());

    let (done, printer, h) = print_long_page(Trouble::LidOpensAfter(20)).await;
    assert_eq!(done.state, JobState::Uncertain);
    assert_eq!(done.error.unwrap().code, ErrorCode::CoverOpen);
    assert_eq!(printer.lock().unwrap().printed, 20);
    assert_eq!((h.transport.log().connects, h.transport.log().disconnects), (1, 1), "not retried, and disconnected");
}

#[tokio::test(start_paused = true)]
async fn a_printer_that_stops_or_ends_early_leaves_an_uncertain_job() {
    for (trouble, code) in
        [(Trouble::StopsWhenFull, ErrorCode::BufferTimeout), (Trouble::EndsAfter(10), ErrorCode::OutcomeUncertain)]
    {
        let (done, _, h) = print_long_page(trouble).await;
        assert_eq!(done.state, JobState::Uncertain);
        assert_eq!(done.error.unwrap().code, code);
        assert!(done.bytes_sent > 0 && done.bytes_sent < done.bytes_total);
        assert_eq!((h.transport.log().connects, h.transport.log().disconnects), (1, 1));
    }
}

#[tokio::test(start_paused = true)]
async fn nothing_is_printed_when_the_printer_refuses_or_the_link_is_too_narrow() {
    for (trouble, max_write, code) in
        [(Trouble::RefusesHandshake, 244, ErrorCode::ServiceMismatch), (Trouble::None, 20, ErrorCode::ConnectionFailed)]
    {
        let (mut h, printer) = switch_on(trouble, max_write);
        let saved = save(&h).await;
        let (preview, _) = long_page(&h).await;
        let done = h.wait_terminal(&h.enqueue(&preview, &saved, "k", 0).id).await;
        assert_eq!((done.state, done.bytes_sent), (JobState::Failed, 0), "{:?}", done.error);
        assert_eq!(done.error.unwrap().code, code);
        assert!(!done.partial_output_possible);
        assert_eq!(printer.lock().unwrap().expected, 0, "no job was started");
        let log = h.transport.log();
        assert_eq!(log.connects, log.disconnects);
    }
}

#[tokio::test(start_paused = true)]
async fn a_connection_check_prints_nothing_and_keeps_the_printers_address_private() {
    let (h, printer) = switch_on(Trouble::None, 244);
    let saved = save(&h).await;
    let check = h.service.check_printer(&saved.id).await.unwrap();
    assert!(check.ready);
    assert_eq!(check.firmware.as_deref(), Some("0.3"));
    assert_eq!(printer.lock().unwrap().expected, 0);
    let report = serde_json::to_string(&h.service.diagnostics_report(true).await.unwrap()).unwrap();
    assert!(report.contains("5a01… (handshake)"), "{report}");
    assert!(!report.contains(ID_HEX), "{report}");
}
