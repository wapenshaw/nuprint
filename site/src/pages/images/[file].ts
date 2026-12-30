// The screenshots of the home page and the guide, at /images/.
import type { APIRoute, GetStaticPaths } from "astro";
import { renderGuide } from "../../lib/guide";
import { homeScreenshots, screenshot } from "../../lib/pictures";

export const getStaticPaths = (() => {
  const pictures = new Map(renderGuide().images);
  for (const file of homeScreenshots) {
    const png = screenshot(file);
    if (png) pictures.set(file, png);
  }
  return [...pictures].map(([file, png]) => ({ params: { file }, props: { png } }));
}) satisfies GetStaticPaths;

export const GET: APIRoute = ({ props }) => new Response(new Uint8Array(props.png), { headers: { "Content-Type": "image/png" } });
