import { NEWTAB_URL, SEARCH_ENGINES } from "./data";
import type { SearchEngineId } from "./types";

/**
 * Mirror of `burnst_core::search::resolve_address_bar` for the web console:
 * a string with a scheme or a plausible host becomes a URL, anything else
 * goes to the selected search engine.
 */
export function resolveInput(raw: string, engineId: SearchEngineId): { url: string; isSearch: boolean } | null {
  const input = raw.trim();
  if (!input) return null;

  if (input === NEWTAB_URL || input === "about:newtab" || input === "burnst://newtab") {
    return { url: NEWTAB_URL, isSearch: false };
  }
  if (/^https?:\/\//i.test(input)) {
    return { url: input, isSearch: false };
  }
  if (/^[a-z][a-z0-9+.-]*:/i.test(input)) {
    // Unknown scheme (mailto:, javascript:, file:…): treat as a search query.
    const engine = SEARCH_ENGINES.find((e) => e.id === engineId) ?? SEARCH_ENGINES[0];
    return { url: engine.template(input), isSearch: true };
  }

  // localhost, IPv4, or a hostname with a dot and a plausible TLD, optionally with port/path.
  const looksLikeHost =
    /^localhost(:\d+)?([/?#].*)?$/i.test(input) ||
    /^(\d{1,3}\.){3}\d{1,3}(:\d+)?([/?#].*)?$/.test(input) ||
    /^[^\s/]+\.[a-z]{2,}(:\d+)?([/?#].*)?$/i.test(input);

  if (looksLikeHost) {
    return { url: `https://${input}`, isSearch: false };
  }

  const engine = SEARCH_ENGINES.find((e) => e.id === engineId) ?? SEARCH_ENGINES[0];
  return { url: engine.template(input), isSearch: true };
}

export interface SearchQuery {
  engine: string;
  query: string;
}

/** Extract { engine, query } when a URL points at a known search engine results page. */
export function searchQueryOf(url: string): SearchQuery | null {
  try {
    const u = new URL(url);
    const host = u.hostname.replace(/^www\./, "");
    const q = u.searchParams.get("q") ?? u.searchParams.get("query");
    if (!q) return null;
    if (host === "duckduckgo.com") return { engine: "DuckDuckGo", query: q };
    if (host === "search.brave.com") return { engine: "Brave Search", query: q };
    if (host === "startpage.com") return { engine: "Startpage", query: q };
    if (host === "google.com" || host.endsWith(".google.com")) return { engine: "Google", query: q };
    if (host === "bing.com") return { engine: "Bing", query: q };
    return null;
  } catch {
    return null;
  }
}

export function siteUrl(url: string): URL | null {
  try {
    return new URL(url);
  } catch {
    return null;
  }
}

export function tabTitleFor(url: string): string {
  if (url === NEWTAB_URL) return "Nouvel onglet";
  const search = searchQueryOf(url);
  if (search) return `${search.query} — ${search.engine}`;
  const u = siteUrl(url);
  if (!u) return url;
  const host = u.hostname.replace(/^www\./, "");
  if (host === "servo.org") return "Servo — moteur web en Rust";
  if (host === "github.com") {
    if (u.pathname.includes("l1m00ns/burn.st")) return "l1m00ns/burn.st — GitHub";
    return "GitHub";
  }
  if (host === "example.org" || host === "example.com") return "Example Domain";
  if (host === "developer.mozilla.org") return "MDN Web Docs";
  if (host === "rust-lang.org") return "Rust";
  if (host === "news.ycombinator.com") return "Hacker News";
  if (host === "wikipedia.org" || host.endsWith(".wikipedia.org")) return "Wikipédia";
  if (host === "book.servo.org") return "Le livre Servo";
  return host;
}
