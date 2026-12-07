import type { DeepLinksBackend } from "./backend";
import { deepLinksError } from "./errors";

export function unsupportedBackend(): DeepLinksBackend {
  return {
    initialUrl: async () => null,
    nextUrl: () =>
      Promise.reject(deepLinksError("ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM", "this platform delivers no links")),
    cancelWait: () => {},
    webLinkKind: () => null,
  };
}
