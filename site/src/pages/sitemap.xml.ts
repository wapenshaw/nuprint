// Every page that search engines should list: all of them except the "not found" page.
import type { APIRoute } from "astro";
import { published } from "../lib/release";

const pages = Object.keys(import.meta.glob("./*.astro"))
  .map((file) => file.slice("./".length, -".astro".length))
  .filter((page) => page !== "404")
  .map((page) => (page === "index" ? "" : page))
  .sort();

export const GET: APIRoute = ({ site }) =>
  new Response(`<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${pages.map((page) => `<url><loc>${new URL(page, site)}</loc><lastmod>${published[0].date}</lastmod></url>`).join("\n")}
</urlset>
`);
