# nuprint.app

NuPrint's website: static pages made with [Astro](https://docs.astro.build) and served by Cloudflare as a static-assets Worker, with a little code for the video on the home page. It's separate from the apps.

```sh
cd site
npm ci
npm run dev        # shows changes as you save them, at http://localhost:4321/
npm run build      # writes dist/
npm run preview    # build, then serve dist/ with wrangler dev
```

A local build needs the release's tag (`git fetch --tags`). To see edits to the guide, the printer profiles or the screenshots before a release has them, add `NUPRINT_GUIDE=local`, as in `NUPRINT_GUIDE=local npm run dev`.

| To change | Edit |
| --- | --- |
| A page | its file in `src/pages/` |
| The user guide | `docs/user-guide.md`; it is published with the next release |
| A screenshot | its file in `docs/images/`; also with the next release |
| The menu and the footer | `src/components/Nav.astro` and `Footer.astro` |
| What search engines read about the app | `src/data/search.ts` |
| The look | `src/styles/site.css` |

- The pages describe the latest published release: `NUPRINT_TAG`, otherwise the newest version in `CHANGELOG.md`. `src/lib/` reads everything from that release's tag: the changelog up to it, `docs/user-guide.md` with its screenshots, the printers in `profiles/`, and the app's icon. So a printer or a feature appears only once a release has it.
- A home page screenshot newer than the release leaves its card out. A new one has to be listed in `src/lib/pictures.ts`.
- CI passes the release's file names in `NUPRINT_ASSETS`, and the page offers the `.rpm` and AppImage only when that release has them. Without the list, Linux gets the `.deb` alone.
- A new page in `src/pages/` goes into `sitemap.xml` by itself. Every page uses `public/og.png` as its link-preview card.
- `public/_headers` sets the security headers. Its Content-Security-Policy allows only this site, plus Cloudflare Web Analytics: the beacon Cloudflare adds to each page loads from `static.cloudflareinsights.com` and reports to `/cdn-cgi/rum` on this site (or to `cloudflareinsights.com`). It allows no inline styles or scripts, and the build stops if a page has one.
- `art/cards.html` draws that card and the images for posts about NuPrint, from the mascot and the app's screenshots. After `npm run build`, run `node art/render.mjs`, serve `dist/` and screenshot each `.card` at its own size (`#og` is the 1200 × 630 link preview; `#thumb` is the launch video's 1280 × 720 YouTube thumbnail; `#store-poster`, `#store-box` and the `.tile` icons are the Microsoft Store logos, the tiles with a transparent background: clear the page's grey backdrop, `document.body.style.background = "transparent"`, before screenshotting them with `omitBackground`). `public/store-badge.svg` is Microsoft's "Download from the Microsoft Store" badge from get.microsoft.com, used unmodified.
- `public/super-printer.mp4` is the vertical promo beside the demo on the home page, and loads only when someone plays it. Cloudflare's static files ignore `Range` requests, which Safari needs to play a video, so `src/worker.ts` answers them for that one file. Its music is "Jalandhar" by Kevin MacLeod (CC BY 4.0), so keep the credit under the video.
- `release.yml` calls `.github/workflows/site.yml` to deploy after a release is published. A change to `site/` that reaches `master` is only built, to find mistakes, and goes live with the next release. A change to `site/` alone doesn't start a release: to put a small fix live sooner, run `gh workflow run site.yml`. This deploys everything in `site/` on `master`, so first check that nothing there describes a feature that isn't released. The workflow needs the repository secrets `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID`.
- The mascot animations come from the design canvas. They loop with CSS only and stop for visitors who prefer reduced motion.

Commit site changes as `docs(site): …` or `ci(site): …` so they stay out of the app's release notes.
