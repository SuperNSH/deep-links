import { NativeDeepLinks } from "nsh-deep-links/native";

export const MAX_URL_LEN: number = NativeDeepLinks.maxUrlLen();

export const MAX_PENDING: number = NativeDeepLinks.maxPending();

export function checkUrl(url: string, schemes: string[]): string | null {
  return NativeDeepLinks.checkUrl(url, schemes) ?? null;
}

export function checkScheme(scheme: string): string | null {
  return NativeDeepLinks.checkScheme(scheme) ?? null;
}
