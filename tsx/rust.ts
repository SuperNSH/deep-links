import { NativeDeepLinks } from "nsh-deep-links/native";
import type { DeepLinksBackend } from "./backend";
import { asDeepLinksError } from "./errors";
import type { LinkKind } from "./links";

const KINDS: LinkKind[] = ["universal", "app", "custom", "web"];

export function registerWebScheme(scheme: string): void {
  try {
    NativeDeepLinks.registerWebScheme(scheme);
  } catch (error) {
    throw asDeepLinksError(error);
  }
}

export function listenForAddressMoves(): void {
  try {
    NativeDeepLinks.listenForAddressMoves();
  } catch (error) {
    throw asDeepLinksError(error);
  }
}

export function rustBackend(): DeepLinksBackend {
  return new RustBackend();
}

class RustBackend implements DeepLinksBackend {
  private readonly native = new NativeDeepLinks();

  async initialUrl(): Promise<string | null> {
    try {
      return (await this.native.initialUrl()) ?? null;
    } catch (error) {
      throw asDeepLinksError(error);
    }
  }

  async nextUrl(): Promise<string> {
    try {
      return await this.native.nextUrl(this.native.waitTicket());
    } catch (error) {
      throw asDeepLinksError(error);
    }
  }

  cancelWait(): void {
    this.native.cancelWait();
  }

  webLinkKind(): LinkKind | null {
    const kind = this.native.webLinkKind();
    return KINDS.find((known) => known === kind) ?? null;
  }
}
