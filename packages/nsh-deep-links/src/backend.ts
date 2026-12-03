import type { LinkKind } from "./links";

export interface DeepLinksBackend {
  initialUrl(): Promise<string | null>;
  nextUrl(): Promise<string>;
  cancelWait(): void;
  webLinkKind(): LinkKind | null;
}
