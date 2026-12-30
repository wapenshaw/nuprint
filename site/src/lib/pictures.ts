// The app's icons and screenshots, from the release's tag, so a merge that changes them waits for the
// release that ships it. The pages in src/pages/ publish them.
import { atTagFirst } from "./repo";

// Releases from before the app moved to GPUI have the icons under apps/tauri instead of apps/desktop.
export const icon = () => atTagFirst(["apps/desktop/icons/choices/cube.svg", "apps/tauri/src/assets/app-icons/cube.svg"]);
export const touchIcon = () => atTagFirst(["apps/desktop/icons/128x128@2x.png", "apps/tauri/src-tauri/icons/128x128@2x.png"]);

// Releases up to 1.5.0 have these two under their dark-mode names.
const older: Record<string, string> = {
  "app-picture.png": "app-picture-dark.png",
  "settings-appearance.png": "settings-appearance-dark.png",
};

/** A screenshot in docs/images/, or undefined if the release doesn't have it. */
export const screenshot = (name: string) =>
  atTagFirst([name, older[name]].filter(Boolean).map((file) => `docs/images/${file}`));

/** The screenshots of the home page. A release without one leaves its card out. */
export const homeScreenshots = [
  "app-text.png",
  "app-picture.png",
  "setup-guide.png",
  "command-palette.png",
  "settings-printers.png",
  "inspect-printer.png",
  "settings-statistics.png",
  "settings-appearance.png",
];

/** A PNG's size from its header, so the page doesn't jump as pictures load. */
export const pngSize = (png: Buffer) => ({ width: png.readUInt32BE(16), height: png.readUInt32BE(20) });
