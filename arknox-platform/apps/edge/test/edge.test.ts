import { describe, expect, it } from "vitest";
import { handle, isInternalPath, type Env } from "../src/index";

const env: Env = {
  ORIGIN_URL: "https://origin.test",
  ORIGIN_SECRET: "s".repeat(40),
  MAX_BODY_BYTES: "1000",
  WEBHOOK_MAX_BODY_BYTES: "200",
};

function recorder(reply: () => Response = () => new Response("ok")) {
  const seen: Request[] = [];
  const fetcher = async (request: Request) => {
    seen.push(request);
    return reply();
  };
  return { seen, fetcher };
}

describe("edge worker", () => {
  it("adds the origin secret and replaces any inbound copy", async () => {
    const { seen, fetcher } = recorder();
    await handle(
      new Request("https://api.test/api/v1/ping", { headers: { "x-origin-secret": "forged" } }),
      env,
      fetcher,
    );
    expect(seen[0].headers.get("x-origin-secret")).toBe(env.ORIGIN_SECRET);
    expect(seen[0].url).toBe("https://origin.test/api/v1/ping");
  });

  it("forwards the real client address and country, dropping forged ones", async () => {
    const { seen, fetcher } = recorder();
    await handle(
      new Request("https://api.test/api/v1/ping", {
        headers: {
          "cf-connecting-ip": "203.0.113.9",
          "cf-ipcountry": "IN",
          "x-client-ip": "6.6.6.6",
          "x-client-country": "ZZ",
          "x-forwarded-for": "6.6.6.6",
          "x-admin-proxy-secret": "forged",
        },
      }),
      env,
      fetcher,
    );
    const headers = seen[0].headers;
    expect(headers.get("x-client-ip")).toBe("203.0.113.9");
    expect(headers.get("x-client-country")).toBe("IN");
    expect(headers.get("x-forwarded-for")).toBeNull();
    expect(headers.get("x-admin-proxy-secret")).toBeNull();
  });

  it("strips forged address headers when Cloudflare gives none", async () => {
    const { seen, fetcher } = recorder();
    await handle(
      new Request("https://api.test/x", { headers: { "x-client-ip": "6.6.6.6" } }),
      env,
      fetcher,
    );
    expect(seen[0].headers.get("x-client-ip")).toBeNull();
  });

  it("honours custom header names and the optional admin secret", async () => {
    const { seen, fetcher } = recorder();
    await handle(
      new Request("https://api.test/x", {
        headers: { "cf-connecting-ip": "198.51.100.2", "cf-ipcountry": "DE" },
      }),
      { ...env, CLIENT_IP_HEADER: "X-Real-Client", CLIENT_COUNTRY_HEADER: "x-geo", ADMIN_PROXY_SECRET: "a".repeat(32) },
      fetcher,
    );
    expect(seen[0].headers.get("x-real-client")).toBe("198.51.100.2");
    expect(seen[0].headers.get("x-geo")).toBe("DE");
    expect(seen[0].headers.get("x-admin-proxy-secret")).toBe("a".repeat(32));
  });

  it("passes the webhook body and signature through byte for byte", async () => {
    const { seen, fetcher } = recorder();
    const raw = '{"event":"payment.captured",  "a":"\u00e9 \\/ "}\n';
    await handle(
      new Request("https://api.test/api/v1/webhooks/razorpay", {
        method: "POST",
        headers: { "x-razorpay-signature": "abc123==", "content-type": "application/json" },
        body: raw,
      }),
      env,
      fetcher,
    );
    expect(await seen[0].text()).toBe(raw);
    expect(seen[0].headers.get("x-razorpay-signature")).toBe("abc123==");
    expect(seen[0].method).toBe("POST");
  });

  it("passes Cashfree's timestamp and signature through with the raw body", async () => {
    const { seen, fetcher } = recorder();
    const raw = '{"type":"PAYMENT_SUCCESS",  "data":{"payment":{"payment_amount":500.00}}}\n';
    await handle(
      new Request("https://api.test/api/v1/webhooks/cashfree", {
        method: "POST",
        headers: {
          "x-webhook-timestamp": "1780000000000",
          "x-webhook-signature": "c2lnbmF0dXJl",
          "content-type": "application/json",
        },
        body: raw,
      }),
      env,
      fetcher,
    );
    expect(await seen[0].text()).toBe(raw);
    expect(seen[0].headers.get("x-webhook-timestamp")).toBe("1780000000000");
    expect(seen[0].headers.get("x-webhook-signature")).toBe("c2lnbmF0dXJl");
  });

  it("limits webhook bodies more tightly than other routes", async () => {
    const { seen, fetcher } = recorder();
    const big = "x".repeat(300);
    const hook = await handle(
      new Request("https://api.test/api/v1/webhooks/razorpay", { method: "POST", headers: { "content-length": "300" }, body: big }),
      env,
      fetcher,
    );
    expect(hook.status).toBe(413);
    const other = await handle(
      new Request("https://api.test/api/v1/things", { method: "POST", body: big }),
      env,
      fetcher,
    );
    expect(other.status).toBe(200);
    expect(seen).toHaveLength(1);
  });

  it("rejects a declared body above the limit and a streamed one that grows past it", async () => {
    const { fetcher } = recorder(() => new Response("never"));
    const declared = await handle(
      new Request("https://api.test/x", { method: "POST", headers: { "content-length": "5000" }, body: "x" }),
      env,
      fetcher,
    );
    expect(declared.status).toBe(413);

    const streamed = async (request: Request) => {
      await request.text();
      return new Response("done");
    };
    const stream = new ReadableStream<Uint8Array>({
      start(controller) {
        controller.enqueue(new Uint8Array(600));
        controller.enqueue(new Uint8Array(600));
        controller.close();
      },
    });
    const response = await handle(
      new Request("https://api.test/x", { method: "POST", body: stream, duplex: "half" } as RequestInit),
      env,
      streamed,
    );
    expect(response.status).toBe(413);
  });

  it.each(["/internal", "/internal/jobs/x", "/INTERNAL/schedules/daily", "/%69nternal/jobs/x", "//internal/x", "/internal%2Fjobs", "/%2569nternal/x"])(
    "answers 403 origin_not_allowed for %s without calling the origin",
    async (path) => {
      const { seen, fetcher } = recorder();
      const response = await handle(new Request(`https://api.test${path}`, { method: "POST" }), env, fetcher);
      expect(response.status).toBe(403);
      expect(await response.json()).toEqual({ code: "origin_not_allowed" });
      expect(seen).toHaveLength(0);
    },
  );

  it("does not block look-alike public paths", () => {
    expect(isInternalPath("/internalx")).toBe(false);
    expect(isInternalPath("/api/v1/internal")).toBe(false);
  });

  it("passes cookies in both directions and keeps several Set-Cookie headers", async () => {
    const reply = () => {
      const headers = new Headers();
      headers.append("set-cookie", "__Host-a=1; Secure; Path=/");
      headers.append("set-cookie", "__Host-b=2; Secure; Path=/");
      return new Response("ok", { headers });
    };
    const { seen, fetcher } = recorder(reply);
    const response = await handle(
      new Request("https://api.test/x", { headers: { cookie: "__Host-a=1" } }),
      env,
      fetcher,
    );
    expect(seen[0].headers.get("cookie")).toBe("__Host-a=1");
    expect(response.headers.getSetCookie()).toHaveLength(2);
  });

  it("streams the response body without buffering and marks it uncacheable", async () => {
    let release!: () => void;
    const gate = new Promise<void>((resolve) => (release = resolve));
    const body = new ReadableStream<Uint8Array>({
      async start(controller) {
        controller.enqueue(new TextEncoder().encode("first"));
        await gate;
        controller.enqueue(new TextEncoder().encode("second"));
        controller.close();
      },
    });
    const { fetcher } = recorder(() => new Response(body));
    const response = await handle(new Request("https://api.test/x"), env, fetcher);
    expect(response.headers.get("cache-control")).toBe("private, no-store");
    const reader = (response.body as ReadableStream<Uint8Array>).getReader();
    expect(new TextDecoder().decode((await reader.read()).value)).toBe("first");
    release();
    expect(new TextDecoder().decode((await reader.read()).value)).toBe("second");
  });

  it("replaces a bare max-age that Cloudflare added", async () => {
    const { fetcher } = recorder(() => new Response("{}", { headers: { "cache-control": "max-age=14400" } }));
    const response = await handle(new Request("https://api.test/x"), env, fetcher);
    expect(response.headers.get("cache-control")).toBe("private, no-store");
  });

  it("keeps the origin's own cache-control and status", async () => {
    const { fetcher } = recorder(
      () => new Response("gone", { status: 404, headers: { "cache-control": "private, max-age=0" } }),
    );
    const response = await handle(new Request("https://api.test/x"), env, fetcher);
    expect(response.status).toBe(404);
    expect(response.headers.get("cache-control")).toBe("private, max-age=0");
  });

  it("does not follow redirects and answers 502 when the origin is down", async () => {
    const { seen, fetcher } = recorder();
    await handle(new Request("https://api.test/x"), env, fetcher);
    expect(seen[0].redirect).toBe("manual");
    const down = await handle(new Request("https://api.test/x"), env, async () => {
      throw new Error("boom");
    });
    expect(down.status).toBe(502);
    expect(await down.json()).toEqual({ code: "origin_unreachable" });
  });

  it("refuses to run without its secret", async () => {
    const { seen, fetcher } = recorder();
    const response = await handle(new Request("https://api.test/x"), { ...env, ORIGIN_SECRET: "" }, fetcher);
    expect(response.status).toBe(500);
    expect(seen).toHaveLength(0);
  });
});
