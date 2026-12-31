# LuckPrinter protocol: 5890, Luck Jingle S1 and siblings

How NuPrint talks to pocket printers whose phone app contains the vendor's LuckPrinter SDK. The driver is `crates/nuprint-protocol/src/luck.rs`, protocol ID `luckprinter`.

Status: **experimental**. Tested offline against simulated printers only. NuPrint has not printed on any of these models.

## Models

| Model | Bluetooth name | Raster commands | Queries | Printed over BLE by |
| --- | --- | --- | --- | --- |
| Lidl Tronic / SilverCrest **Mini Pocket Printer 5890** | `Mini Pocket Printer_BLE` | 24-row bands | need activation | PocketPrinter5890, tronic-printer-app and others |
| **Luck Jingle S1** | `PPS1_…`, `DP_S1_…` | one per page | plain | s1print; a user of thermal-pocket-printer-basic for `DP_S1_` |
| **Seznik MiniX**, an S1 under another name | `Seznik MiniX_…` | one per page | plain | minixprint |
| **Crafts & Co 3128** (DP-L1S) | `C&Co 3128_BLE` | one per page | plain | thermal-pocket-printer |

All are 384 dots wide at 203 dpi and use the same commands. A model is added only when another project has printed on it over Bluetooth LE with these commands and reported its Bluetooth name. The vendor SDK covers more than 150 models, but sharing the SDK does not mean sharing the commands:

| Not supported | Why |
| --- | --- |
| Lidl Tronic 558978 (`Thermo Printer`) | Another protocol, supported by [its own driver](thermo-printer-protocol.md) |
| DP-L13 (`ML Printer_BLE`), Fichero D11s | Label makers with a narrower head and label positioning; the D11s also has other start and stop commands |
| Crafts&Co 4777 | Tested by others only with the SDK's compressed raster |
| Luck Jingle L2 (`LuckP_L2`), OI VIDA MTP-3 | 576 dots wide. The L2 also leaves its name out of its advertisement |
| Seznik LabelX and other shipping-label printers | Accept part of these commands but only print properly with TSPL |
| Luck Jingle D1, D1X | The D1X was tested over Bluetooth Classic only, and nobody reported the D1's Bluetooth LE name |
| Luck Jingle A2, A4 models (`PPA2_`, `APA4…`, `D80_`) | Known from the vendor app only |

## Sources

NuPrint's code is its own, written from other projects' findings. All of these are MIT licensed:

- [dimer47/PocketPrinter5890](https://github.com/dimer47/PocketPrinter5890) and [atostivint/tronic-printer-app](https://github.com/atostivint/tronic-printer-app): the 5890, model `A2Y`, firmware `V1.06LY`. The second one sends from Rust with btleplug on Windows.
- [Traangas/LiDL-Mini-Pocket-Printer-ESP32](https://github.com/Traangas/LiDL-Mini-Pocket-Printer-ESP32): the 5890's flow control and packet limit.
- [MarvinQuevedo/s1print](https://github.com/MarvinQuevedo/s1print): the S1, model `S1_LYiN48D_GY`, firmware `V3.0.3`, and its reading of the vendor SDK.
- [SwapnanilDhol/minixprint](https://github.com/SwapnanilDhol/minixprint): the MiniX, model `S1_LYiN48D_IND`, firmware `V1.9.9`.
- [ChiaraCannolee/thermal-pocket-printer](https://github.com/ChiaraCannolee/thermal-pocket-printer): the Crafts & Co 3128.

In the tables below, **observed** means one of those projects saw it on hardware, **SDK** that it was only read in the vendor's code, and **proposed** that it is NuPrint's own choice.

## Bluetooth

| Item | Value | Evidence |
| --- | --- | --- |
| Service | `FF00`. The printers list others too | observed |
| Write | `FF02`, without response, up to 180 bytes or the announced limit, whichever is less | observed |
| Notify | `FF01` replies, `FF03` flow control. NuPrint requires both | observed; `FF03` not reported on the 3128 |

## Rules that decide whether anything prints

1. **Activation.** A job starts with `10 FF F1 03`, then twelve zero bytes **as a separate write**, and ends with `10 FF F1 45`. Without it the printer accepts everything and does nothing. (observed) PocketPrinter5890 needed the same around queries, so the 5890's profile sets `activate_queries`; the others answer plain queries.
2. **Credits.** `01 nn` allows `nn` more writes. The printer grants 4 when it connects and 1 for each write it receives. Raster data waits for a credit; commands under 64 bytes don't, but use one if there is one, as PocketPrinter5890 does. Commands sent before the first grant arrives therefore go uncounted, and NuPrint can be up to four writes ahead. Credits belong to one connection. (observed; ignoring them made an S1 reset)
3. **Packet limit.** `02 ll hh`, sent on connection, is the most bytes per write: 100 on the 5890, 200 on the S1. (observed) PocketPrinter5890 reads this message as a battery report, but 200 cannot be a percentage and the SDK uses it as a size.
4. **Raster size.** The 5890 drops one large raster command, so it gets bands of 24 rows. The S1 stops between two commands and leaves a blank stripe, so it gets the whole page in one. (observed) `band_rows` in the profile sets this.

## Commands

| Command | Bytes | Evidence |
| --- | --- | --- |
| Darkness | `10 FF 10 00 n`; 0 light, 1 normal, 2 dark | observed |
| Raster | `1D 76 30 00`, bytes per row (`30 00`), rows, both uint16 little-endian, then rows of 48 bytes. The leftmost dot is the highest bit and 1 is black, the same as `MonoBitmap` | observed |
| Feed | `1B 4A n` dots, repeated above 255 | observed |
| Status | `10 FF 40`; one byte | observed as `00` |
| Model, firmware, battery | `10 FF 20 F0`, `10 FF 20 F1`, `10 FF 50 F1`; read by **Check connection** only | observed |

Status bits: `01` printing, `02` cover open, `04` out of paper, `08` battery low, `20` charging, `10` and `40` too hot. `00` is ready with paper. The bits are from the SDK.

The printer can also report a fault by itself: `FF 01` out of paper, `FF 02` cover open, `FF 03` or `FF 13` too hot, `FF 04` battery low (SDK). NuPrint stops the job, as the vendor app does. s1print once saw the first two during a print with paper in and the cover closed.

Other notifications are kept for diagnostics and otherwise ignored: `OK`, battery replies, and `AA` or `AA 0D 0A` at the end of a job.

NuPrint never sends the SDK's settings, factory reset or firmware update commands. Don't try unknown `10 FF 20 xx` commands: on a 5890, `10 FF 20 F5` erased the serial number for good ([report](https://github.com/InvCat/pocket-printer/blob/main/PROTOCOL.md)).

## A print job

Status must be ready, then: activation, darkness, raster, feed on the last page, stop. NuPrint waits 2 seconds and asks for the status again, for up to 60 seconds, before it calls the job complete. The waits are proposed, and so is the 0–30 mm feed range. The default 10 mm (80 dots) is what these projects use; one reports that 60 dots left the last rows inside a 5890.

## To check on hardware

1. **Check connection** shows the model and firmware, such as `A2Y V1.06LY`, and "Ready to print". A model name that isn't in the sources above is worth a report.
2. The test pattern prints completely, with the right side of the border visible, no blank stripes, and the end past the tear bar.
3. The job ends as complete, not uncertain: the status query after a print has not been observed.
4. With the lid open, and with no paper, a job is refused before anything prints. This tests the SDK's status bits.
5. Light, normal and dark differ.
6. Cancelling a long print, then printing again. It is not known whether the printer forgets a half-sent raster command when the connection closes. That matters most for the models that get a page in one command.
