//! The NuPrint desktop app, drawn with GPUI. It drives the same `AppService` as the CLI, so
//! scanning, printers, rendering, the job queue and diagnostics behave identically. `app` holds
//! the window's state and drives the service, `ui` draws it.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod assets;
mod labels;
mod platform;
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
    App, Bounds, Context, Pixels, SharedString, TitlebarOptions, Window, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, div, point, px, size,
};
use nuprint_core::api::AppEvent;
use nuprint_core::{AppError, AppService, ErrorCode, EventSink, ServiceConfig};
use nuprint_transport::ble::BleTransport;

use app::NuPrint;
use state::SavedWindow;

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
        match started {
            Ok((service, data_dir)) => {
                let prefs = state::Prefs::load(&data_dir);
                let options = window_options(title, prefs.window, cx);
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
                    let view = cx.new(|cx| NuPrint::new(service, rt, data_dir, prefs, window, cx));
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
                // The system title bar and background: this window draws no chrome of its own.
                let options = WindowOptions {
                    titlebar: Some(TitlebarOptions { title: Some(title.clone()), ..Default::default() }),
                    app_owns_titlebar_drag: false,
                    window_background: WindowBackgroundAppearance::Opaque,
                    ..window_options(title, None, cx)
                };
                gpui_kit::open_window(options, cx, move |_, cx| cx.new(|_| StartError(message))).detach();
            }
        }
    });
    Ok(())
}

/// The version shown in the app and in diagnostics, such as `1.6.0`, or `1.6.0+test.12` for a test
/// build from the release workflow. The updater compares the plain version, so a test build is
/// only offered a release newer than the one it was built from.
fn app_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    match option_env!("NUPRINT_TEST_BUILD") {
        Some(number) if !number.is_empty() => format!("{version}+test.{number}"),
        _ => version.to_owned(),
    }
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
            version: app_version(),
        };
        match AppService::start(config, Arc::new(BleTransport::new()), sink.clone()) {
            Err(e) if e.code == ErrorCode::DataDirInUse && number < MAX_WINDOWS => number += 1,
            started => return (started.map(|service| (service, data_dir)), number),
        }
    }
}

/// The window draws its own title bar (`ui::chrome`) over the system backdrop, and opens where it
/// last closed if that place is still on a display.
fn window_options(title: SharedString, saved: Option<SavedWindow>, cx: &mut App) -> WindowOptions {
    let min_size = size(px(900.), px(600.));
    // 1600 × 1250 screen pixels at 125 % scaling: the Settings page fits without scrolling. A
    // smaller display gets 90 % of its size.
    let default_size =
        cx.primary_display().map(|display| display.bounds().size).map_or(size(px(1280.), px(1000.)), |screen| {
            size(px(1280.).min(screen.width * 0.9), px(1000.).min(screen.height * 0.9))
        });
    let on_screen = |bounds: Bounds<Pixels>| {
        cx.displays().iter().any(|display| {
            let visible = display.bounds().intersect(&bounds);
            visible.size.width >= px(120.) && visible.size.height >= px(48.)
        })
    };
    let window_bounds = saved
        .map(|w| {
            let bounds = Bounds::new(
                point(px(w.x), px(w.y)),
                size(px(w.width).max(min_size.width), px(w.height).max(min_size.height)),
            );
            (bounds, w.maximized)
        })
        .filter(|(bounds, _)| on_screen(*bounds))
        .map(
            |(bounds, maximized)| {
                if maximized { WindowBounds::Maximized(bounds) } else { WindowBounds::Windowed(bounds) }
            },
        )
        .unwrap_or_else(|| WindowBounds::Windowed(Bounds::centered(None, default_size, cx)));
    WindowOptions {
        window_bounds: Some(window_bounds),
        window_min_size: Some(min_size),
        titlebar: Some(TitlebarOptions {
            title: Some(title),
            appears_transparent: true,
            // Centred in the 48-unit title row; the 14 px buttons keep the system's size.
            traffic_light_position: Some(point(px(16.), (theme::dp(48.) - px(14.)) / 2.)),
        }),
        // The title row moves the window itself on macOS, as gpui-component's title bar does, so
        // AppKit neither double-handles a double click nor delays clicks on the row.
        app_owns_titlebar_drag: cfg!(target_os = "macos"),
        window_background: platform::backdrop(),
        app_id: Some(IDENTIFIER.into()),
        ..Default::default()
    }
}

/// The window shown when the service could not start, such as when the data folder is unusable.
struct StartError(SharedString);

impl Render for StartError {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *theme::palette(cx);
        div()
            .size_full()
            .flex()
            .items_center()
            .px(px(40.))
            .bg(p.window_solid)
            .text_color(p.bad_ink)
            .child(self.0.clone())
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
