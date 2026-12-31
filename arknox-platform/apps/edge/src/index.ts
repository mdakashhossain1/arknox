export interface Env {
  ORIGIN_URL: string;
  ORIGIN_SECRET: string;
  ADMIN_PROXY_SECRET?: string;
  CLIENT_IP_HEADER?: string;
  CLIENT_COUNTRY_HEADER?: string;
  MAX_BODY_BYTES?: string;
  WEBHOOK_MAX_BODY_BYTES?: string;
}

export type Fetcher = (request: Request) => Promise<Response>;

const ORIGIN_SECRET_HEADER = "x-origin-secret";
const ADMIN_PROXY_HEADER = "x-admin-proxy-secret";
const DEFAULT_IP_HEADER = "x-client-ip";
const DEFAULT_COUNTRY_HEADER = "x-client-country";
const DEFAULT_MAX_BODY = 12 * 1024 * 1024;
const DEFAULT_WEBHOOK_MAX_BODY = 64 * 1024;
const WEBHOOK_PREFIX = "/api/v1/webhooks/";
const ALWAYS_STRIPPED = [
  "x-forwarded-for",
  "x-real-ip",
  "forwarded",
  "x-client-ip",
  "x-client-country",
];

export function json(status: number, code: string): Response {
  return new Response(JSON.stringify({ code }), {
    status,
    headers: { "content-type": "application/json", "cache-control": "no-store" },
  });
}

function decodedPath(pathname: string): string {
  let path = pathname;
  for (let i = 0; i < 3; i += 1) {
    try {
      const next = decodeURIComponent(path);
      if (next === path) break;
      path = next;
    } catch {
      break;
    }
  }
  return path.replace(/\\/g, "/").replace(/\/{2,}/g, "/").toLowerCase();
}

export function isInternalPath(pathname: string): boolean {
  const path = decodedPath(pathname);
  return path === "/internal" || path.startsWith("/internal/") || path.startsWith("/internal;");
}

function isWebhookPath(pathname: string): boolean {
  return pathname.startsWith(WEBHOOK_PREFIX);
}

function limit(value: string | undefined, fallback: number): number {
  const parsed = Number.parseInt(value ?? "", 10);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : fallback;
}

function capBody(
  body: ReadableStream<Uint8Array>,
  max: number,
  state: { exceeded: boolean },
): ReadableStream<Uint8Array> {
  let seen = 0;
  return body.pipeThrough(
    new TransformStream<Uint8Array, Uint8Array>({
      transform(chunk, controller) {
        seen += chunk.byteLength;
        if (seen > max) {
          state.exceeded = true;
          controller.error(new Error("payload_too_large"));
          return;
        }
        controller.enqueue(chunk);
      },
    }),
  );
}

export async function handle(
  request: Request,
  env: Env,
  fetcher: Fetcher = fetch,
): Promise<Response> {
  const incoming = new URL(request.url);

  if (isInternalPath(incoming.pathname)) {
    return json(403, "origin_not_allowed");
  }
  if (request.method === "TRACE" || request.method === "CONNECT") {
    return json(405, "method_not_allowed");
  }
  if (!env.ORIGIN_SECRET || !env.ORIGIN_URL) {
    return json(500, "edge_misconfigured");
  }

  const webhook = isWebhookPath(incoming.pathname);
  const max = webhook
    ? limit(env.WEBHOOK_MAX_BODY_BYTES, DEFAULT_WEBHOOK_MAX_BODY)
    : limit(env.MAX_BODY_BYTES, DEFAULT_MAX_BODY);

  const declared = request.headers.get("content-length");
  if (declared !== null && Number(declared) > max) {
    return json(413, "payload_too_large");
  }

  const ipHeader = (env.CLIENT_IP_HEADER || DEFAULT_IP_HEADER).toLowerCase();
  const countryHeader = (env.CLIENT_COUNTRY_HEADER || DEFAULT_COUNTRY_HEADER).toLowerCase();

  const headers = new Headers(request.headers);
  for (const name of [
    ORIGIN_SECRET_HEADER,
    ADMIN_PROXY_HEADER,
    ipHeader,
    countryHeader,
    ...ALWAYS_STRIPPED,
  ]) {
    headers.delete(name);
  }

  const clientIp = request.headers.get("cf-connecting-ip");
  if (clientIp) headers.set(ipHeader, clientIp);
  const country = request.headers.get("cf-ipcountry");
  if (country && country !== "XX" && country !== "T1") headers.set(countryHeader, country);
  headers.set(ORIGIN_SECRET_HEADER, env.ORIGIN_SECRET);
  if (env.ADMIN_PROXY_SECRET) headers.set(ADMIN_PROXY_HEADER, env.ADMIN_PROXY_SECRET);

  const target = new URL(env.ORIGIN_URL);
  target.pathname = incoming.pathname;
  target.search = incoming.search;

  const capState = { exceeded: false };
  const hasBody = request.body !== null && request.method !== "GET" && request.method !== "HEAD";
  const upstreamRequest = new Request(target, {
    method: request.method,
    headers,
    body: hasBody ? capBody(request.body as ReadableStream<Uint8Array>, max, capState) : undefined,
    redirect: "manual",
    // @ts-expect-error duplex is required for streamed request bodies and absent from the DOM types
    duplex: "half",
    cf: { cacheTtl: 0, cacheEverything: false },
  });

  let upstream: Response;
  try {
    upstream = await fetcher(upstreamRequest);
  } catch {
    if (capState.exceeded) return json(413, "payload_too_large");
    return json(502, "origin_unreachable");
  }

  const response = new Response(upstream.body, upstream);
  // Cloudflare adds a bare `max-age=<Browser Cache TTL>` to cacheable subrequest answers that had none.
  const cacheControl = response.headers.get("cache-control");
  if (cacheControl === null || /^max-age=\d+$/.test(cacheControl)) {
    response.headers.set("cache-control", "private, no-store");
  }
  return response;
}

export default {
  fetch: (request: Request, env: Env): Promise<Response> => handle(request, env),
};
