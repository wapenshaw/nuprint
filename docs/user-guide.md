# NuPrint user guide

How to install NuPrint, print with it and fix common problems. For how the app behaves in more detail, see [app details](app-details.md); for the command-line tool, see [printer interaction](printer-interaction.md).

## Supported printers

- **SC03h** (lowercase, names starting `SC03h-`): verified on Windows, macOS and Linux.
- **Experimental models** haven't been tested with NuPrint. Most have the same settings as the SC03h in the vendor's phone app; the Lidl Tronic / SilverCrest **Mini Pocket Printer 5890**, **Luck Jingle S1**, **Seznik MiniX** and **Crafts & Co 3128**, and the newer Lidl **Mini Pocket Printer 558978** (`Thermo Printer`), follow what other open-source projects found out about them. NuPrint shows them with an **Experimental** badge and asks you to confirm before you save one. If you try one, print the **Test pattern** (under **What to print**) and share a photo of the strip with a diagnostics export, so reports from different printers can be compared.
- **Everything else** shows up as an unknown device, and NuPrint never prints to it.

## Installing

On Windows, the easiest way is the [Microsoft Store](https://apps.microsoft.com/detail/9NW47STT70BG), or `winget install 9NW47STT70BG` in a terminal: the Store copy is signed, so Windows doesn't warn about it, and the Store keeps it up to date. For every system, the installers are on [Releases](https://github.com/wapenshaw/nuprint/releases).

| System | File |
| --- | --- |
| Windows 10/11 (x64) | `NuPrint_<version>_x64-setup.exe`, no admin rights needed |
| macOS 14+, Apple silicon | `NuPrint_<version>_aarch64.dmg` |
| macOS 14+, Intel | `NuPrint_<version>_x64.dmg` |
| Debian/Ubuntu (x64) | `NuPrint_<version>_amd64.deb` |
| Fedora/openSUSE (x64) | `NuPrint-<version>-1.x86_64.rpm` |
| Any other Linux (x64) | `NuPrint_<version>_amd64.AppImage` |

A Store copy and an installer copy keep separate printers and queues; to switch, uninstall the one you're leaving.

The first launch may need one extra step. On Windows, if SmartScreen warns about an unrecognised app, choose **More info → Run anyway**. Installers after 1.6.0 are signed as **Open Source Developer Siddharth Abbineni**, but Windows can still warn while they are new to it. The Mac app isn't notarized, so on macOS open **System Settings → Privacy & Security** and choose **Open Anyway** for NuPrint.

On Linux, NuPrint needs BlueZ 5.80 or newer (check with `bluetoothctl --version`), so Ubuntu 24.04 and older can't reach the printer. An AppImage needs no install: make it executable (`chmod +x`, or **Allow executing as program** in its properties) and open it. Whichever file you use, run these once so NuPrint can reach the printer ([why](linux.md)):

```bash
sudo sed -i 's/^#\?Experimental = .*/Experimental = true/' /etc/bluetooth/main.conf
sudo systemctl restart bluetooth
```

## Using the desktop app

NuPrint has four pages: **Print**, **Queue**, **Printers** and **Settings**. Switch with the tabs under the title, Ctrl+1 to Ctrl+4 (⌘1 to ⌘4 on a Mac) or Ctrl+Tab. The printer button in the middle of the title row picks the printer to print to. **Search commands** beside the tabs, or Ctrl+K (⌘K), finds any page, action, printer or setting as you type.

The first time you open NuPrint without a saved printer, a short guide walks you through turning the printer on, finding and saving it, checking the connection and previewing a test strip. It never prints; **Skip** closes it, and **Set up a printer step by step** in the command search opens it again.

1. Turn on the printer, load thermal paper and close any printer app on your phone.
2. On **Printers**, press **Find printers**, then **Save…** on your `SC03h-…`. **Check connection** tests it without using paper. The printer's light shows green for ready, amber for a problem such as no paper, and red for no connection. If you save several printers, pick the one to print to from the printer button.
3. On **Print**, write a note, or open a picture or one page of a PDF. You can also drop an image or PDF anywhere on the window. The preview shows exactly what will print, with a millimetre ruler beside it; **Actual size** and **Fit width** above it zoom it, and **Save as PNG** saves the print as an image. Pinch, Ctrl+scroll (⌘+scroll) or the zoom buttons in its corner zoom further, dragging moves the paper, and a double-click fits it to the width. Drag the divider between the settings and the preview to resize them; in a narrow window, **What to print** opens the settings over the preview.
4. Under the preview, set darkness, copies and extra feed (0 to 12 mm), then press **Print**. The bar shows how much paper the job will use.

![The Printers page with a saved SC03h, and the same printer found nearby with its signal strength](images/settings-printers.png)

### The queue

After you press **Print**, the paper in the preview feeds out of the printer as the job is sent, and the status bar at the bottom shows how the job is going, with **Cancel** while it can still be cancelled. When the job finishes, a notification says how it went, with **Print again** if it failed. The **Queue** page lists every job, newest first, and you can print a waiting, failed or uncertain job again there. **Hold queue** stops waiting jobs from starting until you resume it. Finished jobs stay in the history for 30 days; remove one there, or press **Clear history**, if you don't want its preview kept.

A job is **uncertain** when NuPrint can't tell whether it printed, for example if the app closed halfway through. NuPrint never resends it on its own: check the paper and print it again if you need to. If the queue shows **Queue stopped**, choose **Restart NuPrint**; your waiting jobs come back on hold until you resume them.

### Advanced printer settings

**Printers → Advanced** lets you tune a printer's heat, speed and other values. Your changes apply only to that printer on this computer, and **Reset to defaults** undoes them. Print one short strip after each change, because a wrong value can waste paper.

### Appearance

**Settings → Appearance** sets light or dark mode (or matches the system), the accent colour (pink, indigo, coral, ocean, teal, or your system's own accent) and the app icon (little printer, curl, ribbon or air roll). **Animations** can follow the system's reduced-motion setting or be turned on or off. On Windows, **Keep NuPrint above other windows**, or the pin beside the window buttons, keeps the window on top.

![Settings → Appearance in light mode with the pink accent](images/settings-appearance.png)

### Updates

**Settings → Updates** checks for a newer NuPrint when you press **Check for updates**. You can also turn on **Check for updates when NuPrint starts**. A check sends nothing about you, your printers or your documents. On Windows and macOS, when there's a new release, **Install and restart** installs it and reopens NuPrint, keeping your waiting jobs. It isn't available while a job is printing. On Linux, the page opens the release page to download an update. The Microsoft Store updates its own copy.

### Diagnostics

**Settings → Statistics** charts the paper used per day over the last two weeks and your jobs by outcome, from the jobs in the queue.

While NuPrint finds printers, each one shows a small chart of its signal strength. **Inspect** lists a device's Bluetooth services and characteristics as a tree; hover over one to see what it is for. It does not print.

![Inspect showing an SC03h's Bluetooth services, with the card for its print data characteristic](images/inspect-printer.png)

**Settings → Diagnostics** shows the activity log and exports a report to attach to a bug or printer report. Device names, addresses and job titles are hidden unless you choose to include them, and your documents are never uploaded.

## Troubleshooting

- **Not found:** check that Bluetooth is on, turn the printer off and on, keep it close and close any phone printer app that may be holding the connection.
- **Connected, but no status:** turn the printer off and on and check the connection again. On Windows, removing an old Bluetooth pairing for the printer can help.
- **Blank paper:** the thermal side of the paper must face the print head.
- **Stops halfway:** check the paper, the lid and the charge. After you cancel, a few rows already sent may still print.
- **Linux:** if NuPrint says it tried Classic Bluetooth, run the two commands under [Installing](#installing). NuPrint doesn't need pairing; if you paired the printer in Bluetooth settings, choose **Forget**.
- **macOS:** the first time you press **Find printers**, macOS asks whether NuPrint may use Bluetooth; choose **Allow**. If you refused, the **Printers** page offers **Open Bluetooth settings**: turn NuPrint on there, then find printers again.
