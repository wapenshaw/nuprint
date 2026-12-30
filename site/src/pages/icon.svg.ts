import type { APIRoute } from "astro";
import { icon } from "../lib/pictures";

export const GET: APIRoute = () => new Response(new Uint8Array(icon()!), { headers: { "Content-Type": "image/svg+xml" } });
