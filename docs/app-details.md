# How the NuPrint app behaves

The [user guide](user-guide.md) covers how to use NuPrint. This page records the details behind it: which printers are offered and why, how the queue keeps jobs safe, and what updates, diagnostics and the log do.

## Printers

- **SC03h** (lowercase, names starting `SC03h-`): the protocol has prior hardware evidence across Windows, macOS and Linux. The current desktop app has been exercised only in a Windows development build; paper output was not confirmed. See [validation](validation.md).
- **Experimental models** are printers whose settings in the vendor's Android app are identical to the SC03h's. NuPrint shows them with an **Experimental** badge and asks you to confirm before you save one (in the CLI, pass `--allow-experimental`). They use the SC03h's tested settings but match only their own exact name, and NuPrint sends nothing until the printer shows the expected Bluetooth print service. [The APK printer catalog](apk-printer-models.md) lists these models and the evidence behind them.
- **Everything else**, including uppercase names such as `SC03H-` or `X6H-` (which use different heat settings), shows up as an unknown device, and NuPrint never sends it print commands.

If NuPrint doesn't list your model, run `nuprint inspect --device NAME --output inspect.json`. It records the printer's Bluetooth services without sending it any printer command.

[Validation](validation.md#current-status) records what has been tested on which system.

## Installers

Check a download against the release's `SHA256SUMS` if you like. The Windows installer installs for the current user without admin rights, and the `.deb` and `.rpm` install BlueZ as a dependency. The AppImage uses the BlueZ already on the system. To confirm that an installer was built by NuPrint's release workflow, see [check a download](code-signing.md#check-a-download).

The `nuprint` CLI has no installer. You build it from source (see [building from source](building.md)).

## Data storage and multiple windows

The desktop app keeps the same data identity as earlier installations. Its data directory is `%APPDATA%\com.nuprint.desktop` on Windows, `~/Library/Application Support/com.nuprint.desktop` on macOS, and `$XDG_DATA_HOME/com.nuprint.desktop` on Linux (default `~/.local/share/com.nuprint.desktop`). Set `NUPRINT_DATA` to override it for development or testing.

A Microsoft Store (MSIX) copy stores data in `%LOCALAPPDATA%\Packages\<family>\LocalState` and is updated by the Store. Each app process owns its data directory. Additional running copies use sibling `window-N` subfolders and title their windows **NuPrint (N)**; their saved printers and queues are separate.

## The window

NuPrint has a single window with four pages, Print, Queue, Printers and Settings, in the style of Windows 11 apps. NuPrint draws its own title row: the logo and name, the printer button in the middle and, on Windows, the minimize, maximize and close buttons, which keep Windows' snap layouts. On macOS the system's window buttons sit at the row's start; on Linux the window manager draws the window frame. On Windows 11 22H2 and later the window shows the system's Mica backdrop; elsewhere it has a solid background. The window reopens where it was last closed, at the same size, provided that place is still on a screen.

**Check connection** is in the printer menu and beside each saved printer; it reads the printer's status without moving any paper. The printer light appears in the printer button, the printer menu and the printer list. Dropping files on the window opens the first image (PNG, JPEG, BMP, GIF, WebP or TIFF) or PDF among them on the Print page.

The preview is the exact bitmap that will print, repeated for each copy and followed by the extra feed as blank paper. **Save as PNG** writes that exact bitmap to a file.

## The queue

The status bar shows the latest job's state and its data transfer. The outcome stays there until the next message replaces it or you press **Dismiss**. In the **Queue** panel each job shows its receipt.

Waiting, failed and uncertain jobs keep their print data, so you can print them again. When a job completes, NuPrint deletes its print data but keeps its details and a preview of its first page for 30 days, or until you remove the job or clear the history. That preview can show what you printed, so remove the job if that matters to you. A job without a preview shows blank paper of the length it used.

Jobs are saved in a durable queue, so they survive restarts. If the app stops partway through a transfer, the job is marked **uncertain** and is never resent automatically. "Transfer complete · printer reports ready" means the printer accepted the data and reported that it's ready. It doesn't mean anyone has seen the paper.

If NuPrint's own queue worker fails (an internal error, not a printer problem), the queue shows **Queue stopped** and the status bar says so. From then on NuPrint starts no job, accepts no new one, refuses **Resume queue** and stays off Bluetooth, even for **Check connection**, because it can't prove that the failed worker let go of the printer. Waiting jobs are kept. A job the worker had already claimed is marked **uncertain** and is not resent. If NuPrint can't save that mark, the next start marks the job uncertain instead. **Restart NuPrint** recovers: waiting jobs then come back on hold until you resume them. NuPrint doesn't restart the queue worker while the app is running.

## Advanced printer settings

**Printers → Advanced** is available for the SC03h and experimental printers. It edits heat for each darkness level, print speed, chunk size, pacing and every other tunable setting. The common ones have their own boxes, and the rest are in the JSON below them. Edits belong to that saved printer on this computer. They're always shown as **Experimental** and never change the built-in profile. You can't edit how the printer is recognised (its name match and protocol). **Reset to defaults** restores the built-in values, and **Export profile…** saves the settings as a complete profile file. A wrong value can make a print fail or waste paper.

## Appearance

Light and dark also apply to the window's title row. The app remembers its appearance, accent colour, animation, keep-on-top and icon choices. Pink is the default accent for new installations. **System** reads the accent colour from Windows' or macOS's settings and follows a change when the window is next activated; Linux has no system accent, so it uses Fluent blue. Earlier accent choices are kept. **Animations: Match system** follows the system's reduced-motion setting; **Off** makes page, indicator and dialog transitions instant. Keeping the window on top is available on Windows only. Choosing another icon changes only the in-app logo; the window, taskbar and macOS Dock keep the default app icon. A custom Dock icon for the icon choice is not implemented.

## Updates

NuPrint checks for updates when you press **Check for updates**, or at startup if you enable **Check for updates when NuPrint starts** (off by default). The app reads the single `latest.json` manifest on the latest GitHub release; compatible older installations use that same manifest. A failed check leaves the app unchanged.

When a newer release exists, the Updates page shows what changed. On Windows and macOS, **Install and restart** downloads the signed update, verifies it, installs it in place and reopens NuPrint. Waiting jobs are kept, and none starts while the update installs. The button is unavailable while a job is printing. If installation cannot start, NuPrint explains that and requires a restart before printing again. On Linux, the app opens the release page so you can download the appropriate package.

A Microsoft Store copy is updated by the Store. Its Updates page says so, and it does not check GitHub for updates. It keeps separate data in its package's `LocalState` folder; Windows removes that data when the app is uninstalled.

The updater and in-place upgrade behavior have not yet been verified for the current desktop app. To update an earlier installation until that path is verified, use the new release's installer.

## Diagnostics and the log

Unless you choose to include them, a diagnostics export redacts device names, addresses, job titles, the names you gave edited printer settings, and backend error details, including those in the log. Documents are never uploaded anywhere.

NuPrint also keeps a log file, `logs/nuprint.log`, in its data folder, with the previous 2 MB in `nuprint.log.1`. A background thread writes the file, so a crash or a forced kill can lose the latest lines. Those lines are written when the app quits normally and before a diagnostics export. If lines arrive faster than the disk accepts them, or the file can't be written, NuPrint drops informational lines before warnings and errors, and the log says how many it lost. The on-screen log and the diagnostics export are unaffected. The log file itself is not redacted.

## Bluetooth

NuPrint never pairs or unpairs devices. It follows the printer's buffer pause and resume signals. Cancelling stops any further transfer, but rows already in the printer's buffer may still print. On macOS, **Open Bluetooth settings** goes to Privacy & Security → Bluetooth.

On Linux, NuPrint asks BlueZ to connect over Bluetooth LE, which needs BlueZ's experimental features; [NuPrint on Linux](linux.md) explains why and how.

For problems you see from the command line, see [diagnose by symptom](printer-interaction.md#diagnose-by-symptom).
