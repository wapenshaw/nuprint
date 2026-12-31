//! Job flows against simulated LuckPrinter models, which print nothing unless they were woken and
//! drop the connection when raster data outruns its credits or a write is too large. As on
//! hardware, they grant four credits on connection and one for every write they receive.
//! Offline: no Bluetooth, no paper.

use std::sync::Mutex;

use super::*;

/// How a printer model behaves on the wire.
struct Model {
    profile: &'static str,
    name: &'static str,
    /// Bytes per write, announced on connection.
    packet_limit: u8,
    /// Rows a single raster command may carry.
    band_rows: std::ops::RangeInclusive<u16>,
    /// Whether it answers queries only between enable and stop.
    queries_need_wake: bool,
    identity: [&'static [u8]; 2],
    end_reply: &'static [u8],
}

const POCKET: Model = Model {
    profile: "pocket-5890-luckprinter-384",
    name: "Mini Pocket Printer_BLE",
    packet_limit: 100,
    band_rows: 1..=24,
    queries_need_wake: true,
    identity: [b"A2Y", b"V1.06LY"],
    end_reply: &[0xAA, 0x0D, 0x0A],
};

/// Leaves a blank stripe between two raster commands, so a page has to be a single one.
const S1: Model = Model {
    profile: "luck-jingle-s1-luckprinter-384",
    name: "PPS1_1A2B_BLE",
    packet_limit: 200,
    band_rows: 25..=u16::MAX,
    queries_need_wake: false,
    identity: [b"S1_LYiN48D_GY", b"V3.0.3"],
    end_reply: &[0xAA],
};

const ENABLE: [u8; 4] = [0x10, 0xFF, 0xF1, 0x03];
/// Commands sent before the first grant arrives are not counted as using a credit, so the app can
/// be ahead by one exchange's four commands.
const HEADROOM: i32 = 4;

#[derive(Default)]
struct Paper {
    rows: Vec<u8>,
    feed_dots: u32,
}

#[derive(Clone, Default)]
struct LuckSim {
    status: u8,
    /// Grant no more credits from this raster write on.
    credits_end_after: Option<usize>,
    paper: Arc<Mutex<Paper>>,
}

fn endpoint(characteristic: u16) -> Endpoint {
    Endpoint { service: short_uuid(0xFF00), characteristic: short_uuid(characteristic) }
}

fn device(model: &'static Model, sim: LuckSim) -> MockDevice {
    let write = CharProps { write_without_response: true, ..Default::default() };
    let notify = CharProps { notify: true, ..Default::default() };
    let info = |id, properties| CharacteristicInfo { uuid: short_uuid(id), properties };
    MockDevice {
        advertisement: Advertisement {
            backend_id: "id-pocket".into(),
            local_name: Some(model.name.into()),
            address: None,
            rssi: Some(-50),
            services: vec![],
            manufacturer_ids: vec![],
        },
        services: vec![ServiceInfo {
            uuid: short_uuid(0xFF00),
            characteristics: vec![info(0xFF02, write), info(0xFF01, notify), info(0xFF03, notify)],
        }],
        max_write: 244,
        hook: Arc::new(move || {
            let sim = sim.clone();
            let (mut connected, mut enabled, mut awake) = (false, false, false);
            let (mut credits, mut raster_writes, mut raster_left) = (4, 0usize, 0usize);
            let hook: WriteHook = Box::new(move |target, data| {
                assert_eq!(target, endpoint(0xFF02));
                let reply = |data: &[u8]| Notification { endpoint: endpoint(0xFF01), data: data.to_vec() };
                let grant = |n: u8| Notification { endpoint: endpoint(0xFF03), data: vec![0x01, n] };
                let mut out = Vec::new();
                if !connected {
                    connected = true;
                    out.push(grant(4));
                    let limit = vec![0x02, model.packet_limit, 0x00];
                    out.push(Notification { endpoint: endpoint(0xFF03), data: limit });
                }
                if data.len() > usize::from(model.packet_limit) {
                    return Err(TransportError::Backend("written past the packet limit".into()));
                }
                let raster = raster_left > 0 || data.starts_with(&[0x1D, 0x76]);
                raster_writes += usize::from(raster);
                credits -= 1;
                if raster && credits < -HEADROOM {
                    return Err(TransportError::Backend("written without a credit".into()));
                }
                // A credit can arrive between a query and its reply.
                if sim.credits_end_after.is_none_or(|end| raster_writes < end) {
                    credits += 1;
                    out.push(grant(1));
                }
                if data == ENABLE {
                    enabled = true;
                    return Ok(out);
                }
                if data == [0; 12] && raster_left == 0 {
                    awake = enabled;
                    return Ok(out);
                }
                let query = data.starts_with(&[0x10, 0xFF]) && [0x20, 0x40, 0x50].contains(&data[2]);
                if !awake && (model.queries_need_wake || !query) {
                    return Ok(out);
                }
                let mut paper = sim.paper.lock().unwrap();
                let mut rest = data;
                while !rest.is_empty() {
                    if raster_left > 0 {
                        let (dots, after) = rest.split_at(raster_left.min(rest.len()));
                        paper.rows.extend_from_slice(dots);
                        raster_left -= dots.len();
                        rest = after;
                        continue;
                    }
                    let used = match rest {
                        [0x1D, 0x76, 0x30, 0, 48, 0, low, high, ..] => {
                            let rows = u16::from_le_bytes([*low, *high]);
                            assert!(model.band_rows.contains(&rows), "{rows} rows in one raster command");
                            raster_left = usize::from(rows) * 48;
                            8
                        }
                        [0x10, 0xFF, 0xF1, 0x45, ..] => {
                            (enabled, awake) = (false, false);
                            out.push(reply(model.end_reply));
                            4
                        }
                        [0x10, 0xFF, 0x20, which @ (0xF0 | 0xF1), ..] => {
                            out.push(reply(model.identity[usize::from(which - 0xF0)]));
                            4
                        }
                        [0x10, 0xFF, 0x50, 0xF1, ..] => {
                            out.push(reply(&[0x00, 0x62]));
                            4
                        }
                        [0x10, 0xFF, 0x40, ..] => {
                            out.push(reply(&[sim.status]));
                            3
                        }
                        [0x10, 0xFF, 0x10, 0x00, 1, ..] => {
                            out.push(reply(b"OK"));
                            5
                        }
                        [0x1B, 0x4A, dots, ..] => {
                            paper.feed_dots += u32::from(*dots);
                            3
                        }
                        other => panic!("unknown command {other:02X?}"),
                    };
                    rest = &rest[used..];
                }
                Ok(out)
            });
            hook
        }),
    }
}

async fn save(h: &Harness, model: &Model) -> SavedPrinter {
    let found = h.service.find_first_supported(Duration::from_secs(5)).await.unwrap();
    assert_eq!(found.candidates[0].profile_id, model.profile);
    let request = |acknowledge_experimental| SavePrinterRequest {
        discovery_id: found.discovery_id.clone(),
        profile_id: model.profile.into(),
        acknowledge_experimental,
    };
    assert_eq!(h.service.save_printer(request(false)).unwrap_err().code, ErrorCode::ExperimentalNotAcknowledged);
    h.service.save_printer(request(true)).unwrap()
}

async fn preview(h: &Harness, model: &Model) -> PreviewResult {
    let text = TextSpec { text: "Hello pocket printer\nsecond line\nthird line".into(), ..TextSpec::default() };
    let request = PreviewRequest { generation: 1, profile_id: model.profile.into(), source: SourceSpec::Text(text) };
    h.service.render_preview(request).await.unwrap()
}

#[tokio::test(start_paused = true)]
async fn prints_every_copy_the_way_each_model_takes_it() {
    for model in [&POCKET, &S1] {
        prints_every_copy(model).await;
    }
}

async fn prints_every_copy(model: &'static Model) {
    let sim = LuckSim::default();
    let mut h = start(vec![device(model, sim.clone())], None);
    let printer = save(&h, model).await;
    assert_eq!(printer.settings.feed_mm, 10);
    let preview = preview(&h, model).await;
    let bitmap = h.service.preview_bitmap(&preview.snapshot_id).unwrap();
    assert!(bitmap.height() > 24, "more than one band");
    let job = h
        .service
        .enqueue(EnqueueRequest {
            snapshot_id: preview.snapshot_id.clone(),
            printer_id: printer.id.clone(),
            copies: 2,
            density: D::Normal,
            feed_mm: 10,
            idempotency_key: "k1".into(),
            title: "Note".into(),
        })
        .unwrap();

    // Every command is a step of its own, but progress runs once through the whole job.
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
    assert!(progress.is_sorted(), "{progress:?}");
    assert_eq!(progress.last(), Some(&(done.bytes_total, done.bytes_total)));

    let paper = sim.paper.lock().unwrap();
    assert_eq!(paper.rows, [bitmap.data(), bitmap.data()].concat());
    assert_eq!(paper.feed_dots, 80, "only the last copy feeds");
}

#[tokio::test(start_paused = true)]
async fn an_empty_or_open_printer_gets_no_print_data() {
    for (status, code) in [(0x04, ErrorCode::PaperOut), (0x02, ErrorCode::CoverOpen)] {
        let sim = LuckSim { status, ..LuckSim::default() };
        let mut h = start(vec![device(&POCKET, sim.clone())], None);
        let printer = save(&h, &POCKET).await;
        let preview = preview(&h, &POCKET).await;
        let done = h.wait_terminal(&h.enqueue(&preview, &printer, "k", 10).id).await;
        assert_eq!(done.state, JobState::Failed);
        assert_eq!(done.error.unwrap().code, code);
        assert_eq!(done.bytes_sent, 0);
        assert!(sim.paper.lock().unwrap().rows.is_empty());
    }
}

#[tokio::test(start_paused = true)]
async fn a_printer_that_stops_granting_credits_leaves_an_uncertain_job() {
    let sim = LuckSim { credits_end_after: Some(3), ..LuckSim::default() };
    let mut h = start(vec![device(&POCKET, sim.clone())], None);
    let printer = save(&h, &POCKET).await;
    let preview = preview(&h, &POCKET).await;
    let done = h.wait_terminal(&h.enqueue(&preview, &printer, "k", 10).id).await;
    assert_eq!(done.state, JobState::Uncertain);
    assert_eq!(done.error.unwrap().code, ErrorCode::BufferTimeout);
    assert!(done.bytes_sent > 0 && done.bytes_sent < done.bytes_total);
    let log = h.transport.log();
    assert_eq!((log.connects, log.disconnects), (1, 1), "not retried, and disconnected");
}

#[tokio::test(start_paused = true)]
async fn a_connection_check_reads_who_the_printer_is_without_printing() {
    for (model, firmware) in [(&POCKET, "A2Y V1.06LY"), (&S1, "S1_LYiN48D_GY V3.0.3")] {
        let sim = LuckSim::default();
        let h = start(vec![device(model, sim.clone())], None);
        let printer = save(&h, model).await;
        let check = h.service.check_printer(&printer.id).await.unwrap();
        assert!(check.ready);
        assert_eq!(check.raw_status_hex, "00");
        assert_eq!(check.firmware.as_deref(), Some(firmware));
        let paper = sim.paper.lock().unwrap();
        assert!(paper.rows.is_empty() && paper.feed_dots == 0);
    }
}
