import type { DeepLinksBackend } from "./backend";
import { MAX_URL_LEN, checkUrl } from "./core";
import { DeepLinksError, asDeepLinksError, deepLinksError } from "./errors";
import type { RouteMatch, RouteTable } from "./routes";
import { rustBackend } from "./rust";

export type LinkKind = "universal" | "app" | "custom" | "web" | "app-uri";

const SETTLE_MS = 1000;

export interface Link {
  url: string;
  kind: LinkKind;
  route: RouteMatch;
}

interface Shared {
  backend: DeepLinksBackend;
  routes: RouteTable;
  busy: boolean;
  stopped: boolean;
  initial: Promise<Link | null> | null;
  held: Link | null;
  cancelled: (() => void) | null;
}

export class DeepLinks {
  private readonly shared: Shared;

  constructor(backend: DeepLinksBackend, routes: RouteTable) {
    this.shared = { backend, routes, busy: false, stopped: false, initial: null, held: null, cancelled: null };
  }

  static platform(routes: RouteTable): DeepLinks {
    return new DeepLinks(rustBackend(), routes);
  }

  routes(): RouteTable {
    return this.shared.routes;
  }

  initial(): Promise<Link | null> {
    if (this.shared.initial === null) {
      this.shared.initial = (async () => {
        let raw: string | null;
        try {
          raw = await this.shared.backend.initialUrl();
        } catch (error) {
          throw asDeepLinksError(error);
        }
        return raw === null ? null : resolveLink(this.shared, raw);
      })();
    }
    return this.shared.initial;
  }

  next(): Promise<Link> {
    return this.wait(null);
  }

  nextWithin(timeoutMs: number): Promise<Link> {
    if (!(timeoutMs > 0)) {
      return Promise.reject(deepLinksError("ERR_DEEP_LINKS_INVALID_ARGUMENT", "a deadline is longer than zero"));
    }
    return this.wait(timeoutMs);
  }

  private wait(timeoutMs: number | null): Promise<Link> {
    const shared = this.shared;
    if (shared.stopped) return Promise.reject(deepLinksError("ERR_DEEP_LINKS_CANCELLED", "delivery was stopped"));
    if (shared.busy) return Promise.reject(deepLinksError("ERR_DEEP_LINKS_BUSY"));
    shared.busy = true;
    return new Promise<Link>((resolve, reject) => {
      let settled = false;
      let timer: ReturnType<typeof setTimeout> | null = null;
      let timedOut = false;
      const settle = (answer: { ok: true; url: string } | { ok: false; error: DeepLinksError }) => {
        if (settled) return;
        settled = true;
        if (timer !== null) clearTimeout(timer);
        shared.cancelled = null;
        shared.busy = false;
        if (!answer.ok) {
          reject(answer.error);
          return;
        }
        try {
          resolve(resolveLink(shared, answer.url));
        } catch (error) {
          reject(asDeepLinksError(error));
        }
      };
      const timeout = () => settle({ ok: false, error: deepLinksError("ERR_DEEP_LINKS_TIMEOUT") });
      shared.cancelled = () => {
        if (timer !== null) clearTimeout(timer);
        timer = setTimeout(
          () => settle({ ok: false, error: deepLinksError("ERR_DEEP_LINKS_CANCELLED") }),
          SETTLE_MS,
        );
      };
      if (timeoutMs !== null) {
        timer = setTimeout(() => {
          timedOut = true;
          timer = setTimeout(timeout, SETTLE_MS);
          shared.backend.cancelWait();
        }, timeoutMs);
      }
      shared.backend.nextUrl().then(
        (url) => settle({ ok: true, url }),
        (error: unknown) => (timedOut ? timeout() : settle({ ok: false, error: asDeepLinksError(error) })),
      );
    });
  }

  async stop(): Promise<boolean> {
    const busy = this.shared.busy;
    this.shared.stopped = true;
    if (busy) {
      this.shared.cancelled?.();
      this.shared.backend.cancelWait();
    }
    return busy;
  }

  pending(): PendingLink {
    return new PendingLink(this.shared);
  }

  resolve(url: string): Link {
    return resolveLink(this.shared, url);
  }
}

export class PendingLink {
  constructor(private readonly shared: Shared) {}

  hold(link: Link): void {
    this.shared.held = link;
  }

  claim(): Link | null {
    const held = this.shared.held;
    this.shared.held = null;
    return held;
  }

  clear(): void {
    this.shared.held = null;
  }

  held(): Link | null {
    return this.shared.held;
  }
}

function utf8Length(text: string): number {
  let bytes = 0;
  for (const char of text) {
    const code = char.codePointAt(0) ?? 0;
    bytes += code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x10000 ? 3 : 4;
  }
  return bytes;
}

function parsed(raw: string): URL | null {
  try {
    return new URL(raw);
  } catch {
    return null;
  }
}

function resolveLink(shared: Shared, raw: string): Link {
  const routes = shared.routes;
  let kind: LinkKind;
  if (checkUrl(raw, ["http", "https"]) === null) {
    const url = parsed(raw);
    if (url === null || url.hostname === "") throw deepLinksError("ERR_DEEP_LINKS_INVALID_URL");
    const authority = url.port === "" ? url.hostname : `${url.hostname}:${url.port}`;
    const scheme = url.protocol.replace(/:$/, "");
    if (!routes.allowsHost(scheme, authority)) throw deepLinksError("ERR_DEEP_LINKS_HOST_NOT_ALLOWED");
    const web = shared.backend.webLinkKind();
    if (web === null) {
      throw deepLinksError("ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM", "this platform delivers no verified web links");
    }
    kind = web;
  } else if (checkUrl(raw, routes.claimedSchemes()) === null) {
    kind = "custom";
  } else {
    throw refusal(raw);
  }
  return { url: raw, kind, route: routes.matchUrl(raw) };
}

function refusal(raw: string): DeepLinksError {
  if (utf8Length(raw) > MAX_URL_LEN) return deepLinksError("ERR_DEEP_LINKS_URL_TOO_LARGE");
  if (/[\s\p{Cc}]/u.test(raw)) {
    return deepLinksError("ERR_DEEP_LINKS_INVALID_URL", "a link has no whitespace or control characters");
  }
  if (parsed(raw) === null) return deepLinksError("ERR_DEEP_LINKS_INVALID_URL", "a link is an absolute URL");
  return deepLinksError("ERR_DEEP_LINKS_DISALLOWED_SCHEME");
}
