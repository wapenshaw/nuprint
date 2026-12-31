// The printer profiles as they were at the release's tag, so the site lists exactly what the
// download supports.
import { atTag, listAtTag } from "./repo";

const printers = listAtTag("profiles")
  .filter((file) => file.endsWith(".json"))
  .map((file) => JSON.parse(atTag(`profiles/${file}`).toString("utf8")))
  .map((profile) => ({
    name: profile.display_name as string,
    prefixes: profile.match.name_prefixes as string[],
    verified: profile.verification.length > 0,
  }))
  .sort((a, b) => a.prefixes[0].localeCompare(b.prefixes[0], "en", { sensitivity: "base" }));

export type Printer = (typeof printers)[number];
export const verified = printers.filter((printer) => printer.verified);
export const experimental = printers.filter((printer) => !printer.verified);
