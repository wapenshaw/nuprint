# Building NuPrint from source

NuPrint has one Rust desktop app and a `nuprint` command-line tool. The desktop crate and executable are both named `nuprint-desktop` and live in `apps/desktop`; the app uses GPUI through `gpui-kit`. The Python proof of concept in [`poc/python`](../poc/python) remains the protocol reference.

## Requirements

Use the pinned Rust toolchain from `rust-toolchain.toml`. Windows builds include Microsoft's C++ runtime (`.cargo/config.toml`), so NuPrint starts on PCs that don't have it. A `RUSTFLAGS` variable replaces that setting.

Fetch the pinned PDFium build once before PDF previews or packaging:

```powershell
.\scripts\fetch-pdfium.ps1           # macOS/Linux: ./scripts/fetch-pdfium.sh
```

Linux needs BlueZ and D-Bus, plus GPUI's development libraries for libxkbcommon-x11, Wayland, Vulkan, fontconfig/freetype and XCB. GTK 3 is needed by native file dialogs. On Debian or Ubuntu, install:

```sh
sudo apt-get install build-essential pkg-config libssl-dev bluez libdbus-1-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libvulkan-dev \
  libx11-xcb-dev libxcb1-dev libfontconfig1-dev libfreetype-dev libgtk-3-dev
```

## Run the desktop app

From the repository root:

```sh
cargo run -p nuprint-desktop
```

For UI changes, inspect the affected screens at the default window size. Use the CLI with `cargo run -p nuprint-cli -- --help`.

## Command-line tool

```powershell
cargo run -p nuprint-cli -- profiles
cargo run -p nuprint-cli -- scan                                      # discovery only
cargo run -p nuprint-cli -- diagnose --output output\diagnostics.json  # connects, no paper
cargo run -p nuprint-cli -- inspect --device "X6h-1A2B" --output output\inspect.json # services only

# Preview only: no Bluetooth and no paper
cargo run -p nuprint-cli -- text "Hello!" --preview output\note.png
cargo run -p nuprint-cli -- file picture.png --preview output\picture.png

# These print immediately
cargo run -p nuprint-cli -- test
cargo run -p nuprint-cli -- text "Short note" --size 32 --feed-mm 3
cargo run -p nuprint-cli -- file document.pdf --page 2 --threshold
cargo run -p nuprint-cli -- file photo.png --atkinson
```

Printing commands accept `--device NAME_OR_ADDRESS` (default: first supported printer found), `--darkness light|normal|dark`, `--feed-mm`, `--copies` and `--allow-experimental`. `--preview` without `--profile` renders for the best-supported profile. Exit status: 0 confirmed, 2 sent without printer confirmation, 3 outcome uncertain, 130 cancelled, 1 error. [Printer interaction](printer-interaction.md) explains the commands and options.

## Packaging

The release pipeline uses cargo-packager for the NSIS setup, macOS DMGs, Debian package and AppImage; cargo-generate-rpm builds the RPM. The Microsoft Store MSIX is assembled by `scripts/package-msix.ps1` from the desktop executable and identity in `apps/desktop/msix/`.

Before packaging, stage the platform's PDFium binary and its licence in `target/desktop-pdfium`, and the licences of NuPrint, the Noto fonts, the Lucide icons and the libraries built into the app in `target/desktop-licenses`. For example, on Windows:

```powershell
New-Item -ItemType Directory -Force target\desktop-pdfium
Copy-Item vendor\pdfium\win-x64\bin\pdfium.dll, vendor\pdfium\win-x64\LICENSE target\desktop-pdfium
New-Item -ItemType Directory -Force target\desktop-licenses
Copy-Item LICENSE target\desktop-licenses\NuPrint.txt
Copy-Item crates\nuprint-render\assets\fonts\OFL.txt target\desktop-licenses\Noto-fonts.txt
$Icons = (cargo metadata --format-version 1 --locked | ConvertFrom-Json).packages | Where-Object name -eq gpui-kit-assets
Copy-Item "$(Split-Path $Icons.manifest_path)\LICENSE-LUCIDE" target\desktop-licenses\Lucide-icons.txt
cargo install cargo-about --version 0.9.3 --locked --features cli
cargo about generate --locked --fail -m apps\desktop\Cargo.toml -o target\desktop-licenses\Libraries.txt about.hbs
cargo packager -p nuprint-desktop --release -f nsis
```

`cargo about` collects the libraries' notices from their own files. It stops when a dependency has a licence that [`about.toml`](../about.toml) doesn't list: check that NuPrint may use it before adding it there.

Use cargo-packager's `dmg` format on macOS and `deb,appimage` on Linux:
```sh
cargo packager -p nuprint-desktop --release -f dmg
cargo packager -p nuprint-desktop --release -f deb,appimage
```

Build the RPM separately from the workspace root with cargo-generate-rpm:
```sh
cargo install cargo-generate-rpm --locked
cargo build -p nuprint-desktop --release --locked
cargo generate-rpm -p nuprint-desktop
```

After building, launch the installed app; a development run does not validate bundled PDFium or native packaging. The app loads PDFium beside the executable on Windows, from `NuPrint.app/Contents/Resources/pdfium` on macOS, and from `/usr/lib/nuprint-desktop/pdfium` on Linux.

Build the standalone Windows executable before making an MSIX, then run:

```powershell
cargo build -p nuprint-desktop --release --locked
.\scripts\package-msix.ps1
```

The script requires the Windows SDK (`makeappx.exe`). Partner Center identity values live in `apps/desktop/msix/identity.json`. The Store copy is updated by Microsoft Store and keeps data in its package `LocalState` folder. It does not use the standalone install's data directory.

Release asset names are `NuPrint_<v>_x64-setup.exe`, `NuPrint_<v>_aarch64.dmg`, `NuPrint_<v>_x64.dmg`, `NuPrint_<v>_amd64.deb`, `NuPrint-<v>-1.x86_64.rpm`, `NuPrint_<v>_amd64.AppImage`, `NuPrint_<v>_aarch64.app.tar.gz`, `NuPrint_<v>_x64.app.tar.gz`, `latest.json` and `SHA256SUMS`. See the [desktop specification](rust-desktop-spec.md) for the update and signing contract.

## Test builds

A test build lets someone try a branch, for example on a printer the maintainer doesn't own, without a release. Run the release workflow on that branch with **test** ticked:

```sh
gh workflow run release.yml --repo wapenshaw/nuprint --ref <branch> -f test=true
```

It builds the installers for every system and publishes them as a GitHub pre-release named after the run, such as `test-12`, with `-test-12` in the file names. The app shows its version as `1.6.0+test.12`, also in a diagnostics export.

A test build stays out of everything users get: GitHub's latest release doesn't change, so neither do nuprint.app, `latest.json` and in-app updates, and nothing goes to winget or the Microsoft Store. It uses none of the signing or updater secrets, so the installers are unsigned. Anyone looking at the repository's Releases page can see it.

It installs over an installed NuPrint and uses the same data folder. The app offers the next real release as usual. Delete a finished test build with its tag:

```sh
gh release delete test-12 --repo wapenshaw/nuprint --cleanup-tag
```

## Checks

These run without a printer:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p nuprint-cli -- test --preview output\test-preview.png
git diff --check
```

PDF tests skip themselves if PDFium has not been fetched; CI sets `NUPRINT_REQUIRE_PDFIUM=1` so they fail instead. [Validation](validation.md#routine-offline-checks) adds the Python reference checks, and [CONTRIBUTING.md](../CONTRIBUTING.md) lists what a pull request needs.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/nuprint-protocol` | Pure printer protocol drivers, bitmap types and status decoding |
| `crates/nuprint-transport` | BLE transport and a scriptable mock |
| `crates/nuprint-render` | Text, image and PDF rendering to the print bitmap; bundled Noto fonts |
| `crates/nuprint-core` | Application service, profiles, durable queue and SQLite storage |
| `crates/nuprint-cli` | `nuprint` command-line tool |
| `apps/desktop` | GPUI desktop app (`nuprint-desktop`) |
| `profiles/` | Versioned printer model profiles with evidence |
| `fixtures/` | Golden protocol vectors generated from the Python reference |
| `poc/python` | Original Python/Tk app, kept runnable as the parity oracle ([its README](../poc/python/README.md)) |
| `site/` | Website source and its separate build instructions ([site README](../site/README.md)) |
| `docs/` | Specifications, protocol evidence and validation records ([index](README.md)) |

Coding agents should start with [AGENTS.md](../AGENTS.md). Vendor APKs, decompiled sources, PDFium binaries, logs and build output are excluded from Git.
