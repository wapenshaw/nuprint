# Thermo Printer protocol: Lidl Tronic Mini Pocket Printer 558978

How NuPrint talks to the newer of the two pocket printers Lidl has sold. The driver is `crates/nuprint-protocol/src/thermo.rs`, protocol ID `thermo-5a55`, profile `tronic-558978-thermo-384`.

Status: **experimental**. NuPrint has not printed on this printer. Its tests use a simulated one, and the driver was checked against a recording of the official app: for the same picture it produced the same 296 image packets and the same start, end and darkness commands, byte for byte.

## Which Lidl printer is it?

Lidl uses nearly the same product name for two printers that share no commands. The Bluetooth name tells them apart:

| Bluetooth name | On the label | Protocol |
| --- | --- | --- |
| `Thermo Printer` | IAN 558978_2601, Delta-Sport MP-18221 | this page |
| `Mini Pocket Printer_BLE` | model 5890, IAN 470561 | [LuckPrinter](luckprinter-protocol.md) |

NuPrint matches the name `Thermo Printer` exactly as written, and prints only after the device has shown the service below and completed the handshake. The vendor's app also accepts names starting `NLT`, `LX`, `CK` and `DL-`. They are left out because nobody has reported testing one with these commands.

## Sources

NuPrint's code is its own, written from other projects' findings:

- [mvidner/thermal-printer-ble](https://github.com/mvidner/thermal-printer-ble) (MIT): protocol notes and the recording of the official app.
- [aureus-magic/lidl-tronic-mini-pocket-printer](https://github.com/aureus-magic/lidl-tronic-mini-pocket-printer) (MIT): measurements of the status fields, darkness, feed and speed on firmware 0.3.
- [sgrams/miniprinters](https://github.com/sgrams/miniprinters) (BSD-2-Clause-Patent), [Dildz/tronic-pocket-printer](https://github.com/Dildz/tronic-pocket-printer) (MIT) and [pyrkoszzz/tronic-pocket-printer](https://github.com/pyrkoszzz/tronic-pocket-printer) (no licence, read for its findings only): the same commands, worked out separately.

Below, **observed** means that one of these projects saw it on hardware, **inferred** that it was concluded without seeing it happen, and **proposed** that it is NuPrint's own choice.

## Bluetooth

| Item | Value | Evidence |
| --- | --- | --- |
| Service | `FFE6`. It is not in the advertisement | observed |
| Write | `FFE1`, without response | observed |
| Notify | `FFE2` | observed |

The printer takes one connection at a time and needs no pairing. Every write and every notification is one frame. An image packet is 100 bytes and must arrive in one write, so NuPrint refuses to start a job on a connection that carries less.

## Handshake

Numbers are big-endian. Most frames are padded with zeros to 12 bytes. All of this is observed.

| Step | NuPrint sends | Printer replies |
| --- | --- | --- |
| 1 | `5A 01` | `5A 01`, firmware (`00 03` is 0.3), its 6-byte ID, two more bytes |
| 2 | `5A 0A` and 10 random bytes | `5A 0A` and the low byte of each CRC |
| 3 | `5A 0B` and the high byte of each CRC | `5A 0B 01` when accepted |

Each CRC is CRC-16/XMODEM over one random byte and the 6-byte ID. NuPrint does this on every connection, including **Check connection**, and stops if the printer does not accept. A reply that ends in `A4` announces 104-byte packets (inferred); NuPrint refuses that variant.

The ID is the printer's Bluetooth address. NuPrint keeps handshake replies out of its log and diagnostics.

## Commands

| Command | Bytes | Evidence |
| --- | --- | --- |
| Darkness | `5A 0C n`, 0 to 6 | observed. NuPrint uses 1 for light, 3 for normal and 6 for dark (proposed) |
| Start | `5A 04`, packet count, `00 00`, black dots in the fullest row (at most `FF`), zeros | observed |
| Image packet | `55`, index, 96 bytes, `00` | observed |
| End | `5A 04`, packet count, `01`, zeros | observed |
| Feed | `5A 03 mm 00 00` | observed |

A packet holds two rows of 48 bytes. The leftmost dot is the highest bit and 1 is black, the same as `MonoBitmap`. The official app sends an even number of packets, so NuPrint adds blank rows to do the same.

| The printer sends | Meaning | Evidence |
| --- | --- | --- |
| `5A 02`, battery percent, lid, charging, too hot, battery low, darkness, … | Status, about every 2 seconds. It cannot be asked for | battery, lid, charging and darkness observed; too hot and battery low inferred |
| `5A 08` | Buffer full. Packets sent after this are lost | observed |
| `5A 05`, index | Send again from this packet | observed |
| `5A 06`, packet count | The page is printed | observed |

**It does not notice a missing roll.** With the lid closed and no paper it still reports that all is well (observed), so NuPrint cannot refuse the job. An open lid is reported.

## A print job

The next status report must be ready, then: darkness, start, packets, end. NuPrint sends packets until the printer pauses, goes back to the packet the printer asks for, and waits until it reports the page printed. The job is **uncertain** if that report is missing or comes too early. After 2 seconds NuPrint sends any extra feed and waits for one more ready status.

The printer feeds paper by itself after every page: 18.45 mm in aureus-magic's measurement. Extra feed therefore starts at 0, with a range of 0–30 mm (proposed). NuPrint waits before it because a feed command sent during the automatic one replaces what is left of it (observed).

There is no delay between packets. The printer prints while it receives, and rows come out garbled if the data arrives too slowly; mvidner's project saw this after about 25 mm on Linux with a slow connection.

## To check on hardware

1. **Check connection** shows firmware 0.3 and "Ready to print".
2. The test pattern prints completely, with the right side of the border visible and the end past the tear bar.
3. A long photo prints without garbled, missing or repeated rows, on each operating system. This tests the speed and the resending.
4. The job ends as complete.
5. With the lid open, a job is refused before anything prints. Opened during a print, the job stops as uncertain and the next one prints normally.
6. Light, normal and dark differ.
7. Two copies come out with a gap between them, and extra feed adds to the automatic one.
