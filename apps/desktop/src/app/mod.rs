//! The window's one view: every screen's state, the service it drives, and the glue that runs
//! service calls off the UI thread and folds their results and the service's events back in.

mod printers;
mod queue;
mod settings;
mod source;

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::component::IndexPath;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::Button;
use gpui_kit::component::command::CommandState;
use gpui_kit::component::input::{InputEvent, InputState, TextareaState};
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::component::resizable::ResizableState;
use gpui_kit::component::select::{SelectEvent, SelectState};
use gpui_kit::component::slider::{SliderEvent, SliderState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, Image, ImageFormat, Pixels, Point, RenderImage, ScrollHandle,
    SharedString, Subscription, Window, WindowBounds,
};
use nuprint_core::api::*;
use nuprint_core::{AppError, AppService, ErrorCode};
use nuprint_protocol::MonoBitmap;

use crate::assets::ICON_CHOICES;
use crate::state::*;
use crate::theme::{self, Mode, Palette, Tone};

pub(crate) use printers::inspection_text;
pub(crate) use source::SIZE_PRESETS;

const DEFAULT_TEXT: &str = "Hello from NuPrint!\n\nYour printer is ready.";

/// A rendered preview, ready to draw.
pub(crate) struct Preview {
    pub(crate) result: PreviewResult,
    pub(crate) image: Arc<RenderImage>,
    pub(crate) dots_per_mm: f32,
}

/// The update the last check found.
pub(crate) struct FoundUpdate {
    pub(crate) info: UpdateInfo,
    pub(crate) update: cargo_packager_updater::Update,
}

pub(crate) struct NuPrint {
    pub(crate) service: AppService,
    pub(crate) rt: tokio::runtime::Handle,
    pub(crate) data_dir: PathBuf,
    pub(crate) prefs: Prefs,
    pub(crate) app_info: AppInfo,
    pub(crate) focus: FocusHandle,
    pub(crate) icon_images: Vec<Arc<Image>>,

    // ---- shell
    pub(crate) view: View,
    /// The Settings section the Settings tab opens at.
    pub(crate) section: Section,
    /// The window's name in the title row: "NuPrint", or "NuPrint (2)" for a further copy.
    pub(crate) title: SharedString,
    /// A press on the title row that may become a window move (macOS and Linux).
    pub(crate) title_drag: bool,
    pub(crate) dialog: Option<Dialog>,
    pub(crate) dialog_error: String,
    pub(crate) menu_open: bool,
    pub(crate) status: Option<Status>,
    /// The command palette while it is open.
    pub(crate) palette: Option<Entity<CommandState>>,
    /// The Print page's split between the inspector and the preview.
    pub(crate) print_split: Entity<ResizableState>,
    /// Whether the Print page was last laid out narrow, with the inspector as a sheet.
    pub(crate) narrow: std::rc::Rc<std::cell::Cell<bool>>,
    pub(crate) sheet_open: bool,
    /// Each found printer's recent signal samples in dBm, oldest first, while finding printers.
    pub(crate) signal: HashMap<String, VecDeque<f64>>,
    pub(crate) log_scroll: gpui_kit::UniformListScrollHandle,
    /// How far the job you sent has got, for the paper feeding out of the preview.
    pub(crate) paper_feed: Feed,
    /// The first-run guide's step while it is open.
    pub(crate) onboarding: Option<usize>,
    /// The guide has opened by itself in this run, so it does not again.
    pub(crate) onboarding_offered: bool,

    // ---- printers
    pub(crate) profiles: Vec<ProfileSummary>,
    pub(crate) printers: Vec<SavedPrinter>,
    pub(crate) selected: Option<String>,
    /// The printer whose settings the print bar shows; a different `selected` loads them.
    pub(crate) applied_printer: Option<String>,
    pub(crate) checks: HashMap<String, CheckView>,
    pub(crate) checking: Option<String>,
    pub(crate) last_check: Option<(String, PrinterCheck)>,
    pub(crate) adapter: AdapterStatus,
    pub(crate) found: Vec<DiscoveredPrinter>,
    /// While scanning: the scan's id, empty until the scan has started.
    pub(crate) scan: Option<String>,
    pub(crate) scan_error: String,
    pub(crate) include_unknown: bool,
    printers_seq: u64,

    // ---- what to print
    pub(crate) mode: SourceMode,
    pub(crate) text: Entity<TextareaState>,
    pub(crate) size: Entity<SelectState<Vec<SharedString>>>,
    pub(crate) mono: bool,
    pub(crate) align: usize,
    pub(crate) margin: Entity<InputState>,
    pub(crate) spacing: Entity<SliderState>,
    pub(crate) bold: bool,
    pub(crate) headings: bool,
    pub(crate) image_src: Option<SourceInfo>,
    pub(crate) pdf_src: Option<SourceInfo>,
    pub(crate) pdf_page: Entity<InputState>,
    pub(crate) pdf_password: Entity<InputState>,
    pub(crate) ask_password: bool,
    pub(crate) tone: usize,
    pub(crate) rotation: usize,
    pub(crate) brightness: Entity<SliderState>,
    pub(crate) contrast: Entity<SliderState>,

    // ---- preview
    pub(crate) preview: Option<Preview>,
    pub(crate) preview_message: String,
    pub(crate) preview_error: bool,
    pub(crate) rendering: bool,
    pub(crate) zoom_fit: bool,
    /// Dot size when not fitting: 1 is actual size; pinch and Ctrl+wheel change it.
    pub(crate) zoom: f32,
    /// The desk's dot size as drawn, its speed and when it was last stepped: a spring that follows
    /// the zoom.
    pub(crate) desk_dot: std::cell::Cell<Option<(f32, f32, Instant)>>,
    /// The dot size that fits the paper to the desk, from the last layout.
    pub(crate) desk_fit: std::cell::Cell<f32>,
    pub(crate) desk_scroll: ScrollHandle,
    /// Where a drag on the desk started and the scroll offset then.
    pub(crate) desk_pan: Option<(Point<Pixels>, Point<Pixels>)>,
    req_seq: u64,
    generation: u64,

    // ---- print bar
    pub(crate) density: Density,
    pub(crate) copies: Entity<InputState>,
    pub(crate) feed: Entity<InputState>,
    feed_seq: u64,
    last_print: Option<Instant>,

    // ---- queue
    pub(crate) jobs: Vec<JobSummary>,
    pub(crate) thumbs: HashMap<String, Arc<RenderImage>>,
    pub(crate) held: bool,
    pub(crate) fault: String,
    /// The job you last sent; the status bar follows it.
    pub(crate) tracked: Option<String>,
    /// While the queue and its thumbnails are being read.
    pub(crate) jobs_loading: bool,
    jobs_refresh_pending: bool,

    // ---- diagnostics
    pub(crate) logs: VecDeque<LogLine>,
    pub(crate) include_ids: bool,
    pub(crate) report: Option<Result<String, String>>,
    pub(crate) exporting: bool,

    // ---- updates
    pub(crate) update: Option<FoundUpdate>,
    pub(crate) update_checking: bool,
    pub(crate) update_newest: bool,
    pub(crate) update_installing: bool,
    pub(crate) update_error: String,

    _subscriptions: Vec<Subscription>,
}

impl NuPrint {
    pub(crate) fn new(
        service: AppService,
        rt: tokio::runtime::Handle,
        data_dir: PathBuf,
        prefs: Prefs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = cx.new(|cx| TextareaState::new(window, cx).rows(7).default_value(DEFAULT_TEXT));
        let sizes: Vec<SharedString> = SIZE_PRESETS.iter().map(|s| SharedString::from(s.to_string())).collect();
        let default_size = SIZE_PRESETS.iter().position(|s| *s == 28).unwrap_or(5);
        let size = cx.new(|cx| SelectState::new(sizes, Some(IndexPath::new(default_size)), window, cx));
        let margin = cx.new(|cx| number_state(window, cx, 8, 0, 96));
        let spacing = cx.new(|_| SliderState::new().min(0.8).max(3.0).step(0.1).default_value(1.2));
        let pdf_page = cx.new(|cx| number_state(window, cx, 1, 1, 1));
        let pdf_password = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("Password"));
        let brightness = cx.new(|_| SliderState::new().min(-100.).max(100.).step(1.).default_value(0.));
        let contrast = cx.new(|_| SliderState::new().min(-100.).max(100.).step(1.).default_value(0.));
        let copies = cx.new(|cx| number_state(window, cx, 1, 1, 20));
        let feed = cx.new(|cx| number_state(window, cx, 12, 0, 12));

        let mut subscriptions = vec![
            cx.subscribe_in(&text, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.schedule_preview(false, window, cx);
                }
            }),
            cx.subscribe_in(&size, window, |this, _, _: &SelectEvent<Vec<SharedString>>, window, cx| {
                this.schedule_preview(false, window, cx);
            }),
            cx.subscribe_in(&margin, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.schedule_preview(false, window, cx);
                }
            }),
            cx.subscribe_in(&pdf_page, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.schedule_preview(false, window, cx);
                }
            }),
            cx.subscribe_in(&pdf_password, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change | InputEvent::PressEnter { .. }) {
                    this.schedule_preview(false, window, cx);
                }
            }),
            cx.subscribe_in(&copies, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.settings_changed(window, cx);
                }
            }),
            cx.subscribe_in(&feed, window, |this, _, event: &InputEvent, window, cx| {
                if matches!(event, InputEvent::Change) {
                    this.settings_changed(window, cx);
                }
            }),
        ];
        for slider in [&spacing, &brightness, &contrast] {
            subscriptions.push(cx.subscribe_in(
                slider,
                window,
                |this, _, event: &SliderEvent, window, cx| match event {
                    SliderEvent::Change(_) => cx.notify(),
                    SliderEvent::Release(_) => this.schedule_preview(false, window, cx),
                },
            ));
        }
        subscriptions.push(cx.observe_window_appearance(window, |this, window, cx| this.apply_theme(window, cx)));
        // The system accent can change while NuPrint is in the background; look again on return.
        subscriptions.push(cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() && this.prefs.accent == theme::SYSTEM_ACCENT as i32 {
                this.apply_theme(window, cx);
            }
        }));
        let weak = cx.entity().downgrade();
        window.on_window_should_close(cx, move |window, cx| {
            let _ = weak.update(cx, |this, _| this.save_window(window));
            true
        });

        let app_info = service.app_info();
        let profiles = service.profiles();
        let mut logs = VecDeque::new();
        for line in service.logs() {
            add_log(&mut logs, line, MAX_LOG_LINES);
        }
        let icon_images =
            ICON_CHOICES.iter().map(|(_, png)| Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec()))).collect();

        let title = window_title(&data_dir);
        let mut this = Self {
            service,
            rt,
            data_dir,
            prefs,
            app_info,
            focus: cx.focus_handle(),
            icon_images,
            view: View::Print,
            section: Section::Appearance,
            title,
            title_drag: false,
            dialog: None,
            dialog_error: String::new(),
            menu_open: false,
            status: None,
            palette: None,
            print_split: cx.new(|_| ResizableState::default()),
            narrow: std::rc::Rc::new(std::cell::Cell::new(false)),
            sheet_open: false,
            signal: HashMap::new(),
            log_scroll: gpui_kit::UniformListScrollHandle::new(),
            paper_feed: Feed::default(),
            onboarding: None,
            onboarding_offered: false,
            profiles,
            printers: Vec::new(),
            selected: None,
            applied_printer: None,
            checks: HashMap::new(),
            checking: None,
            last_check: None,
            adapter: AdapterStatus::Unknown,
            found: Vec::new(),
            scan: None,
            scan_error: String::new(),
            include_unknown: false,
            printers_seq: 0,
            mode: SourceMode::Text,
            text,
            size,
            mono: false,
            align: 0,
            margin,
            spacing,
            bold: false,
            headings: true,
            image_src: None,
            pdf_src: None,
            pdf_page,
            pdf_password,
            ask_password: false,
            tone: 0,
            rotation: 0,
            brightness,
            contrast,
            preview: None,
            preview_message: String::new(),
            preview_error: false,
            rendering: false,
            zoom_fit: false,
            zoom: 1.,
            desk_dot: std::cell::Cell::new(None),
            desk_fit: std::cell::Cell::new(1.),
            desk_scroll: ScrollHandle::new(),
            desk_pan: None,
            req_seq: 0,
            generation: 0,
            density: Density::Normal,
            copies,
            feed,
            feed_seq: 0,
            last_print: None,
            jobs: Vec::new(),
            thumbs: HashMap::new(),
            held: false,
            fault: String::new(),
            tracked: None,
            jobs_loading: false,
            jobs_refresh_pending: false,
            logs,
            include_ids: false,
            report: None,
            exporting: false,
            update: None,
            update_checking: false,
            update_newest: false,
            update_installing: false,
            update_error: String::new(),
            _subscriptions: subscriptions,
        };
        this.apply_theme(window, cx);
        this.apply_motion(cx);
        if this.prefs.on_top {
            crate::platform::keep_on_top(window, true);
        }
        this.focus.focus(window, cx);
        // Before the first preview, so it already knows the printer.
        this.load_printers_now(window, cx);
        this.refresh_jobs(window, cx);
        this.refresh_adapter(window, cx);
        this.schedule_preview(true, window, cx);
        // Only when the user turned it on in Settings → Updates; the Store updates its own copies.
        if this.prefs.check_updates && !crate::store::installed() {
            this.check_for_update(true, window, cx);
        }
        this
    }

    // ---------------------------------------------------------------- running service calls

    /// Run `work` on the service's runtime and hand its result to `done` on the UI thread.
    pub(crate) fn run<T: Send + 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl Future<Output = T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let task = self.rt.spawn(work);
        Self::finish(task, window, cx, done);
    }

    /// Run `work` on a blocking thread: store reads, image decoding and the system file dialogs,
    /// which must not hold up the UI thread or a runtime worker.
    pub(crate) fn run_blocking<T: Send + 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> T + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let task = self.rt.spawn_blocking(work);
        Self::finish(task, window, cx, done);
    }

    fn finish<T: 'static>(
        task: tokio::task::JoinHandle<T>,
        window: &mut Window,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(value) = task.await {
                let _ = this.update_in(cx, |this, window, cx| {
                    done(this, value, window, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    // ---------------------------------------------------------------- status line

    pub(crate) fn notify_status(
        &mut self,
        text: impl Into<String>,
        tone: Tone,
        action: Option<(&'static str, View)>,
        cx: &mut Context<Self>,
    ) {
        self.status = Some(Status { text: text.into(), tone, action });
        cx.notify();
    }

    pub(crate) fn fail(&mut self, error: &AppError, cx: &mut Context<Self>) {
        if error.code != ErrorCode::StalePreview {
            self.notify_status(error.message.clone(), Tone::Bad, None, cx);
        }
    }

    // ---------------------------------------------------------------- shell

    pub(crate) fn show_view(&mut self, view: View, window: &mut Window, cx: &mut Context<Self>) {
        if let View::Settings(section) = view {
            self.section = section;
        }
        if view == View::Printers && self.view != View::Printers {
            self.refresh_adapter(window, cx);
        }
        self.view = view;
        self.menu_open = false;
        cx.notify();
    }

    /// The page of tab `index`, Settings at its last section. A dialog keeps the page it opened
    /// over until it is dismissed.
    pub(crate) fn show_tab(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() {
            return;
        }
        let view = match index % View::TABS.len() {
            0 => View::Print,
            1 => View::Queue,
            2 => View::Printers,
            _ => View::Settings(self.section),
        };
        self.show_view(view, window, cx);
    }

    pub(crate) fn close_dialog(&mut self, cx: &mut Context<Self>) {
        if matches!(self.dialog, Some(Dialog::Inspect { .. })) {
            self.service.cancel_inspections();
        }
        self.dialog = None;
        self.dialog_error.clear();
        cx.notify();
    }

    pub(crate) fn open_dialog(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        self.dialog = Some(dialog);
        self.dialog_error.clear();
        self.menu_open = false;
        cx.notify();
    }

    /// Escape: the topmost overlay closes.
    pub(crate) fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.palette.is_some() {
            self.close_palette(window, cx);
        } else if self.sheet_open {
            self.sheet_open = false;
            cx.notify();
        } else if self.dialog.is_some() {
            self.close_dialog(cx);
        } else if self.onboarding.is_some() {
            self.close_onboarding(cx);
        } else if self.menu_open {
            self.menu_open = false;
            cx.notify();
        }
    }

    // ---------------------------------------------------------------- the window

    /// Keep the window above other windows, or let it go back among them.
    pub(crate) fn set_on_top(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.prefs.on_top = on;
        self.save_prefs();
        crate::platform::keep_on_top(window, on);
        cx.notify();
    }

    /// Remember where the window is, for the next start. A maximized or fullscreen window keeps
    /// its restored size.
    fn save_window(&mut self, window: &Window) {
        let (bounds, maximized) = match window.window_bounds() {
            WindowBounds::Windowed(bounds) => (bounds, false),
            WindowBounds::Maximized(bounds) | WindowBounds::Fullscreen(bounds) => (bounds, true),
        };
        self.prefs.window = Some(SavedWindow {
            x: f32::from(bounds.origin.x),
            y: f32::from(bounds.origin.y),
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
            maximized,
        });
        self.save_prefs();
    }

    // ---------------------------------------------------------------- appearance

    pub(crate) fn palette(&self, window: &Window) -> Palette {
        let mode = Mode::from_index(self.prefs.mode);
        Palette::new(theme::is_dark(mode, window.appearance()), self.prefs.accent.clamp(0, 5) as usize)
    }

    fn apply_theme(&mut self, window: &Window, cx: &mut Context<Self>) {
        theme::apply(self.palette(window), cx);
        cx.notify();
    }

    pub(crate) fn set_mode(&mut self, mode: Mode, window: &Window, cx: &mut Context<Self>) {
        self.prefs.mode = mode.index();
        self.save_prefs();
        self.apply_theme(window, cx);
    }

    pub(crate) fn set_accent(&mut self, accent: usize, window: &Window, cx: &mut Context<Self>) {
        self.prefs.accent = accent as i32;
        self.save_prefs();
        self.apply_theme(window, cx);
    }

    pub(crate) fn set_icon(&mut self, icon: usize, cx: &mut Context<Self>) {
        self.prefs.icon = icon as i32;
        self.save_prefs();
        cx.notify();
    }

    /// Animations: 0 follows the system's reduced-motion setting, 1 always, 2 never.
    pub(crate) fn set_motion(&mut self, motion: i32, cx: &mut Context<Self>) {
        self.prefs.motion = motion;
        self.save_prefs();
        self.apply_motion(cx);
        cx.notify();
    }

    fn apply_motion(&self, cx: &mut App) {
        let preference = match self.prefs.motion {
            1 => ReduceMotionPreference::Allow,
            2 => ReduceMotionPreference::Reduce,
            _ => ReduceMotionPreference::System,
        };
        set_reduce_motion_preference(preference, cx);
    }

    pub(crate) fn save_prefs(&self) {
        self.prefs.save(&self.data_dir);
    }

    // ---------------------------------------------------------------- service events

    pub(crate) fn on_event(&mut self, event: AppEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            AppEvent::ScanDevice { device, .. } => {
                match self.found.iter_mut().find(|d| d.discovery_id == device.discovery_id) {
                    Some(existing) => *existing = device,
                    None => self.found.push(device),
                }
                self.mark_saved_devices();
            }
            AppEvent::ScanFinished { found, error, .. } => {
                self.scan = None;
                self.scan_error = error.as_ref().map(|e| e.message.clone()).unwrap_or_default();
                if error.is_none() && found == 0 {
                    self.notify_status(
                        "No printers found. Make sure the printer is on and close its phone app.",
                        Tone::Neutral,
                        None,
                        cx,
                    );
                }
            }
            AppEvent::JobChanged { job, .. } => {
                if self.tracked.as_deref() == Some(job.id.as_str()) && job.state.is_terminal() {
                    let tone = match crate::labels::job_tone(job.state) {
                        tone @ (Tone::Good | Tone::Bad) => tone,
                        _ => Tone::Neutral,
                    };
                    self.notify_status(
                        format!("{}: {}", job.title, job.state_text),
                        tone,
                        Some(("View queue", View::Queue)),
                        cx,
                    );
                    self.toast_job(&job, window, cx);
                }
                if self.tracked.as_deref() == Some(job.id.as_str()) {
                    self.paper_feed.observe(&job.id, job.bytes_sent, job.bytes_total);
                }
                match self.jobs.iter_mut().find(|j| j.id == job.id) {
                    Some(existing) => *existing = job,
                    None => self.jobs.push(job),
                }
                self.refresh_jobs(window, cx);
            }
            AppEvent::JobRemoved { .. } => self.refresh_jobs(window, cx),
            AppEvent::QueueFault { fault, .. } => {
                let toast = Notification::error(fault.message.clone()).title("The queue stopped");
                window.push_notification(self.with_queue_button(toast, "View queue", None, cx), cx);
                self.notify_status(fault.message, Tone::Bad, Some(("View queue", View::Queue)), cx);
                self.refresh_jobs(window, cx);
            }
            AppEvent::JobProgress { job_id, bytes_sent, bytes_total, .. } => {
                if self.tracked.as_deref() == Some(job_id.as_str()) {
                    self.paper_feed.observe(&job_id, bytes_sent, bytes_total);
                }
                if let Some(job) = self.jobs.iter_mut().find(|j| j.id == job_id) {
                    job.bytes_sent = bytes_sent;
                    job.bytes_total = bytes_total;
                }
            }
            AppEvent::PrintersChanged { .. } => self.refresh_printers(window, cx),
            AppEvent::Log { line } => add_log(&mut self.logs, line, MAX_LOG_LINES),
        }
        cx.notify();
    }

    /// A toast for the job you sent once it has finished, one per job: green when it printed, red
    /// when it failed, amber when the paper needs checking. A failed job that can be sent again
    /// offers Print again; the others open the queue.
    fn toast_job(&self, job: &JobSummary, window: &mut Window, cx: &mut Context<Self>) {
        let kind = match job.state {
            JobState::Completed => NotificationType::Success,
            JobState::Failed => NotificationType::Error,
            JobState::Cancelled => NotificationType::Info,
            _ => NotificationType::Warning,
        };
        let toast = Notification::new()
            .id1::<JobToast>(job.id.clone())
            .with_type(kind)
            .title(job.title.clone())
            .message(job.state_text.clone());
        let retry = (job.state == JobState::Failed && job.content_retained).then(|| job.id.clone());
        let toast = if job.state == JobState::Completed {
            toast
        } else if retry.is_some() {
            self.with_queue_button(toast, "Print again", retry, cx)
        } else {
            self.with_queue_button(toast, "View queue", None, cx)
        };
        window.push_notification(toast, cx);
    }

    /// Give a toast a button that opens the queue, or sends job `retry` again.
    fn with_queue_button(
        &self,
        toast: Notification,
        label: &'static str,
        retry: Option<String>,
        cx: &mut Context<Self>,
    ) -> Notification {
        let entity = cx.entity().downgrade();
        toast.action(move |_, _, cx| {
            let entity = entity.clone();
            let retry = retry.clone();
            Button::new("toast-action").small().label(label).on_click(cx.listener(move |note, _, window, cx| {
                let retry = retry.clone();
                let _ = entity.update(cx, |this, cx| match retry {
                    Some(id) => this.retry_job(&id, cx),
                    None => this.show_view(View::Queue, window, cx),
                });
                note.dismiss(window, cx);
            }))
        })
    }
}

/// The key of a job's toast, so a newer outcome replaces it.
struct JobToast;

/// "NuPrint", or "NuPrint (N)" for a further copy, whose data folder is `window-N`.
fn window_title(data_dir: &std::path::Path) -> SharedString {
    data_dir
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("window-"))
        .map(|number| format!("NuPrint ({number})").into())
        .unwrap_or_else(|| "NuPrint".into())
}

/// A whole-number field from `min` to `max` with a stepper.
fn number_state(window: &mut Window, cx: &mut Context<InputState>, value: i32, min: i32, max: i32) -> InputState {
    InputState::new(window, cx)
        .default_value(value.to_string())
        .validate(|text, _| text.chars().all(|c| c.is_ascii_digit()))
        .step(1.0)
        .min(f64::from(min))
        .max(f64::from(max))
}

/// The whole number in a field, if it holds one in `min..=max`.
pub(crate) fn read_number(state: &Entity<InputState>, min: i64, max: i64, cx: &App) -> Option<i64> {
    state.read(cx).value().trim().parse::<i64>().ok().filter(|n| (min..=max).contains(n))
}

/// Decode a PNG (a finished job's stored thumbnail) into an image GPUI can draw.
pub(crate) fn decode_png(bytes: &[u8]) -> Option<Arc<RenderImage>> {
    let mut rgba = image::load_from_memory(bytes).ok()?.to_rgba8();
    // GPUI draws BGRA.
    for pixel in rgba.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(rgba)])))
}

/// Draw a print bitmap as an image GPUI can show: black dots on white, each dot `scale` × `scale`
/// pixels so the dots stay sharp when the GPU scales the image to the screen. Straight from the
/// packed rows, with no PNG in between.
pub(crate) fn bitmap_image(bitmap: &MonoBitmap, scale: u32) -> Option<Arc<RenderImage>> {
    let image = scaled_bitmap(bitmap, scale.max(1))?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(image)])))
}

fn scaled_bitmap(bitmap: &MonoBitmap, scale: u32) -> Option<image::RgbaImage> {
    const BLACK: [u8; 4] = [0, 0, 0, 255];
    const WHITE: [u8; 4] = [255, 255, 255, 255];
    let (width, height) = (bitmap.width(), bitmap.height());
    let row_bytes = (width * scale) as usize * 4;
    let mut pixels = Vec::with_capacity(row_bytes * (height * scale) as usize);
    for packed in bitmap.rows() {
        let start = pixels.len();
        for x in 0..width as usize {
            // MSB-first, 1 = black.
            let dot = if packed[x / 8] & (0x80 >> (x % 8)) != 0 { BLACK } else { WHITE };
            for _ in 0..scale {
                pixels.extend_from_slice(&dot);
            }
        }
        for _ in 1..scale {
            pixels.extend_from_within(start..start + row_bytes);
        }
    }
    image::RgbaImage::from_raw(width * scale, height * scale, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaled_preview_repeats_dots_and_skips_row_padding() {
        let bitmap = MonoBitmap::from_packed(9, 2, vec![0x80, 0x80, 0x55, 0]).unwrap();
        for scale in [1, 2, 3] {
            let image = scaled_bitmap(&bitmap, scale).unwrap();
            assert_eq!(image.dimensions(), (9 * scale, 2 * scale));
            for (x, y, pixel) in image.enumerate_pixels() {
                let shade = if bitmap.get(x / scale, y / scale) { 0 } else { 255 };
                assert_eq!(pixel.0, [shade, shade, shade, 255]);
            }
        }
    }
}
