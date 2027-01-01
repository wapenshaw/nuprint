// Runs only for the video (run_worker_first in wrangler.jsonc). Static assets ignore Range
// requests, and Safari doesn't play a video without them, so this answers them.

interface Env {
  ASSETS: { fetch(request: Request): Promise<Response> };
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    const asset = await env.ASSETS.fetch(request);
    const headers = new Headers(asset.headers);
    headers.set("Accept-Ranges", "bytes");

    const [, first, last] = /^bytes=(\d*)-(\d*)$/.exec(request.headers.get("Range") ?? "") ?? [];
    const copy = request.headers.get("If-Range");
    const outdated = copy !== null && copy !== asset.headers.get("ETag");
    if (request.method !== "GET" || asset.status !== 200 || !(first || last) || outdated) {
      return new Response(asset.body, { status: asset.status, headers });
    }

    const file = await asset.arrayBuffer();
    const size = file.byteLength;
    const start = first ? Number(first) : Math.max(0, size - Number(last));
    const end = first && last ? Math.min(Number(last), size - 1) : size - 1;
    headers.delete("Content-Length");
    if (start > end) {
      headers.set("Content-Range", `bytes */${size}`);
      return new Response(null, { status: 416, headers });
    }
    headers.set("Content-Range", `bytes ${start}-${end}/${size}`);
    return new Response(file.slice(start, end + 1), { status: 206, headers });
  },
};
