// Reads the app's files as they were at the release the site offers.
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { tag } from "./release";

/** The build runs in site/. */
const repo = resolve("..");

/** NUPRINT_GUIDE=local previews the guide, printers and pictures on disk before a release ships them. */
const local = process.env.NUPRINT_GUIDE === "local";

const git = (...args: string[]) =>
  // A miss is reported by the thrown error, which atTagFirst expects.
  execFileSync("git", args, { cwd: repo, maxBuffer: 64 << 20, stdio: ["ignore", "pipe", "pipe"] });

/** A file at the release's tag. CI fetches the tag before building. */
export const atTag = (path: string): Buffer =>
  local ? readFileSync(resolve(repo, path)) : git("show", `${tag}:${path}`);

/** The first of `paths` that the release has. */
export function atTagFirst(paths: string[]): Buffer | undefined {
  for (const path of paths) {
    try {
      return atTag(path);
    } catch {
      // Not in this release; try the next place.
    }
  }
}

export const listAtTag = (folder: string): string[] =>
  local ? readdirSync(resolve(repo, folder)) : git("ls-tree", "--name-only", `${tag}:${folder}`).toString().split("\n").filter(Boolean);
