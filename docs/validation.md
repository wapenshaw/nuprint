# Validation and release plan

NuPrint's current desktop app is the Rust/GPUI app in `apps/desktop`; the Python app in `poc/python` remains the protocol reference. Earlier results from the former Tauri app and former Slint app are retained below as historical evidence, not current-app verification. Multi-model acceptance follows [printer-support.md](printer-support.md).

## Current status

| | Status (2026-12-14) |
| --- | --- |
| Rust engine | SC03h packets match the Python reference byte-for-byte on 40 golden job vectors. 223 offline Rust tests pass, including 18 doctests (2026-10-29, with PDFium required). |
| Former Tauri app (Windows, 2026-10-12) | Found SC03h-3DE8 and read firmware 3.0.49 with ready status. Sent two short text jobs; the printer reported ready after each and the owner reported them working. Historical result; not evidence for the current desktop app. |
| Former Tauri app (macOS, 2026-10-13) | Bluetooth permission prompt, discovery and four short text transfers to SC03h-3DE8 (development build and packaged debug app, Apple silicon); ready status after each, owner reported them working. Historical result; not evidence for the current desktop app. |
| Review fixes (2026-10-29) | The owner ran the non-printing checks for the review fixes in the former Tauri app and former Slint app on Windows: edited settings and their limits, a connection check racing an edit and a removal, cancelling a connection, redacted diagnostics and the queue. All were reported working at the time. No paper was used, and which Bluetooth stage a cancellation interrupted was not observed. |
| Follow-up plan (Windows, 2026-10-29) | After the core and former Slint app module splits, the owner ran non-printing checks in the former Slint app and former Tauri app: opening a PDF, switching printers, editing printer settings, holding, resuming and cancelling a queued job, diagnostics and connection checks. Both were reported working at the time. The former Slint app settings pages did not scroll with the mouse wheel outside the activity log; that issue was fixed then. The former Tauri app window was black on its first start and fine after a restart; not reproduced. |
| Cancelling a connection (former Tauri app, Windows, 2026-10-29) | `cancel_connect` (below) against SC03h-3DE8, dev build, no print data. Eleven connections cancelled part-way, from 56 ms to 2 s into a 1.1 to 2.1 s connection, so both while the link was being established and during service discovery: each returned within 13 ms and the next connection check reported ready. Cancelling a search for the printer 100 ms in left the next Windows scan hearing nothing at all for 30 s, so its check failed, in 5 of 10 tries; a scan that hears nothing for 2 s is now restarted, and with that all 12 tries passed (the restart fired in 6). No paper was used. |
| Former Slint app | Used for the checks above (Windows development build). A Windows installer was built locally and the unpacked release app found its bundled PDFium. The release workflow built macOS and Linux packages in run 40918957422 (commit `b2acb5d`); none of the former app's packages was installed and tested with a printer. |
| Release installers (historical) | The v1.0.0 packages were built and their checksums and `.deb` contents checked. On 2026-10-29 the owner installed the former Tauri app's Apple silicon DMG from a build-only release run (run 40918957422, commit `b2acb5d`) and printed on SC03h-3DE8; the owner reported it working. Gatekeeper blocked its first launch as unsigned until it was allowed under Privacy & Security → Open Anyway. The former Slint app had a preview DMG; the Intel DMG, NSIS installer and `.deb` had not been installed and tested with a printer. On 2026-10-31 the release workflow's Linux packaging steps were run locally in an Ubuntu 22.04 container. They made an `.rpm` and two AppImages with PDFium inside. The `.rpm` installed on a Fedora 44 container and its libraries resolved. The owner installed that RPM on Fedora 44 (GNOME on Wayland) and reported that it installed and printed normally on SC03h-3DE8. The owner then opened the former Tauri app's AppImage on the same machine and reported that it printed on SC03h-3DE8. The former Slint app's AppImage was not opened on a desktop. None of this verifies the current desktop app's release packages. |
| Updates (historical, 2026-10-30) | Update checks and screens were covered by offline tests. The release workflow's manifest script was run on sample files, and a signature from the Tauri signer was verified with the former Slint app updater's verifier. No update was installed; an actual release manifest was needed. In-place installation was untested on every system, and the former Slint app's Updates screen had not been inspected. On Windows a failed install left the queue stopped before the installer started; the app told the user to restart NuPrint before printing again. |
| Desktop app (Windows dev build, 2026-12-14) | In light mode, inspected the text workspace; PNG image workspace; two-page PDF workspace and page switch; test-pattern preview; fit width; printer menu; queue drawer (hold/resume, finished job, Clear history dialog); Settings → Printers (scan including unknown devices, saved-printer row, Advanced and Remove dialogs); Appearance; Updates (check failed because no `latest.json` for this app existed yet); and Diagnostics. In dark mode with a changed accent, inspected Appearance, the PDF workspace, Advanced, Remove, Inspect, Save and the queue. With SC03h-3DE8 the app scanned, inspected services, saved the printer and checked connection (ready, firmware 3.0.49), then sent one short text job with ready status before and after; the owner confirmed the "Hello from NuPrint!" strip printed. After the Tauri app was removed and the preview moved to drawing the print bitmap directly, the text and image previews, **Export profile…** in Advanced (wrote a complete profile file) and a second running copy (titled NuPrint (2), using a `window-2` data folder) were checked on Windows; no paper was used. The workflow's Windows steps were also run locally: a release build, `cargo packager -f nsis`, a silent per-user install into `%LOCALAPPDATA%\NuPrint` (the executable with `pdfium\pdfium.dll` beside it), a PDF preview from the installed app with its own data folder, and a silent uninstall. Release-workflow installers, upgrades from earlier Tauri installs, updater installation, macOS and Linux are unverified. |
| Fluent redesign (Windows dev build, 2026-12-15) | Windows 11, 125 % scaling, light and dark. Inspected the Print, Queue, Printers and Settings pages at the default size, the printer menu, the Remove dialog (dismissed), fit width, opening a JPEG with the pink accent, Ctrl+1–4 and Ctrl+Tab. The title-row pin set and cleared the window's topmost style, and the Appearance switch followed it; the close button saved the window's bounds and the next launch reopened at a changed saved position. With SC03h-3DE8 the app scanned, saved the printer and checked the connection (ready, firmware 3.0.49); nothing was printed. Not checked: dropping files on the window, reduced motion, maximize and snap layouts, whether the Mica backdrop is drawn, macOS and Linux. |
| Showcase features (Windows dev build, 2026-12-15) | With SC03h-3DE8 saved, one test-pattern strip (one copy) was sent from the Print page; the app reported the transfer complete with the printer ready, and the owner confirmed the border and patch printed correctly. Screens for the setup guide, command search, Inspect, Statistics and Appearance were captured with a separate data folder and demo jobs. Not checked: macOS, Linux and packaged installers. |
| Former Tauri app (Linux, 2026-10-31) | The owner reported the former app working as expected on Linux with SC03h-3DE8, with no issues ([below](#linux-2026-10-31)). This is historical hardware evidence, not validation of the current desktop app. |
| Windows code signing (2026-12-31) | Build-only release run 52956349024 (commit `4fa695d`) signed the app, uninstaller and installer with the project's Certum certificate. On a Windows 11 PC, `signtool verify /pa` accepted all three, each with a timestamp. The installer was unpacked, not installed. |
| Release 1.6.1 (2026-12-31) | Release run 52989964541. The published checksums match, the Windows app, uninstaller and installer are validly signed and timestamped, and the Windows and macOS installers contain every licence. The other packages' contents were checked in build-only run 52987132549. |
| In-app update (Windows 11, 2026-12-31) | An installed 1.6.0 updated itself to 1.6.1 from **Settings → Updates** five times, with a copy of real app data. Four updates finished in under 4 s and reopened NuPrint. In the first, the installer could not open `nuprint-desktop.exe` for writing; **Retry** finished it. What held the file is unknown: it was free two minutes later. Not checked: macOS. |
| Release 1.6.2 (2026-12-31) | Release run 53022456165. The published checksums match, the Windows installer's build provenance and signature are valid, and the update manifest lists every platform. |
| No Visual C++ runtime (Windows Sandbox, 2027-01-01) | Windows 11 26100 without `VCRUNTIME140.dll` in System32. 1.6.1 installed but failed to start with "VCRUNTIME140.dll was not found". The published 1.6.2 installed, started and showed a PDF preview. Not checked: Bluetooth, which Sandbox does not have, and the Microsoft Store copy. |
| btleplug 0.13.7 (Windows CLI dev build, 2026-12-31) | SC03h-3DE8 found, connected and ready with firmware 3.0.49. One test strip was sent, the printer reported ready, and the owner confirmed it came out complete. |
| Python PoC (Windows) | Owner-confirmed correct 384 × 164-dot text strip on SC03h-3DE8. |
| Other models | 34 **experimental** profiles for models whose vendor-app settings are identical to the SC03h (for example X2h, X5h, X6h, X7h, X103h, SC04h, P1, D1). None has been tested on hardware. |
| 5890, Luck Jingle S1, Seznik MiniX, Crafts & Co 3128 (2026-12-31) | **Experimental** profiles with their own [protocol](luckprinter-protocol.md). Tested offline against simulated printers: activation, credits, packet limit, both raster sizes, status gating and a stalled transfer. No hardware test; [what to check](luckprinter-protocol.md#to-check-on-hardware). |
| Lidl Tronic 558978, `Thermo Printer` (2026-12-31) | **Experimental** profile with its own [protocol](thermo-printer-protocol.md). For the picture in another project's recording of the official app, the driver produced the same packets and job commands. Tested offline against a simulated printer: handshake, dropped and resent packets, open lid, a printer that stops or ends early, a connection with small writes, and the printer's address staying out of diagnostics. No hardware test; [what to check](thermo-printer-protocol.md#to-check-on-hardware). |

## Existing evidence

Baseline source: the Python PoC as of 2026-10-12 (pre-release history).

| Area | Result | Scope |
| --- | --- | --- |
| Offline suite | 30 tests passed | Packet vectors, CRC, raster polarity/order, decoding, model heat/feed sequence, bounds, image/PDF conversion and mocked BLE behavior |
| Dependency resolution | `uv lock --check` passed | Lock consistent with declared dependencies |
| Discovery | SC03h-3DE8 found | Name scan; advertisement AF30 |
| GATT | Connected and enumerated | AE30, AE01 write, AE02/AE04 subscribe |
| Device/status | Valid replies | Firmware 3.0.49; ready before/after transfer |
| Physical print | Owner confirmed correct text and border | One short 384 × 164-dot strip |
| Source GUI | Opened, preview inspected, connection check returned ready | Default-size Windows window and background BLE operation |
| Packaged GUI | EXE launched and window inspected | Local Windows x64 build; not a clean-machine matrix |

The 30-test result is a dated baseline, not a fixed expected count for future development. Buffer-full and fault handling currently have simulated tests; real fault scenarios below remain unverified unless a later result is recorded.

## Routine offline checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p nuprint-cli -- test --preview output\test-preview.png

# Python reference, from poc\python
uv sync --extra dev --locked
.\.venv\Scripts\python.exe -m pytest -q
git diff --check
```

Use synthetic inputs, golden frames and captured non-sensitive status replies. Offline tests must not scan Bluetooth, connect to a live printer or consume paper. Tests for new behavior should check observable requirements, not merely reproduce implementation formulas.

## Target automated coverage

The workspace has locked Rust tests, formatting/Clippy, profile validation and Python-generated golden vectors. Keep the Python oracle for regenerating vectors when reference behavior changes.

| Area | Required cases before releasing that feature |
| --- | --- |
| Protocol | Known command frames, CRC check vector, fragmented/concatenated replies, malformed lengths/CRC, unknown opcodes, black/white/edge pixels |
| Transport | Negotiated chunk limit, explicit write mode, disconnect cleanup, fresh status, paper/heat faults before/during transfer, buffer pause/resume and timeout, cancellation while blocked |
| Discovery | Exact model distinction, AF30 advertisement, duplicate names/OS identities, unsupported GATT service, ambiguous profiles, missing required notify characteristic |
| Multiple models | Profile revisions, second width/bit-order/status policy, rerender on profile switch, capabilities hiding unsupported options, no probing writes to unknown devices |
| Rendering | EXIF rotation, alpha-white composition, aspect ratio, long words, line wrapping, supported glyphs/shaping, dithering/threshold, source and decoded-size limits |
| PDF | Page ranges/order, invalid selection, corruption, passwords, page rotation, forms where supported, oversized dimensions and native-resource cleanup |
| Queue | Atomic admission, snapshot isolation, sequential dispatch, cancel in each phase, crash/restart recovery, no automatic replay, stale events, retries create a new attempt |
| Persistence | Schema migrations/rollback, missing assets, content hashes, quota/retention, out-of-disk handling, deterministic design round trips |
| UI | Main-thread access, stale-render rejection, controls enabled correctly, error paths, dirty preview and source changes, close while printing |
| CLI handoff | Caller access control, framing/version mismatch, malformed/bounded input, job-ID mapping, duplicate submission protection, unavailable worker |

## Physical validation matrix

Run the smallest applicable physical case when hardware work is authorized. Record paper output separately from transport/status results. Do not perform the entire matrix for every source edit.

| Case | Synthetic input / procedure | Pass criteria | Current evidence |
| --- | --- | --- | --- |
| Basic note | Short text, numbers, left/right labels and border | Legible, correct orientation/alignment | Verified |
| Raster bit order | Black pixels at x=0, 7, 8, 383 plus asymmetric markers | Correct columns and edges | Golden tests; dedicated physical pattern pending |
| Photos | Small gradient and synthetic grey image | Recognizable shading, no dropped bands | Pending |
| PDF range | Three numbered pages; select 1 and 3 | Exactly selected pages, correct order | Pending feature |
| Repeated jobs | Five separately submitted short numbered notes | No mixing, loss or duplicates | Pending |
| Long page | Gradually increase toward 4000 rows | No missing rows/buffer overrun; length measured | Pending |
| Trailing feed | Same short end-marked raster at default 12 mm, then selected reduced/zero feed | Measure blank advance and last-line accessibility; raster remains identical; distinguish margins and head-to-exit distance | Original feed used in verified strip; reduced/zero physical measurement pending |
| Pause/resume | Record natural AE flow notifications on a bounded job | Sender pauses and resumes without loss | Mocked only |
| Paper/lid fault | Query a naturally safe unloaded/open state; restore before test | Blocks transfer; actionable status; recovers after correction | Mocked only |
| Connection loss | One short synthetic job with controlled loss | Reports uncertain outcome; never auto-replays | Pending |
| Cancel | Cancel a bounded long synthetic job | No new writes after cleanup; buffered remainder explained | Mocked cleanup only |
| Heat/power fault | Observe only if encountered naturally | Clear state and no continued print writes | Mocked only; do not induce overheating |
| QR/barcodes | Several specified module widths/quiet zones | Repeated successful scans from printed paper | Pending feature |

Keep roll and heat settings within the verified profile. Do not deliberately exhaust the battery or overheat the head to fill a checklist.

## GUI and packaging release checks

- Inspect text and file modes at default/minimum window sizes and 100/150/200% DPI. Check preview scrollbars, progress, error text, Print and Cancel visibility.
- Exercise keyboard navigation and readable focus indicators; validate screen-reader behavior before claiming accessibility support.
- Build from a clean clone using the lock file. The APK, `.tools/`, system Java and existing build outputs must not be required.
- Launch the packaged app on the supported Windows x64 matrix, including a PC without separately installed Python. Exercise BLE, PDF and image paths to catch bundled native-library/import issues.
- Check cancellation and exit while connecting/transferring; verify Bluetooth becomes available to a new session afterwards. For the connecting half without printing, run `cargo run -p nuprint-cli --example cancel_connect` with the printer on: it times one connection, cancels six more at 5 to 95% of that time, then cancels six searches for the printer 100 ms in, and runs a connection check after each. It reports any cancel that came too late to test anything. Nothing sends print data.
- Verify log rotation, source-content exclusion, diagnostics export, storage quota and retention behavior as implemented.
- For installers, test install/update/uninstall and preservation of user designs. Verify actual signing status and include third-party notices.

For the Rust release additionally:

- Validate a packaged SC03h short print on Windows 11 x64, macOS 14+ Apple Silicon and Ubuntu 24.04 x64 before claiming those initial targets. Record adapter/firmware and actual OS builds.
- Exercise macOS Bluetooth denial/regrant and opaque device identity; Linux BlueZ permissions and X11/Wayland; Windows adapter off/on. Never require the ordinary Linux app to run as root. Check the write size on a real BlueZ stack: rbaron's `catprinter` had to force an MTU exchange because its Python library reported a fixed 23, while btleplug reads BlueZ's `MTU` characteristic property (only on newer BlueZ versions; unverified here) and otherwise NuPrint uses the safe 20-byte size. Record the negotiated size from the diagnostics log, and whether a long job is noticeably slower on a stack that falls back.
- Test sleep/wake, app restart and unexpected disconnect on each backend. Use transport-reported or conservatively bounded write sizes rather than assuming the Windows negotiated size everywhere.
- Run PDF/image/text paths from a clean native package with no Python runtime; include native PDFium, fonts and licenses.
- Add a second physical printer through the driver/profile interfaces and record every advertised capability on its own support matrix. A fake profile is not hardware evidence.
- Compare identical canonical raster inputs against Python SC03h packet fixtures; separately review changed text/PDF renderer output.
- Exercise the native macOS UI directly; a successful build is not UI validation.

## Feed-control update (2026-10-12)

Offline suite: 46 tests passed after adding feed bounds, zero/reduced/default packet checks, unchanged raster checks and simulated transport verification of ready polling without feed. Invalid feed is rejected before opening Bluetooth. No physical print was performed for this update; do not treat packet tests as proof of reduced-feed paper output. The preceding 30-test table remains the historical baseline.

Former Tauri app GUI: feed values, length estimate, mocked Print handoff and invalid-input rejection checked without Bluetooth. Default/minimum window layouts were inspected. The Windows executable was rebuilt and launched; packaged feed control was visible. This is historical Windows UI/package evidence, not current-app, cross-platform or reduced-feed hardware validation.

## Rust workspace (2026-10-12)

Historical evidence from the former Tauri app. Pre-release working tree, workspace version 0.2.0, Rust 1.98.0, Windows 11 Pro 10.0.26300.

| Area | Result | Scope |
| --- | --- | --- |
| Rust tests | 147 passed (2026-10-13) | Protocol unit tests (11); Python parity (3 tests covering CRC/commands, captured replies and all 40 job vectors byte-for-byte); render text/image/PDF (13/19/7, PDF with the pinned PDFium); core unit tests (57: profiles including the experimental copies, prefix overlap and ordering, store, migrations including the schema 1 → 2 upgrade, jobs); service flow with a simulated SC03h-family printer (35: status gating, faults, pause/resume, disconnect → uncertain, cancel, restart recovery, idempotency, retry, failed checks logged, experimental opt-in, edited settings reaching the wire bytes and surviving restart/reset, locked identity and 18 certain-to-break values refused by name, profile export); transport (1); CLI (1: report name masking) |
| Lint | `cargo fmt --check` and `clippy -D warnings` clean | Whole workspace including the desktop host |
| Frontend | `tsc` passed; 41 Vitest tests passed | Mock backend; not native app behavior |
| Python PoC | 46 tests passed after moving to `poc/python` | Unchanged reference behavior |
| CLI previews | `test`, `text`, `file` (PNG) previews written; bad `--feed-mm`/`--copies` rejected before rendering | No Bluetooth |
| Former Tauri app development build | Window launched via `npx tauri dev`; owner-driven session below | Historical debug build, not packaged |
| Discovery/check | SC03h-3DE8 found and saved; firmware 3.0.49; status ready; write AE30/AE01, chunk 180 bytes (link limit 509) | Read-only check, no paper |
| Print transfer | Two short "Hello from NuPrint!" text jobs, 4770 and 4760 bytes: fresh ready status before sending, ready after, clean disconnect, recorded as "Transfer complete · printer reports ready" | Started by the owner from the GUI; owner reported the prints working (no detailed paper inspection recorded) |

Not validated for the former Tauri app in that 2026-10-12 evidence: detailed paper inspection, packaged installers (bundled PDFium), pictures/PDF on paper, long jobs, real pause/resume, faults, cancellation during a transfer on hardware and reduced-feed calibration. These results do not establish current-app verification.

## macOS (2026-10-13)

Historical evidence from the former Tauri app. Pre-release `macos-support` branch, workspace version 1.0.0, Rust 1.98.0, Node 26.10.0. Mac16,7 (Apple silicon), macOS 27.0.1 (26A434), Bluetooth chipset BCM_4388C2 (PCIe).

| Area | Result | Scope |
| --- | --- | --- |
| Offline checks | `fmt`/`clippy -D warnings` clean; 137 Rust tests and 38 Vitest tests passed | Includes the new inspection, busy-message and permission tests |
| PDFium | `fetch-pdfium.sh` fetched and verified `mac-arm64`; the 7 PDF render tests passed | Not printed on paper |
| Bluetooth permission | Dev build launched from a terminal multiplexer whose daemon has no app bundle: no prompt, scans found 0 devices silently (now reported as missing permission). Dev build under Ghostty: prompt for Ghostty, allowed. Packaged debug `NuPrint.app`: prompt named NuPrint on first Find printers, allowed | Denial and regrant through System Settings not yet exercised on hardware |
| Discovery/inspection | SC03h-3DE8 found and saved (Experimental at the time); inspection listed 2 services; write AE30/AE01, chunk 180 bytes (link limit 182) | Before the fix, a second inspection failed with "not found" because btleplug drops the peripheral after a disconnect; fixed on that branch |
| Print transfer | Four short "Hello from NuPrint!"/"MAC TEST" text jobs, 6618–8522 bytes: three from the dev build, one from the packaged debug `.app` (bundled PDFium). Each had a fresh ready status (00) before sending, ready after, a clean disconnect and "Transfer complete · printer reports ready" | Started by the owner from the GUI; owner reported the prints working (no detailed paper inspection recorded) |
| Connection check | Not run on macOS; firmware not read here (3.0.49 on Windows for the same unit) | |

The first scan right after granting permission in the packaged app found 0 devices; the next scan found the printer. Not yet reproduced or explained. Not yet validated on macOS: Check connection and firmware, Intel Macs, a signed/notarized release build, permission denial/regrant on hardware, pictures/PDF on paper, long jobs, real pause/resume, faults and cancellation on hardware. The SC03h profile's `verified_basic` level on macOS rests on these four owner-reported short text prints, one from a packaged debug build.

## Linux (2026-10-31)

Historical evidence from the former Tauri app. The owner tested that former app on Linux with the same unit, SC03h-3DE8, and reported everything working as expected, with no issues. The distribution, build (development or `.deb`), Bluetooth stack, negotiated write size and firmware were not recorded. This is historical evidence only; it does not establish current-app validation. Not recorded then: those details, BlueZ permissions, X11 and Wayland, pictures/PDF on paper, long jobs, faults and cancellation on hardware.

The same day, on Fedora 44 x64 with BlueZ 5.87 and the former Tauri app development build (workspace 1.1.0), the default dual-mode adapter could not connect. Observed on hardware: BlueZ listed SC03h-3DE8 with Classic serial, headset and A2DP profiles as well as `af30`; `Device1.Connect` (what btleplug calls) went over Classic, the printer refused A2DP (`Connection refused (111)`) and BlueZ answered "No more profiles to connect to", so no GATT services appeared. Removing the pairing and discovering the printer with an LE-only `bluetoothctl` scan did not change this. With `ControllerMode = le` in `/etc/bluetooth/main.conf`, the CLI `diagnose` found AE30 (AE01 write, AE02/AE04 notify), firmware 3.0.49 and ready status, and the app's Check connection passed. The app then sent the test pattern (9866 bytes, chunk 180, link limit 509) with ready status before and after and a clean disconnect; the owner reported it printed. With the adapter back in dual mode and `Experimental = true`, BlueZ offered `Bearer.LE1.Connect` and `PreferredBearer` only after hearing the printer over LE; a scan that found it by Classic inquiry left only `Bearer.BREDR1`. With NuPrint's LE connection (`fix/linux-le-bearer-connect`), the CLI `diagnose`, run after removing the device from BlueZ, listened over LE, connected through `Bearer.LE1`, found AE30 and read firmware 3.0.49 and ready status, without pairing. A build that skipped `Bearer.LE1` connected through `PreferredBearer` with the same result, and BlueZ's value (`last-used`) was restored. No paper was used for these checks. The owner's Check connection and a "Hello from NuPrint!" note (6618 bytes) from the app then went through `Bearer.LE1` with ready status before and after.

After the owner paired the printer from GNOME Settings (BlueZ: paired, bonded and trusted over Classic), two more notes went through `Bearer.LE1` with ready status before and after, but LE stayed connected after each job: `Device1.Disconnect` drew "No matching connection for device" from BlueZ. NuPrint now also calls `Bearer.LE1.Disconnect`; with it the CLI `diagnose` left LE disconnected, and about 10 s later BlueZ reconnected LE by itself with no NuPrint process connecting, which is BlueZ reconnecting a paired, trusted device.

## Evidence record format

Add dated entries with:

```text
App commit / package version:
OS edition and build / Bluetooth adapter:
Printer name / firmware / profile:
Scenario and authorization scope:
Synthetic input ID, raster dimensions and SHA-256:
Settings, page order and copy count:
Transfer result / status / flow notifications:
Physical observation (who confirmed it):
Pass, fail or unverified; remaining limits:
```

Keep local captures and diagnostic files in ignored `output/`. Commit concise non-sensitive findings and fixtures when useful. A fixture cannot establish physical success on a different firmware or printer model.
