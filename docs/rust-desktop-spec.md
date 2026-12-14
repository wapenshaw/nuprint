# NuPrint Rust desktop specification

NuPrint is a Rust CLI and one Rust desktop app for Windows, macOS and Linux. The desktop app lives in `apps/desktop` (crate and executable `nuprint-desktop`) and uses GPUI through `gpui-kit` 0.13. Both entry points use the shared Rust printer engine. The Python proof of concept in `poc/python` remains the parity reference for the SC03h protocol.

## Architecture and ownership

```mermaid
flowchart LR
  View[GPUI root view on UI thread] <--> Events[Window event channel]
  Events <--> Service[AppService on Tokio runtime]
  CLI[nuprint CLI] --> Service
  Service --> Store[SQLite and job assets]
  Service --> Render[Rust renderer and PDFium]
  Service --> BLE[Bluetooth LE transport]
  BLE <--> Printer[Supported printer]
```

- `apps/desktop` owns the native window, its single root view entity, UI state and event-channel receiver. The root view and all GPUI entity updates stay on the UI thread.
- `AppService` runs on a Tokio runtime. UI actions call the service without blocking the UI thread; service events are forwarded through a channel and applied by the window. Keep service work and blocking file/render work off the UI thread.
- Native file and save dialogs use `rfd`. The desktop host passes the selected input into Rust; the renderer reads it, builds the canonical preview bitmap and owns all print raster generation.
- Rust owns printer discovery, Bluetooth I/O, protocol framing, queue state and status handling. A preview and the corresponding transmitted page use the same canonical bitmap.
- `crates/nuprint-core` and the protocol, transport and render crates remain independent of GPUI and OS UI APIs. OS-specific behavior belongs at the transport or desktop-host boundary, not in protocol logic.
- `crates/nuprint-cli` calls the same service layer for command-line operations. CLI and desktop service instances do not silently share an in-memory queue.

The key repository areas are `crates/nuprint-protocol` (pure codecs and bitmap types), `crates/nuprint-transport` (BLE and mock transports), `crates/nuprint-render` (text, images and PDF), `crates/nuprint-core` (profiles, service, durable jobs and storage), `crates/nuprint-cli`, and `apps/desktop`.

## Data, identity and multiple windows

The product name is **NuPrint**, the application identifier is `com.nuprint.desktop`, and the desktop executable is `nuprint-desktop`. The data directory preserves the prior installed application's identity:

| Platform | Desktop app data directory |
| --- | --- |
| Windows | `%APPDATA%\com.nuprint.desktop` |
| macOS | `~/Library/Application Support/com.nuprint.desktop` |
| Linux | `$XDG_DATA_HOME/com.nuprint.desktop`, or `~/.local/share/com.nuprint.desktop` when `XDG_DATA_HOME` is unset |

`NUPRINT_DATA` overrides the data directory for development and testing. A Microsoft Store (MSIX) install uses `%LOCALAPPDATA%\Packages\<family>\LocalState`; the Store manages that copy's updates and lifecycle.

A process owns one data directory. Additional running copies use sibling `window-N` directories and title their windows `NuPrint (N)`; they keep separate printer and queue state. Do not put documents, typed text or PDF passwords into job metadata or diagnostics by default. A successful Bluetooth write is not proof that paper output was observed, and a partially transmitted job must not be replayed automatically.

## Printer and rendering contracts

SC03h-specific packet and model values are in [the protocol record](protocol.md); profile matching and evidence rules are in [printer support](printer-support.md). Keep protocol encoding independent of UI code and hardware transports. Unknown devices must not receive print commands. The desktop app and CLI must preserve fresh-status gating, flow-control handling, bounded cleanup and honest uncertain outcomes.

PDFium is staged for packaging in `target/desktop-pdfium` and bundled at the platform-specific location:

| Platform | PDFium location in the installed app |
| --- | --- |
| Windows | Beside the executable |
| macOS | `NuPrint.app/Contents/Resources/pdfium` |
| Linux | `/usr/lib/nuprint-desktop/pdfium` |

Fetch the pinned native PDFium build with `scripts/fetch-pdfium.ps1` or `scripts/fetch-pdfium.sh`; do not commit the binary.

## Builds and release distribution

Run the development app from the repository root with `cargo run -p nuprint-desktop`. The release pipeline packages the desktop executable with `cargo-packager`, builds RPMs with `cargo-generate-rpm`, and creates the Microsoft Store MSIX with `scripts/package-msix.ps1`.

The release assets keep these names:

- `NuPrint_<v>_x64-setup.exe` (NSIS)
- `NuPrint_<v>_aarch64.dmg` and `NuPrint_<v>_x64.dmg`
- `NuPrint_<v>_amd64.deb`
- `NuPrint-<v>-1.x86_64.rpm`
- `NuPrint_<v>_amd64.AppImage`
- `NuPrint_<v>_aarch64.app.tar.gz` and `NuPrint_<v>_x64.app.tar.gz` (macOS updater archives)
- `latest.json` and `SHA256SUMS`

The latest GitHub release publishes a single `latest.json`. The desktop app's `cargo-packager-updater` reads it; compatible older installations also use that manifest. Windows and macOS updates install in place. On Linux, the app links to the release page. The Store-installed MSIX is updated by the Store. CI signs updater artifacts with the pinned Tauri CLI signer and the maintainer's `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets; the public key is `nuprint_core::update::PUBLIC_KEY`.

Linux development builds require GPUI's system libraries, including libxkbcommon-x11, Wayland, Vulkan, fontconfig/freetype, XCB, GTK 3 for native dialogs, D-Bus and BlueZ. See [building from source](building.md) for the Debian/Ubuntu package names and commands.

## Validation status

The Windows GPUI development build was exercised on 2026-12-14. The screen coverage and limits, including the short text transfer to SC03h-3DE8, are recorded in [validation](validation.md). Paper output was not confirmed by the owner. Release installers, in-place upgrades from earlier installations, the updater install flow, macOS and Linux remain unverified for this desktop app. Historical results from earlier desktop implementations are kept only as dated evidence in the validation record.
