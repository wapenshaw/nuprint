<p align="center">
  <img src="apps/desktop/icons/128x128@2x.png" width="112" alt="NuPrint's little printer icon">
</p>

<h1 align="center">NuPrint</h1>

<p align="center">
  Print notes, pictures and PDF pages from your computer to a pocket Bluetooth thermal printer.<br>
  No phone app, no pairing, no printer driver.
</p>

<p align="center">
  <a href="https://github.com/wapenshaw/nuprint/releases/latest"><img src="https://img.shields.io/github/v/release/wapenshaw/nuprint?label=download" alt="Latest release"></a>
  <img src="https://img.shields.io/badge/Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-555" alt="Windows, macOS and Linux">
  <a href="https://github.com/wapenshaw/nuprint/actions/workflows/ci.yml"><img src="https://github.com/wapenshaw/nuprint/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="MIT License"></a>
  <a href="https://opensourcealternative.dev/"><img src="https://opensourcealternative.dev/badges/listed.svg" alt="Listed on Open Source Alternative"></a>
</p>

<p align="center">
  <img src="docs/images/app-text.png" alt="NuPrint's Print page with a note and a heading on the left and its paper preview on the right">
</p>

## What it does

- **Write, open, print.** Type a note with headings, or open a picture or one page of a PDF.
- **See the exact print.** The preview is the bitmap the printer will receive, dot for dot, with a millimetre ruler and a paper estimate. Zoom in and drag it around, and watch the paper feed out as it prints.
- **Talks to the printer directly.** NuPrint finds the printer over Bluetooth LE and sends the job itself. Nothing to install on the printer side.
- **Set up in four steps.** A first-run guide finds your printer, saves it and checks the connection. Nothing prints until you press Print.
- **Everything a keystroke away.** Ctrl+K (⌘K) searches every page, action, printer and setting.
- **A queue you can trust.** Jobs survive a restart, can be cancelled, and are never resent on their own if a transfer was interrupted. A notification says how each job went.
- **See what's going on.** Signal strength while it looks for printers, a tree of a printer's Bluetooth services, and charts of the paper you've used.
- **Private.** Documents never leave your computer, and diagnostics hide device names and job titles unless you include them.
- **Yours to style.** Light or dark, five accent colours or your system's own, and four app icons.

<p align="center">
  <img src="docs/images/app-picture.png" width="49%" alt="A picture dithered for thermal paper, zoomed in on the paper preview">
  <img src="docs/images/command-palette.png" width="49%" alt="The command search open over the Print page, matching darkness and theme commands">
</p>
<p align="center">
  <img src="docs/images/setup-guide.png" width="49%" alt="The setup guide on its Find it step, with a saved SC03h found nearby">
  <img src="docs/images/settings-statistics.png" width="49%" alt="Settings → Statistics with paper used per day and jobs by outcome">
</p>

## Download

On Windows, get NuPrint from the [Microsoft Store](https://apps.microsoft.com/detail/9NW47STT70BG), or with `winget install 9NW47STT70BG`. The Store signs it and keeps it up to date. For every system, the installers are on the [latest release](https://github.com/wapenshaw/nuprint/releases/latest).

| System | NuPrint release asset |
| --- | --- |
| Windows 10 and 11 | `NuPrint_<v>_x64-setup.exe` |
| macOS 14+ on Apple silicon | `NuPrint_<v>_aarch64.dmg` |
| macOS 14+ on Intel | `NuPrint_<v>_x64.dmg` |
| Debian and Ubuntu | `NuPrint_<v>_amd64.deb` |
| Fedora and openSUSE | `NuPrint-<v>-1.x86_64.rpm` |
| Any other Linux (x64) | `NuPrint_<v>_amd64.AppImage` |

The Windows installer needs no admin rights. A Store copy and an installer copy keep separate printers and queues. The desktop app checks for updates when you ask, or at startup if you enable that option. Windows and macOS install updates in **Settings → Updates**; on Linux, the app opens the release page. The Microsoft Store updates its own copy.

NuPrint is one Rust desktop app, built with GPUI, plus the `nuprint` CLI. The desktop app shares its Rust rendering and printer engine with the CLI. Its Windows development build printed to an SC03h on 2026-12-14 and 2026-12-15, and the owner confirmed the strips; release installers, upgrade paths, updater installation, macOS and Linux remain unverified for this app ([validation](docs/validation.md)).

### Signing

Up to 1.6.0 the installers aren't code-signed, so Windows and macOS warn on first launch. From the next release on, the Windows installer is signed as **Open Source Developer Siddharth Abbineni**, though SmartScreen may keep warning until enough people have installed it. The [user guide](docs/user-guide.md#installing) shows how to get past the warning. The [Microsoft Store](https://apps.microsoft.com/detail/9NW47STT70BG) version is signed by the Store and shows no warning; see [Microsoft Store](docs/microsoft-store.md). The Mac apps are not notarized, which needs a paid Apple developer account.

From the next release on, every installer comes with a GitHub build attestation: a signed record that it was built by NuPrint's release workflow from this repository. [Check a download](docs/code-signing.md#check-a-download) shows how to verify one, and the [code signing policy](docs/code-signing.md) has the details.

## Get printing

1. Turn the printer on and close its phone app.
2. In NuPrint, open **Printers**, press **Find printers**, then **Save…** on the printer.
3. Write a note or open a picture or PDF page.
4. Press **Print**.

The [user guide](docs/user-guide.md) covers the queue, advanced printer settings, appearance, updates and troubleshooting.

## Printers

| Printer | Status |
| --- | --- |
| ZEITEL **SC03h** (names starting `SC03h-`) | Hardware evidence exists for prior versions; the current desktop app's Windows development-build test is recorded in [validation](docs/validation.md). |
| 34 models with the same vendor-app settings, such as X2h, X5h, X6h, SC04h, P1 and D1 | Experimental: offered with a badge and a confirmation, not yet tested on hardware |
| Lidl Tronic / SilverCrest **Mini Pocket Printer 5890**, **Luck Jingle S1**, **Seznik MiniX** and **Crafts & Co 3128** | Experimental: they share another [protocol](docs/luckprinter-protocol.md), not yet tested on hardware with NuPrint |
| Lidl Tronic **Mini Pocket Printer 558978**, the newer one, which shows up as `Thermo Printer` | Experimental: it has its own [protocol](docs/thermo-printer-protocol.md), not yet tested on hardware with NuPrint |

Other printers show up as unknown devices and are never sent print commands. If you own one of the experimental models, a [printer report](https://github.com/wapenshaw/nuprint/issues/new/choose) is the fastest way to get it supported. See [supported printers](docs/user-guide.md#supported-printers) for the details.

## Documentation

- [User guide](docs/user-guide.md): installing, printing, the queue, settings and troubleshooting
- [Command line](docs/printer-interaction.md): the `nuprint` tool for scanning, previews and printing
- [Building from source](docs/building.md): development setup, checks and the repository layout
- [Code signing policy](docs/code-signing.md): what is signed and how to check a download
- [All documentation](docs/README.md): architecture, printer protocol, validation records and the roadmap

## Contributing

Bug reports, printer reports and pull requests are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), report security problems as described in [SECURITY.md](SECURITY.md), and follow the [code of conduct](CODE_OF_CONDUCT.md).

## Licence

NuPrint is released under the [MIT License](LICENSE). The bundled Noto fonts are under the SIL Open Font License ([OFL.txt](crates/nuprint-render/assets/fonts/OFL.txt)). PDFium is downloaded at build time under its own licence and is not part of this repository. Installed copies include these licences and those of the libraries NuPrint uses, in the `licenses` and `pdfium` folders.

NuPrint is an independent project, not affiliated with, endorsed by or supported by ZEITEL or the makers of the printers' vendor app. Product names only identify compatible hardware. The printer protocol was implemented independently for interoperability, from hardware observations and analysis of the vendor's Android app; the evidence is in [docs/protocol.md](docs/protocol.md), and no vendor code or app files are included.
