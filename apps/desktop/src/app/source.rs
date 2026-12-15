//! What to print and its preview: the source the controls describe, the debounced render, the
//! file and PNG dialogs, Print, and the print bar's reason and paper estimate.

use std::time::{Duration, Instant};

use gpui_kit::{Context, Window};
use nuprint_core::ErrorCode;
use nuprint_core::api::{self, *};

use super::{NuPrint, Preview, bitmap_image, read_number};
use crate::labels::*;
use crate::state::*;
use crate::theme::Tone;

pub(crate) const SIZE_PRESETS: [u16; 15] = [12, 16, 18, 20, 22, 24, 28, 32, 36, 40, 48, 56, 64, 72, 96];
/// The image files NuPrint opens, by extension.
const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "bmp", "gif", "webp", "tif", "tiff"];
const PREVIEW_DEBOUNCE: Duration = Duration::from_millis(250);
const FEED_DEBOUNCE: Duration = Duration::from_millis(400);
const PRINT_GUARD: Duration = Duration::from_millis(800);
/// The preview is enlarged up to this many times so its dots stay sharp on screen, as long as it
/// stays within this many pixels on each side.
const MAX_UPSCALE: u32 = 4;
const MAX_TEXTURE: u32 = 8192;

/// Why Print is off, and the paper estimate.
pub(crate) struct PrintBar {
    pub(crate) reason: &'static str,
    pub(crate) estimate: String,
    pub(crate) estimate_detail: String,
}

impl NuPrint {
    pub(crate) fn current_source(&self) -> Option<&SourceInfo> {
        match self.mode {
            SourceMode::Image => self.image_src.as_ref(),
            SourceMode::Pdf => self.pdf_src.as_ref(),
            _ => None,
        }
    }

    pub(crate) fn set_source_mode(&mut self, mode: SourceMode, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = mode;
        self.ask_password = false;
        self.schedule_preview(true, window, cx);
    }

    /// The copies field, within the selected profile's limit.
    pub(crate) fn copies_value(&self, cx: &Context<Self>) -> Option<u16> {
        let max = self.selected_profile().map(|p| p.max_copies).unwrap_or(1);
        read_number(&self.copies, 1, i64::from(max), cx).map(|n| n as u16)
    }

    /// The extra feed field, within the selected profile's range.
    pub(crate) fn feed_value(&self, cx: &Context<Self>) -> Option<u16> {
        let profile = self.selected_profile()?;
        read_number(&self.feed, i64::from(profile.feed.min_mm), i64::from(profile.feed.max_mm), cx).map(|n| n as u16)
    }

    fn adjust(&self, cx: &Context<Self>) -> ImageAdjust {
        let slider = |s: &gpui_kit::Entity<gpui_kit::component::slider::SliderState>| {
            s.read(cx).value().start().round().clamp(-100.0, 100.0) as i8
        };
        ImageAdjust {
            tone: match self.tone {
                1 => api::Tone::Atkinson,
                2 => api::Tone::Threshold,
                _ => api::Tone::Dither,
            },
            rotation: match self.rotation {
                1 => Rotation::R90,
                2 => Rotation::R180,
                3 => Rotation::R270,
                _ => Rotation::R0,
            },
            brightness: slider(&self.brightness),
            contrast: slider(&self.contrast),
        }
    }

    /// What to render for the current controls, or why there is nothing to show yet.
    fn spec(&self, cx: &Context<Self>) -> Result<SourceSpec, &'static str> {
        match self.mode {
            SourceMode::Text => {
                let text = self.text.read(cx).value().to_string();
                if text.trim().is_empty() {
                    return Err("Type some text to see the preview.");
                }
                let size = self.size.read(cx).selected_index(cx).map(|i| i.row).unwrap_or(6);
                Ok(SourceSpec::Text(TextSpec {
                    text,
                    size_px: SIZE_PRESETS.get(size).copied().unwrap_or(28),
                    family: if self.mono { FontFamily::Mono } else { FontFamily::Sans },
                    bold: self.bold,
                    align: match self.align {
                        1 => TextAlign::Center,
                        2 => TextAlign::Right,
                        _ => TextAlign::Left,
                    },
                    line_spacing: (self.spacing.read(cx).value().start() * 10.0).round() / 10.0,
                    margin_dots: read_number(&self.margin, 0, 96, cx).unwrap_or(8) as u16,
                    headings: self.headings,
                }))
            }
            SourceMode::Image => {
                let src = self.image_src.as_ref().ok_or("Open an image to see the preview.")?;
                Ok(SourceSpec::Image { source_id: src.source_id.clone(), adjust: self.adjust(cx) })
            }
            SourceMode::Pdf => {
                let src = self.pdf_src.as_ref().ok_or("Open a PDF to see the preview.")?;
                let pages = i64::from(src.page_count.unwrap_or(1).max(1));
                let page = read_number(&self.pdf_page, 1, pages, cx).ok_or("Choose a page in the PDF.")?;
                let password = self.pdf_password.read(cx).value().to_string();
                Ok(SourceSpec::Pdf {
                    source_id: src.source_id.clone(),
                    page: page as u32,
                    adjust: self.adjust(cx),
                    password: (!password.is_empty()).then_some(password),
                })
            }
            SourceMode::TestPattern => Ok(SourceSpec::TestPattern),
        }
    }

    fn show_message(&mut self, message: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.preview = None;
        self.preview_message = message.into();
        self.preview_error = error;
        self.rendering = false;
        cx.notify();
    }

    /// Debounced: the preview follows the controls 250 ms after the last change.
    pub(crate) fn schedule_preview(&mut self, immediate: bool, window: &mut Window, cx: &mut Context<Self>) {
        let spec = match self.spec(cx) {
            Ok(spec) => spec,
            Err(message) => {
                self.req_seq += 1;
                return self.show_message(message, false, cx);
            }
        };
        let chosen = self.selected_profile().or_else(|| self.profiles.first());
        let Some((profile_id, dots_per_mm)) = chosen.map(|p| (p.id.clone(), p.dots_per_mm)) else { return };
        self.req_seq += 1;
        let seq = self.req_seq;
        self.rendering = true;
        cx.notify();
        cx.spawn_in(window, async move |this, cx| {
            if !immediate {
                cx.background_executor().timer(PREVIEW_DEBOUNCE).await;
            }
            let _ = this.update_in(cx, |this, window, cx| {
                if this.req_seq != seq {
                    return;
                }
                this.generation += 1;
                let request = PreviewRequest { generation: this.generation, profile_id, source: spec };
                let service = this.service.clone();
                let render = async move {
                    let result = service.render_preview(request).await?;
                    let bitmap = service.preview_bitmap(&result.snapshot_id);
                    // Off the UI thread; a long strip stays within the texture limit.
                    let image = tokio::task::spawn_blocking(move || {
                        let bitmap = bitmap?;
                        let longest = result.width.max(result.height).max(1);
                        let scale = (MAX_TEXTURE / longest).clamp(1, MAX_UPSCALE);
                        bitmap_image(&bitmap, scale).map(|image| (result, image))
                    })
                    .await
                    .ok()
                    .flatten();
                    Ok::<_, nuprint_core::AppError>(image)
                };
                this.run(window, cx, render, move |this, outcome, _, cx| {
                    if this.req_seq != seq {
                        return;
                    }
                    match outcome {
                        Ok(Some((result, image))) => {
                            this.preview = Some(Preview { result, image, dots_per_mm });
                            this.preview_error = false;
                            this.rendering = false;
                            this.ask_password = false;
                        }
                        Ok(None) => this.show_message("The preview could not be shown.", true, cx),
                        Err(e) if e.code == ErrorCode::StalePreview => {}
                        Err(e) => {
                            this.ask_password = e.code == ErrorCode::PdfPasswordRequired;
                            this.show_message(e.message, true, cx);
                        }
                    }
                });
            });
        })
        .detach();
    }

    /// The reason Print is off and the paper estimate, for the print bar.
    pub(crate) fn print_bar(&self, cx: &Context<Self>) -> PrintBar {
        let profile = self.selected_profile();
        let copies = self.copies_value(cx);
        let feed = self.feed_value(cx);
        let reason = if self.printers.is_empty() || self.selected.is_none() {
            "Add a printer to print."
        } else if profile.is_none() {
            "This printer's profile is unavailable."
        } else if self.mode == SourceMode::Text && self.text.read(cx).value().trim().is_empty() {
            "Type some text to print."
        } else if matches!(self.mode, SourceMode::Image | SourceMode::Pdf) && self.current_source().is_none() {
            "Open a file to print."
        } else if copies.is_none() {
            "Enter how many copies to print."
        } else if feed.is_none() {
            "Enter an extra feed within the printer's range."
        } else if self.rendering {
            "Updating the preview…"
        } else if self.preview_error || self.preview.is_none() {
            "Fix the preview to print."
        } else {
            ""
        };
        let (estimate, estimate_detail) = match &self.preview {
            Some(p) => {
                let (copies, feed) = (copies.unwrap_or(1), feed.unwrap_or(0));
                let total = nuprint_core::jobs::paper_mm(p.result.length_mm, copies, feed);
                (
                    format!("About {} of paper", format_mm(total)),
                    format!(
                        "{} × {} + {} extra feed",
                        copies,
                        format_mm(p.result.length_mm),
                        format_mm(f32::from(feed))
                    ),
                )
            }
            None => ("Paper estimate".into(), "Shown once there is a preview.".into()),
        };
        PrintBar { reason, estimate, estimate_detail }
    }

    pub(crate) fn print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.print_bar(cx).reason.is_empty() || self.last_print.is_some_and(|t| t.elapsed() < PRINT_GUARD) {
            return;
        }
        let (Some(preview), Some(printer), Some(profile)) =
            (self.preview.as_ref(), self.selected_printer(), self.selected_profile())
        else {
            return;
        };
        let title = match self.mode {
            SourceMode::Text => title_from_text(&self.text.read(cx).value()),
            SourceMode::Image => self.image_src.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| "Image".into()),
            SourceMode::Pdf => self
                .pdf_src
                .as_ref()
                .map(|s| format!("{} – page {}", s.name, self.pdf_page.read(cx).value()))
                .unwrap_or_else(|| "PDF".into()),
            SourceMode::TestPattern => "Test pattern".into(),
        };
        let density = if profile.densities.contains(&self.density) { self.density } else { profile.default_density };
        let request = EnqueueRequest {
            snapshot_id: preview.result.snapshot_id.clone(),
            printer_id: printer.id.clone(),
            copies: self.copies_value(cx).unwrap_or(1),
            density,
            feed_mm: self.feed_value(cx).unwrap_or(profile.feed.default_mm),
            idempotency_key: uuid::Uuid::new_v4().to_string(),
            title,
        };
        self.last_print = Some(Instant::now());
        match self.service.enqueue(request) {
            Ok(job) => {
                self.tracked = Some(job.id.clone());
                self.notify_status(
                    format!("Added “{}” to the queue.", job.title),
                    Tone::Good,
                    Some(("View queue", View::Queue)),
                    cx,
                );
                self.refresh_jobs(window, cx);
            }
            Err(e) => self.fail(&e, cx),
        }
    }

    pub(crate) fn set_density(&mut self, density: Density, window: &mut Window, cx: &mut Context<Self>) {
        self.density = density;
        self.settings_changed(window, cx);
    }

    /// Darkness and feed belong to the printer, so they persist; feed waits for typing to settle.
    pub(crate) fn settings_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let (Some(printer), Some(profile)) = (self.selected_printer(), self.selected_profile()) else { return };
        let Some(feed) = self.feed_value(cx) else { return };
        let density = if profile.densities.contains(&self.density) { self.density } else { profile.default_density };
        let id = printer.id.clone();
        self.feed_seq += 1;
        let seq = self.feed_seq;
        cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(FEED_DEBOUNCE).await;
            let _ = this.update(cx, |this, cx| {
                if this.feed_seq != seq {
                    return;
                }
                if let Err(e) = this.service.update_printer_settings(&id, PrinterSettings { density, feed_mm: feed }) {
                    this.fail(&e, cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn open_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pdf = self.mode == SourceMode::Pdf;
        let service = self.service.clone();
        let pick = async move {
            let picked = tokio::task::spawn_blocking(move || {
                let dialog = rfd::FileDialog::new();
                if pdf {
                    dialog.add_filter("PDF", &["pdf"]).pick_file()
                } else {
                    dialog.add_filter("Images", IMAGE_EXTENSIONS).pick_file()
                }
            })
            .await
            .ok()
            .flatten()?;
            Some(service.import_source(&picked).await)
        };
        self.run(window, cx, pick, |this, imported, window, cx| {
            if let Some(imported) = imported {
                this.show_imported(imported, window, cx);
            }
        });
    }

    /// Files dropped on the window: the first image or PDF among them opens on the Print page.
    pub(crate) fn open_dropped(&mut self, paths: &[std::path::PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        let Some(path) = paths.iter().find(|path| {
            path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
                ext.eq_ignore_ascii_case("pdf") || IMAGE_EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e))
            })
        }) else {
            self.notify_status(
                "NuPrint opens images (PNG, JPEG, BMP, GIF, WebP, TIFF) and PDFs.",
                Tone::Neutral,
                None,
                cx,
            );
            return;
        };
        self.show_view(View::Print, window, cx);
        let (service, path) = (self.service.clone(), path.clone());
        self.run(window, cx, async move { service.import_source(&path).await }, |this, imported, window, cx| {
            this.show_imported(imported, window, cx);
        });
    }

    fn show_imported(
        &mut self,
        imported: Result<SourceInfo, nuprint_core::AppError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match imported {
            Ok(info) => {
                if info.kind == SourceKind::Pdf {
                    let pages = f64::from(info.page_count.unwrap_or(1).max(1));
                    self.pdf_page.update(cx, |s, cx| {
                        s.set_max(Some(pages), window, cx);
                        s.set_value("1", window, cx);
                    });
                    self.pdf_password.update(cx, |s, cx| s.set_value("", window, cx));
                    self.pdf_src = Some(info);
                    self.mode = SourceMode::Pdf;
                } else {
                    self.image_src = Some(info);
                    self.mode = SourceMode::Image;
                }
                self.ask_password = false;
                self.schedule_preview(true, window, cx);
            }
            Err(e) => self.fail(&e, cx),
        }
    }

    pub(crate) fn save_png(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(snapshot) = self.preview.as_ref().map(|p| p.result.snapshot_id.clone()) else { return };
        let service = self.service.clone();
        let save = async move {
            let picked = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .set_file_name("nuprint-preview.png")
                    .add_filter("PNG image", &["png"])
                    .save_file()
            })
            .await
            .ok()
            .flatten()?;
            Some(service.save_preview_png(&snapshot, &picked).await)
        };
        self.run(window, cx, save, |this, saved, _, cx| match saved {
            None => {}
            Some(Ok(())) => this.notify_status("Saved the preview as a PNG.", Tone::Good, None, cx),
            Some(Err(e)) => this.fail(&e, cx),
        });
    }
}
