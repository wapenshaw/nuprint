// The release the site offers: the latest *published* one. CI passes its tag in NUPRINT_TAG (a draft
// release is never "latest"), and a local build falls back to the newest version in CHANGELOG.md.
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export const repoUrl = "https://github.com/wapenshaw/nuprint";
export const store = "https://apps.microsoft.com/detail/9NW47STT70BG";

export interface Release {
  version: string;
  date: string;
  /** Markdown. */
  body: string;
}

/** CHANGELOG.md, newest first (release-please's format). */
function parseChangelog(text: string): Release[] {
  return text
    .split(/^(?=## )/m)
    .slice(1)
    .map((section) => {
      const [heading, ...rest] = section.split("\n");
      const match = heading.match(/^## \[?(\d+\.\d+\.\d+)\]?(?:\([^)]*\))? \((\d{4}-\d{2}-\d{2})\)/);
      if (!match) throw new Error(`unrecognised changelog heading: ${heading}`);
      return { version: match[1], date: match[2], body: rest.join("\n").trim() };
    });
}

function compareVersions(a: string, b: string) {
  const [x, y] = [a, b].map((v) => v.split(".").map(Number));
  return x[0] - y[0] || x[1] - y[1] || x[2] - y[2];
}

const releases = parseChangelog(readFileSync(resolve("../CHANGELOG.md"), "utf8").replace(/\r\n/g, "\n"));
export const tag = process.env.NUPRINT_TAG || `v${releases[0].version}`;
if (!/^v\d+\.\d+\.\d+$/.test(tag)) throw new Error(`NUPRINT_TAG must look like v1.2.3, got ${tag}`);
export const version = tag.slice(1);
export const notes = `${repoUrl}/releases/tag/${tag}`;

/** The changelog up to this release, so one whose installers are still building never appears early. */
export const published = releases.filter((release) => compareVersions(release.version, version) <= 0);

/**
 * The release's file names, which CI passes in NUPRINT_ASSETS, so the site offers the .rpm and the
 * AppImage only from the first release that has them. Without the list, Linux gets the .deb alone.
 */
const assets = (process.env.NUPRINT_ASSETS ?? "").split(/\s+/).filter(Boolean);
const url = (name: string) => `${repoUrl}/releases/download/${tag}/${name}`;
const found = (name: RegExp) => {
  const asset = assets.find((file) => name.test(file));
  return asset && url(asset);
};

const deb = url(`NuPrint_${version}_amd64.deb`);
const appImage = found(/^NuPrint.*\.AppImage$/);
export const files = {
  windows: url(`NuPrint_${version}_x64-setup.exe`),
  macArm: url(`NuPrint_${version}_aarch64.dmg`),
  macIntel: url(`NuPrint_${version}_x64.dmg`),
  deb,
  rpm: found(/^NuPrint.*\.rpm$/),
  appImage,
  /** What the button at the top offers. The AppImage runs on any distribution. */
  linux: appImage ?? deb,
};
