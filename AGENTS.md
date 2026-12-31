# Working on NuPrint

## Start here

NuPrint is a Rust desktop app and CLI for Windows, macOS and Linux that print directly to Bluetooth LE thermal printers. The desktop app is built with GPUI; the first supported model is the ZEITEL **lowercase SC03h**, with other models added through protocol drivers and profiles. The original Python app in `poc/python` remains the verified parity reference.

- Read [docs/user-guide.md](docs/user-guide.md) and [docs/app-details.md](docs/app-details.md) for supported behavior and [docs/building.md](docs/building.md) for commands. The guide is published at nuprint.app/guide, so keep it short and about using the app; behavior details go in app-details. Keep [README.md](README.md) a short product page that links to them.
- Read [docs/README.md](docs/README.md) to find product, architecture and printer documentation.
- Follow [docs/rust-desktop-spec.md](docs/rust-desktop-spec.md) and [docs/printer-support.md](docs/printer-support.md). Keep the core independent of the UI framework and OS-specific APIs.
- Use [.claude/skills/sc03h-printer/SKILL.md](.claude/skills/sc03h-printer/SKILL.md) for protocol, Bluetooth, printer diagnosis or hardware validation work.
- The full-app documents also describe planned behavior that does not exist yet. They do not authorize implementing the entire roadmap in an unrelated task.

## Verified baseline

On 2026-10-12, the Python PoC connected to `SC03h-3DE8`, queried firmware `3.0.49`, and printed a 384 × 164-dot text/alignment strip; the owner confirmed correct text and border. Historical Windows, macOS and Linux Rust-app evidence from October 2026 belongs to the former desktop implementation, not the current GPUI app. On 2026-12-14, a Windows development build of the current app was exercised: screens were inspected, and one short text job to `SC03h-3DE8` had ready status before and after transfer, and the owner confirmed the printed strip. On 2026-12-31 an installed 1.6.0 updated itself to the signed 1.6.1 on Windows. macOS and Linux are unverified for the current app. See [docs/validation.md](docs/validation.md).

## Repository map

| Path | Responsibility |
| --- | --- |
| `crates/nuprint-protocol` | Pure: `MonoBitmap` (MSB-first, 1 = black), `PrinterDriver` trait, iPrint 5178 codec/decoder. No I/O |
| `crates/nuprint-transport` | `Transport`/`Link` traits, btleplug BLE backend, scriptable mock. No vendor protocol knowledge |
| `crates/nuprint-render` | Text (bundled Noto fonts), image and PDF (PDFium) → canonical bitmap |
| `crates/nuprint-core` | `AppService`: profiles, sessions, job queue/dispatcher, SQLite store and typed Rust API |
| `crates/nuprint-cli` | `nuprint` CLI over `AppService` (in-memory state) |
| `apps/desktop` | The single GPUI desktop app (`nuprint-desktop`) over `AppService`, with native dialogs and event forwarding |
| `profiles/` | Versioned model profiles (embedded at build time) with verification evidence |
| `fixtures/sc03h` | Golden vectors and verified strip generated from the Python PoC |
| `poc/python` | Python/Tk PoC and fixture generator (`tools/gen_fixtures.py`) |
| `scripts/` | Pinned PDFium download (`fetch-pdfium.ps1` / `.sh`) |
| `site/` | nuprint.app: static site deployed to Cloudflare by `site.yml` and after each release; see `site/README.md` |
| `docs/` | Evidence, operation guide, product and technical specifications |

The app identity is **NuPrint** (`com.nuprint.desktop`). Its data directory is `%APPDATA%\com.nuprint.desktop` on Windows, `~/Library/Application Support/com.nuprint.desktop` on macOS, and `$XDG_DATA_HOME/com.nuprint.desktop` on Linux (default `~/.local/share/com.nuprint.desktop`). `NUPRINT_DATA` overrides the directory. MSIX installs use `%LOCALAPPDATA%\Packages\<family>\LocalState`; additional running copies use `window-N` subfolders and titles `NuPrint (N)`.

`apks/`, `.tools/`, `vendor/`, `target/`, `node_modules/`, `output/`, `.venv/` and Python `build/`/`dist/` are local, ignored artifacts. Never add the vendor APKs, decompiled vendor sources, PDFium binaries, local document content or build binaries to a source commit. A fresh clone should build without the APK or JADX.

## SC03h protocol invariants

These apply to SC03h, not every future printer. Other models have independent capability/settings/status definitions; never widen the SC03h matcher as a shortcut to multi-model support.

- `SC03h-` and `SC03H-` are different profiles. Do not broaden model matching or reuse heat values without evidence.
- Settings an owner edits in Printers → Advanced become that printer's own custom profile ([rules](docs/printer-support.md#settings-edited-on-this-computer)). Keep the identity keys (`id`, `protocol`, `match`) locked, keep custom profiles out of discovery, and never rate them above Experimental or copy verification into them. They do not change the SC03h values above.
- This unit advertises **AF30** but exposes print service **AE30**. Name discovery followed by GATT verification is intentional.
- Write to **AE01**; subscribe to **AE02/AE04**. Require a fresh valid A3 status before a print.
- Frames use `51 78`, uint16 little-endian payload length, CRC-8 polynomial `07` over payload only, and `FF` terminator.
- Raw A2 rows are 384 dots / 48 bytes, **LSB-first, 1 = black** on the wire. `MonoBitmap` is MSB-first; the iPrint driver reverses each byte. Keep `tests/python_parity.rs` passing.
- Normal image heat is **5000**, speed parameter **10**, chunk cap **180 bytes**, additionally bounded by negotiated write size. These values live in `profiles/sc03h-iprint-384.json`.
- Extra trailing feed is configurable from 0–12 nominal mm; 12 preserves the verified two 48-step A1 commands, while zero omits post-image feed. BD controls speed, not feed distance. Reduced-feed physical calibration is pending; preserve fresh status/cleanup at zero. Other models need independent feed scales and bounds.
- Queue state is the safety net. A job is claimed durably (`Store::claim_queued`) before any Bluetooth I/O, cancel is a checked transition, and one process owns a data folder (`state.lock`; extra desktop windows use `window-N` folders). Never store typed text or PDF passwords with a job, and wrap any printer name or title in a log line with `private()` so diagnostics can redact it.
- Honour AE pause/resume, maintain pacing and always disconnect on completion, failure or cancellation.
- A successful BLE write is not proof of paper output. Preserve honest completion wording and do not automatically replay partially sent jobs: a failure after print bytes were sent is **uncertain**, and jobs active at restart become uncertain.

Consult [docs/protocol.md](docs/protocol.md) before changing these values. Record whether new information is APK-derived, observed on hardware, inferred, or proposed.

## Development and verification

Codex has a project-scoped `rust_lsp` MCP server (Serena backed by rust-analyzer).
Read its `initial_instructions` once when first using it in a session.
Use its symbol overview, symbol lookup, references and diagnostics when they help
with Rust navigation; use the usual Codex tools for edits. Read
[docs/codex-rust-lsp.md](docs/codex-rust-lsp.md) for setup and reconnect instructions.
The server is limited to navigation/diagnostics and does not replace Cargo checks.

Claude Code uses the native `rust-analyzer-lsp@claude-plugins-official` plugin,
enabled in `.claude/settings.json`. Use its `LSP` tool for Rust navigation when
helpful; see [docs/claude-rust-lsp.md](docs/claude-rust-lsp.md) for installation,
verification and restart instructions. Cargo checks remain required.

Run from the repository root:

```powershell
.\scripts\fetch-pdfium.ps1          # once; PDF tests and PDF preview need it
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo run -p nuprint-cli -- test --preview output\test-preview.png
git diff --check
```

The desktop app is a default workspace member. Use `cargo run -p nuprint-desktop` to run it directly.

For UI changes, run `cargo run -p nuprint-desktop` and inspect the changed screens at the default window size. The app has one root view entity on the UI thread; `AppService` runs on Tokio, and service events reach the window over a channel. Native file dialogs use `rfd`. Rust owns canonical rendering and printer I/O, and `btleplug` provides BLE only. Validate packaged Bluetooth and native rendering on each claimed OS/model; a library's platform support is not device-level evidence.

For protocol changes, regenerate fixtures only from the Python PoC (`poc/python/tools/gen_fixtures.py`) when the reference behavior itself changes. For packaging changes, build with cargo-packager or cargo-generate-rpm as appropriate, then launch the installed app; a development run does not validate bundled PDFium or native packaging.

No hardware is needed for the automated suite. CLI `scan` and `diagnose` and the app's **Check connection** do not print. CLI `test`, `text` and `file` print immediately unless `--preview` is provided. Respect existing user authorization for physical tests; if the current task is only documentation or offline development, do not consume paper. Do not repeatedly ask for permission already granted for the same action.

## Scope and collaboration

- V1 covers direct Bluetooth printing from the app and CLI, including NuPrint's own job queue. Windows system-printer/Print-dialog integration is deferred beyond V1. Its [future-work research](docs/future/windows-printing.md) is not an implementation requirement; revisit it only for a separately requested task.
- Keep changes scoped to the user's request. Do not silently install a printer queue, start a background service or alter Bluetooth/print settings.
- Keep the product name NuPrint and the `nuprint-*` crate names consistent. Do not add features to the Python PoC; keep it runnable as the parity reference.
- Read `git status` before edits. If another session changes the same files, reconcile ownership before replacing its work.
- Do not spawn subagents unless the user or another applicable instruction explicitly authorizes delegation.
- Commit source and documentation when asked; check staged paths and whitespace first. Pushing, publishing or releasing requires the corresponding instruction.
- Update current-behavior docs alongside behavior changes. Keep proposed architecture clearly marked as planned.

## Commits, pull requests and releases

- Never commit to `master`; a ruleset only lets it move through a rebased pull request with code-owner approval and passing CI. Branch as `<type>/<kebab-summary>`.
- Conventional Commits: `<type>(<scope>): <subject>`, imperative, lowercase, no trailing period, 72 characters at most. Types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `ci`, `chore`; scope is a crate or area, or `deps`. The body says why. One logical change per commit, never a co-author trailer, and no "Generated with" line in commits or pull request bodies.
- Pull requests are rebased, never squashed or merged, so each commit subject becomes a changelog line; `feat`, `fix`, `perf` and `refactor` are the visible ones. The body follows `.github/pull_request_template.md` with only true checklist items ticked.
- release-please (`release-please-config.json`, `.release-please-manifest.json`) owns versions, tags and `CHANGELOG.md`. Its release pull request bumps only `Cargo.toml` and `Cargo.lock`, so never edit any of them by hand. Its pull request is opened by `github-actions[bot]`; the maintainer merges it through the admin bypass. Merging tags `vX.Y.Z` and opens a draft release; `.github/workflows/release.yml` builds `NuPrint_<v>_x64-setup.exe`, `NuPrint_<v>_{aarch64,x64}.dmg`, `NuPrint_<v>_amd64.deb`, `NuPrint-<v>-1.x86_64.rpm`, `NuPrint_<v>_amd64.AppImage`, `NuPrint_<v>_{aarch64,x64}.app.tar.gz`, `latest.json` and `SHA256SUMS`. It signs updater files with the maintainer's `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets; CI uses the pinned Tauri CLI signer only for those signatures, and the public key is `nuprint_core::update::PUBLIC_KEY`. The latest release's single `latest.json` is used by the desktop updater and compatible older installations. Once published, it submits the release to winget and the Microsoft Store when their secrets are set ([winget](docs/winget.md), [Microsoft Store](docs/microsoft-store.md)). A manual run of that workflow with a tag rebuilds an existing release; with `test` ticked it publishes the branch's unsigned installers as a `test-<run>` pre-release that the site, updater, winget and Store ignore ([test builds](docs/building.md#test-builds)).
- CI (`.github/workflows/ci.yml`) checks pull requests only; on `master` it just compiles, when dependencies, the toolchain or the workflow change, to fill the cache that pull requests read. It runs on its own only for the maintainer's (`wapenshaw`) pull requests; everyone else's waits at the fork-run prompt or at the `Approval` job's `ci-approval` environment. Never start a workflow (a manual run, a pushed tag or a pull request) unless the maintainer asks for it; check locally first.
- The release workflow signs the Windows app, uninstaller and installer with the maintainer's Certum certificate when `CERTUM_CERT_SHA1` is set in the `windows-signing` environment, which only `master` can use ([setup](docs/code-signing.md#windows-certificate)). Releases are signed from 1.6.1 on. macOS builds are signed ad hoc; notarization is tracked in [docs/backlog.md](docs/backlog.md).
