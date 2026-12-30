import { readdir, readFile } from "node:fs/promises";
import { defineConfig } from "astro/config";

/** The Content-Security-Policy in public/_headers blocks inline styles and scripts, and only a browser would show it. */
const noInlineCode = {
  name: "no-inline-code",
  hooks: {
    "astro:build:done": async ({ dir }) => {
      for (const name of (await readdir(dir)).filter((file) => file.endsWith(".html"))) {
        const page = await readFile(new URL(name, dir), "utf8");
        const inline = page.match(/<style|<script(?![^>]*(?: src=| type="application\/ld\+json"))|\sstyle=|\son\w+=|["(]data:/i);
        if (inline) throw new Error(`${name}: the site's Content-Security-Policy blocks "${inline[0].trim()}"`);
      }
    },
  },
};

export default defineConfig({
  site: "https://nuprint.app",
  // Spaces between links and words follow the usual HTML rules.
  compressHTML: true,
  // /guide is guide.html, so the addresses have no slash at the end.
  build: { format: "file", inlineStylesheets: "never" },
  vite: { build: { assetsInlineLimit: 0 } },
  integrations: [noInlineCode],
});
