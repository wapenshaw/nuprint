//! The NuPrint desktop app, drawn with GPUI. It drives the same `AppService` as the CLI, so
//! scanning, printers, rendering, the job queue and diagnostics behave identically. `app` holds
//! the window's state and drives the service, `ui` draws it.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod assets;
mod labels;
mod state;
mod store;
mod theme;
mod ui;
mod update;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, Context, SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use nuprint_core::api::AppEvent;
use nuprint_core::{AppError, AppService, ErrorCode, EventSink, ServiceConfig};
use nuprint_transport::ble::BleTransport;

use app::NuPrint;

/// How long quitting waits for a job that is printing to stop.
const SHUTDOWN_WAIT: Duration = Duration::from_secs(12);

/// How many copies of NuPrint can run at once, each with its own data folder and queue.
const MAX_WINDOWS: u32 = 8;

/// The identifier installers register NuPrint under, which also names its data folder.
const IDENTIFIER: &str = "com.nuprint.desktop";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Runtime::new()?;
    let _enter = runtime.enter();
    let rt = runtime.handle().clone();

    let (tx, mut events) = futures::channel::mpsc::unbounded::<AppEvent>();
    let sink: Arc<dyn EventSink> = Arc::new(move |event: AppEvent| {
        let _ = tx.unbounded_send(event);
    });
    let (started, window_number) = start_service(data_dir(), &sink);

    gpui_kit::application().with_assets(assets::Assets).run(move |cx: &mut App| {
        gpui_kit::init(cx);
        ui::bind_keys(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let title: SharedString =
            if window_number > 1 { format!("NuPrint ({window_number})").into() } else { "NuPrint".into() };
        let options = window_options(title, cx);
        match started {
            Ok((service, data_dir)) => {
                // Stop the queue before the process ends, so a job that is printing is cancelled
                // cleanly and the data folder is released.
                cx.on_app_quit({
                    let service = service.clone();
                    let rt = rt.clone();
                    move |_| {
                        rt.block_on(service.shutdown(SHUTDOWN_WAIT));
                        async {}
                    }
                })
                .detach();
                gpui_kit::open_window(options, cx, move |window, cx| {
                    let view = cx.new(|cx| NuPrint::new(service, rt, data_dir, window, cx));
                    // Service events arrive on any thread; fold them in on the UI thread.
                    let weak = view.downgrade();
                    window
                        .spawn(cx, async move |cx| {
                            while let Some(event) = events.next().await {
                                if weak.update_in(cx, |this, window, cx| this.on_event(event, window, cx)).is_err() {
                                    break;
                                }
                            }
                        })
                        .detach();
                    view
                })
                .detach();
            }
            Err(e) => {
                let message: SharedString = format!("NuPrint could not start: {}", e.message).into();
                theme::apply(theme::Palette::new(false, theme::DEFAULT_ACCENT), cx);
                gpui_kit::open_window(options, cx, move |_, cx| cx.new(|_| StartError(message))).detach();
            }
        }
    });
    Ok(())
}

/// Start the service on `base`. One NuPrint owns a data folder and its queue, so a further copy
/// (for example for a second printer) takes `window-2`, `window-3` and so on, with printers of its
/// own. Returns the service with its folder, and the copy's number.
fn start_service(base: PathBuf, sink: &Arc<dyn EventSink>) -> (Result<(AppService, PathBuf), AppError>, u32) {
    let pdfium_dirs = nuprint_render::pdfium_search_dirs(bundled_pdfium_dir().as_slice());
    let mut number = 1;
    loop {
        let data_dir = if number == 1 { base.clone() } else { base.join(format!("window-{number}")) };
        let config = ServiceConfig {
            data_dir: Some(data_dir.clone()),
            pdfium_dirs: pdfium_dirs.clone(),
            version: env!("CARGO_PKG_VERSION").into(),
        };
        match AppService::start(config, Arc::new(BleTransport::new()), sink.clone()) {
            Err(e) if e.code == ErrorCode::DataDirInUse && number < MAX_WINDOWS => number += 1,
            started => return (started.map(|service| (service, data_dir)), number),
        }
    }
}

fn window_options(title: SharedString, cx: &mut App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(1280.), px(800.)), cx))),
        window_min_size: Some(size(px(900.), px(600.))),
        titlebar: Some(TitlebarOptions { title: Some(title), ..Default::default() }),
        app_id: Some(IDENTIFIER.into()),
        ..Default::default()
    }
}

/// The window shown when the service could not start, such as when the data folder is unusable.
struct StartError(SharedString);

impl Render for StartError {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *theme::palette(cx);
        div().size_full().flex().items_center().px(px(40.)).bg(p.bg).text_color(p.bad_ink).child(self.0.clone())
    }
}

/// Where the installers put PDFium (see `[package.metadata.packager]` in Cargo.toml): beside the
/// executable on Windows, in the app bundle's `Resources` on macOS and under
/// `/usr/lib/nuprint-desktop` in the Linux packages.
fn bundled_pdfium_dir() -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let resources = if cfg!(target_os = "macos") {
        exe_dir.join("../Resources")
    } else if cfg!(target_os = "windows") {
        exe_dir
    } else {
        exe_dir.join("../lib").join(env!("CARGO_BIN_NAME"))
    };
    Some(resources.join("pdfium"))
}

/// NuPrint's data folder: `NUPRINT_DATA` when set, a Store copy's package folder, otherwise the
/// per-user application data folder named after [`IDENTIFIER`].
fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("NUPRINT_DATA") {
        return PathBuf::from(dir);
    }
    if let Some(dir) = store::data_dir() {
        return dir;
    }
    let var = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(windows) {
        var("APPDATA")
    } else if cfg!(target_os = "macos") {
        var("HOME").map(|home| home.join("Library/Application Support"))
    } else {
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|home| home.join(".local/share")))
    };
    base.unwrap_or_else(std::env::temp_dir).join(IDENTIFIER)
}
