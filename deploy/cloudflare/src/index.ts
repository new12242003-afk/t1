/**
 * Runs the website and the Rust API as two containers.
 *
 *   browser -> Cloudflare Access -> this Worker -> WebContainer -> ApiGateway -> ApiContainer -> PostgreSQL
 *
 * Only the API container knows the database password and can reach the Internet. The website
 * can reach nothing but the API, and the API has no public address.
 */
import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";

/** Exists only inside the website's container; ApiGateway answers it. */
const API_HOST = "api.internal";
/** Close to the database in London, because one page needs many queries. Only the first start ever reads it. */
const NEARBY = { locationHint: "weur" } as const;
const INACTIVITY_TIMEOUT_MS = 15 * 60 * 1000;
const STOP_TIMEOUT_MS = 10 * 1000;
const SIGTERM = 15;

type Service = {
  port: number;
  /** Answers 2xx as soon as the program takes requests. */
  healthPath: string;
  enableInternet: boolean;
  env: Record<string, string>;
};

abstract class ServiceContainer extends DurableObject<Env> {
  private starting: Promise<void> | undefined;
  private isReady = false;

  protected abstract service(): Service;

  /** Opens the few ways out of the container. Runs before it starts and again after a deploy. */
  protected async allowOutbound(_container: Container): Promise<void> {}

  override async fetch(request: Request): Promise<Response> {
    const container = this.container();
    if (!this.isReady || !container.running) {
      // Requests that arrive together share one start.
      this.starting ??= this.start(container).finally(() => {
        this.starting = undefined;
      });
      await this.starting;
    }
    // The host stays, because the website compares it with the Origin header of a request.
    const url = new URL(request.url);
    url.protocol = "http:";
    return container.getTcpPort(this.service().port).fetch(new Request(url, request), { redirect: "manual" });
  }

  private container(): Container {
    if (!this.ctx.container) throw new Error("No container is configured for this class");
    return this.ctx.container;
  }

  private async start(container: Container): Promise<void> {
    const { port, healthPath, enableInternet, env } = this.service();
    const image = container.images.base;
    if (!image) throw new Error("No image is configured for this class");

    if (container.running) await this.stopOldImage(container, image);
    await this.allowOutbound(container);
    if (!container.running) container.start({ image, instance: "basic", enableInternet, env });
    this.watch(container);
    await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);

    for (let attempt = 0; attempt < 150; attempt++) {
      try {
        const response = await container.getTcpPort(port).fetch(`http://container${healthPath}`, { signal: AbortSignal.timeout(2000) });
        await response.body?.cancel();
        if (response.ok) {
          this.isReady = true;
          return;
        }
      } catch {
        // Nothing listens on the port yet.
      }
      await scheduler.wait(200);
    }
    throw new Error(`The container does not answer on port ${port}`);
  }

  /** A deploy leaves running containers alone, so the first request after it replaces them. */
  private async stopOldImage(container: Container, image: string): Promise<void> {
    const info = await container.inspect();
    if (!info?.image || info.image === image) return;
    container.signal(SIGTERM);
    await Promise.race([container.monitor().catch(() => undefined), scheduler.wait(STOP_TIMEOUT_MS)]);
    if (container.running) await container.destroy();
  }

  private watch(container: Container): void {
    const name = this.constructor.name;
    const ended = container
      .monitor()
      .then(() => console.log(JSON.stringify({ event: "container-stopped", name })))
      .catch((error: unknown) => console.error(JSON.stringify({ event: "container-failed", name, error: String(error) })))
      .finally(() => {
        this.isReady = false;
      });
    this.ctx.waitUntil(ended);
  }
}

export class WebContainer extends ServiceContainer {
  protected service(): Service {
    return {
      port: 3000,
      healthPath: "/login",
      enableInternet: false,
      env: { API_URL: `http://${API_HOST}`, CLIENT_IP_HEADER: "x-visitor-ip" },
    };
  }

  protected override async allowOutbound(container: Container): Promise<void> {
    await container.interceptOutboundHttp(API_HOST, this.ctx.exports.ApiGateway);
  }
}

export class ApiContainer extends ServiceContainer {
  protected service(): Service {
    return {
      port: 8080,
      healthPath: "/health/live",
      enableInternet: true,
      env: { DATABASE_URL: this.env.DATABASE_URL },
    };
  }
}

/** Carries requests of the website's container to the API's container. */
export class ApiGateway extends WorkerEntrypoint<Env> {
  override fetch(request: Request): Promise<Response> {
    return this.ctx.exports.ApiContainer.getByName("api", NEARBY).fetch(request);
  }
}

function notice(status: number, text: string): Response {
  const headers = { "Content-Type": "text/plain; charset=utf-8", "Cache-Control": "no-store" };
  return new Response(text, { status, headers });
}

export default {
  async fetch(request, _env, ctx) {
    // Without Access anyone on the Internet could open the site, so nothing is served then.
    if (!ctx.access) return notice(403, "ต้องเข้าผ่าน Cloudflare Access ผู้ดูแลระบบต้องเปิด Access ให้ Worker นี้ก่อน");

    const url = new URL(request.url);
    const headers = new Headers(request.headers);
    headers.set("x-forwarded-host", url.host);
    headers.set("x-forwarded-proto", url.protocol.slice(0, -1));
    // Always overwritten, so a visitor cannot choose the address in the audit log.
    headers.delete("x-visitor-ip");
    const ip = request.headers.get("cf-connecting-ip");
    if (ip) headers.set("x-visitor-ip", ip);

    try {
      return await ctx.exports.WebContainer.getByName("web", NEARBY).fetch(new Request(request, { headers, redirect: "manual" }));
    } catch (error) {
      console.error(JSON.stringify({ event: "website-unavailable", error: String(error) }));
      return notice(503, "ระบบกำลังเริ่มทำงาน กรุณารอสักครู่แล้วเปิดหน้านี้ใหม่");
    }
  },
} satisfies ExportedHandler<Env>;
