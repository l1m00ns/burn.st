import type { Finding, PhishReport, RiskLevel } from "./types";

/**
 * Browser-side port of `crates/burnst-guard/src/phishing.rs`.
 *
 * Deterministic, offline heuristics used by the web console to demonstrate the
 * anti-phishing interstitial. The desktop browser calls the Rust crate directly;
 * keep the weights in sync when the Rust rules change.
 */

const SUSPICIOUS_THRESHOLD = 25;
const DANGEROUS_THRESHOLD = 60;

interface Brand {
  name: string;
  official: string[];
  primary: string;
}

const BRANDS: Brand[] = [
  { name: "PayPal", official: ["paypal.com", "paypal.fr", "paypal.co.uk", "paypal.de"], primary: "paypal" },
  { name: "Apple", official: ["apple.com", "icloud.com", "apple.co"], primary: "apple" },
  {
    name: "Microsoft",
    official: [
      "microsoft.com",
      "live.com",
      "outlook.com",
      "office.com",
      "microsoftonline.com",
      "microsoft365.com",
      "msn.com",
      "xbox.com",
      "sharepoint.com",
      "onedrive.com",
      "azure.com",
    ],
    primary: "microsoft",
  },
  {
    name: "Google",
    official: ["google.com", "google.fr", "gmail.com", "youtube.com", "google.co.uk", "google.de"],
    primary: "google",
  },
  {
    name: "Amazon",
    official: [
      "amazon.com",
      "amazon.fr",
      "amazon.co.uk",
      "amazon.de",
      "amazon.es",
      "amazon.it",
      "amazon.ca",
      "amazon.nl",
      "amazon.pl",
      "amazon.se",
      "amazon.com.be",
    ],
    primary: "amazon",
  },
  { name: "Netflix", official: ["netflix.com"], primary: "netflix" },
  { name: "Meta", official: ["facebook.com", "fb.com", "instagram.com", "whatsapp.com", "meta.com", "messenger.com"], primary: "facebook" },
  { name: "GitHub", official: ["github.com"], primary: "github" },
  { name: "Steam", official: ["steampowered.com", "steamcommunity.com", "steamgames.com", "valvesoftware.com"], primary: "steampowered" },
  { name: "Discord", official: ["discord.com", "discord.gg", "discordapp.com"], primary: "discord" },
  { name: "Dropbox", official: ["dropbox.com"], primary: "dropbox" },
  { name: "LinkedIn", official: ["linkedin.com"], primary: "linkedin" },
  { name: "X", official: ["x.com", "twitter.com"], primary: "twitter" },
  { name: "TikTok", official: ["tiktok.com"], primary: "tiktok" },
  { name: "Telegram", official: ["telegram.org", "t.me"], primary: "telegram" },
  { name: "Binance", official: ["binance.com"], primary: "binance" },
  { name: "Coinbase", official: ["coinbase.com"], primary: "coinbase" },
  { name: "Ledger", official: ["ledger.com"], primary: "ledger" },
  { name: "MetaMask", official: ["metamask.io"], primary: "metamask" },
  { name: "Airbnb", official: ["airbnb.com", "airbnb.fr", "airbnb.co.uk"], primary: "airbnb" },
  { name: "Booking", official: ["booking.com"], primary: "booking" },
  { name: "DHL", official: ["dhl.com", "dhl.fr", "dhl.de"], primary: "dhl" },
  { name: "Chronopost", official: ["chronopost.fr"], primary: "chronopost" },
  { name: "La Poste", official: ["laposte.fr", "laposte.net"], primary: "laposte" },
  { name: "Colissimo", official: ["colissimo.fr"], primary: "colissimo" },
  { name: "Mondial Relay", official: ["mondialrelay.fr"], primary: "mondialrelay" },
  { name: "Ameli", official: ["ameli.fr"], primary: "ameli" },
  { name: "Impots.gouv", official: ["impots.gouv.fr"], primary: "impots" },
  { name: "CAF", official: ["caf.fr"], primary: "caf" },
  { name: "La Banque Postale", official: ["labanquepostale.fr", "banquepostale.fr"], primary: "labanquepostale" },
  { name: "Credit Agricole", official: ["credit-agricole.fr", "credit-agricole.com"], primary: "credit-agricole" },
  { name: "Societe Generale", official: ["societegenerale.fr", "societegenerale.com"], primary: "societegenerale" },
  { name: "BNP Paribas", official: ["bnpparibas.fr", "bnpparibas.com", "mabanque.bnpparibas"], primary: "bnpparibas" },
  { name: "Credit Mutuel", official: ["creditmutuel.fr"], primary: "creditmutuel" },
  { name: "Caisse d'Epargne", official: ["caisse-epargne.fr"], primary: "caisse-epargne" },
  { name: "Banque Populaire", official: ["banquepopulaire.fr"], primary: "banquepopulaire" },
  { name: "LCL", official: ["lcl.fr"], primary: "lcl" },
  { name: "Fortuneo", official: ["fortuneo.fr"], primary: "fortuneo" },
  { name: "BoursoBank", official: ["boursobank.fr", "boursorama.com"], primary: "boursorama" },
  { name: "Revolut", official: ["revolut.com"], primary: "revolut" },
  { name: "N26", official: ["n26.com"], primary: "n26" },
  { name: "Orange", official: ["orange.fr"], primary: "orange" },
  { name: "Free", official: ["free.fr"], primary: "free" },
  { name: "SFR", official: ["sfr.fr"], primary: "sfr" },
  { name: "Bouygues Telecom", official: ["bouyguestelecom.fr"], primary: "bouyguestelecom" },
  { name: "EDF", official: ["edf.fr"], primary: "edf" },
  { name: "Engie", official: ["engie.fr"], primary: "engie" },
  { name: "SNCF", official: ["sncf.com", "sncf-connect.com", "oui.sncf"], primary: "sncf" },
];

const SUSPICIOUS_HOST_TOKENS = [
  "login", "signin", "sign-in", "verify", "verification", "secure", "security", "account", "update", "password",
  "wallet", "recover", "unlock", "confirm", "support", "billing", "invoice", "auth", "session", "validate",
];

const SUSPICIOUS_PATH_TOKENS = [
  "login", "signin", "verify", "account", "password", "wallet", "recover", "unlock", "billing", "payment",
  "identifiez", "connexion", "verification", "motdepasse", "remboursement",
];

const RISKY_TLDS = [
  ".zip", ".mov", ".top", ".xyz", ".click", ".link", ".gq", ".tk", ".ml", ".cf", ".work", ".rest", ".cam",
  ".buzz", ".icu", ".sbs", ".cfd", ".monster", ".quest", ".lol", ".autos", ".bond", ".cyou", ".shop", ".store",
];

const REDIRECT_PARAMS = ["url=", "redirect=", "next=", "continue=", "return=", "returnurl=", "goto=", "target=", "dest="];

const MULTI_PART_SUFFIXES = new Set([
  "co.uk", "org.uk", "ac.uk", "gov.uk", "me.uk", "com.br", "com.au", "net.au", "org.au", "co.nz", "co.za",
  "co.in", "com.mx", "com.ar", "com.tr", "com.co", "com.cn", "com.hk", "com.sg", "co.kr", "com.tw", "co.id",
  "co.il", "co.th", "com.ph", "com.vn", "com.my", "com.pe", "com.uy", "com.ve", "co.ke", "com.ng", "com.eg",
  "com.sa",
]);

export function registrableDomain(host: string): string {
  const clean = host.trim().toLowerCase().replace(/\.+$/, "");
  if (!clean || isIpLiteral(clean)) return clean;
  const labels = clean.split(".").filter(Boolean);
  if (labels.length <= 2) return labels.join(".");
  const lastTwo = labels.slice(-2).join(".");
  if (MULTI_PART_SUFFIXES.has(lastTwo)) return labels.slice(-3).join(".");
  return labels.slice(-2).join(".");
}

function isIpLiteral(host: string): boolean {
  if (/^\d{1,3}(\.\d{1,3}){3}$/.test(host)) return true;
  return host.includes(":") || host.startsWith("[");
}

const SKELETON_MAP: Record<string, string> = {
  // Cyrillic
  "а": "a", "в": "b", "е": "e", "ё": "e", "к": "k", "м": "m", "н": "h", "о": "o", "р": "p", "с": "c",
  "т": "t", "у": "y", "х": "x", "ѕ": "s", "і": "i", "ї": "i", "ј": "j", "ԁ": "d", "һ": "h", "ӏ": "l",
  "ԛ": "q", "ԝ": "w", "г": "r", "п": "n", "и": "u", "ц": "u", "ш": "w", "щ": "w", "ь": "b", "ъ": "b",
  "я": "r", "ф": "f", "з": "3", "ч": "4", "б": "6", "д": "d", "ж": "x", "л": "n", "э": "e", "ю": "u",
  // Greek
  "α": "a", "β": "b", "γ": "y", "δ": "d", "ε": "e", "ζ": "z", "η": "n", "θ": "o", "ι": "i", "κ": "k",
  "λ": "l", "μ": "u", "ν": "v", "ξ": "x", "ο": "o", "π": "n", "ρ": "p", "σ": "o", "ς": "c", "τ": "t",
  "υ": "u", "φ": "f", "χ": "x", "ψ": "w", "ω": "w",
  // Leet digits
  "0": "o", "1": "l", "3": "e", "4": "a", "5": "s", "7": "t", "8": "b", "9": "g",
};

export function skeleton(input: string): string {
  let out = "";
  for (const ch of input) out += SKELETON_MAP[ch] ?? ch;
  return out.replace(/rn/g, "m").replace(/vv/g, "w").replace(/cl/g, "d");
}

export function levenshtein(a: string, b: string): number {
  const aa = Array.from(a);
  const bb = Array.from(b);
  let prev = Array.from({ length: bb.length + 1 }, (_, i) => i);
  let cur = new Array<number>(bb.length + 1).fill(0);
  for (let i = 0; i < aa.length; i++) {
    cur[0] = i + 1;
    for (let j = 0; j < bb.length; j++) {
      const cost = aa[i] === bb[j] ? 0 : 1;
      cur[j + 1] = Math.min(prev[j] + cost, prev[j + 1] + 1, cur[j] + 1);
    }
    [prev, cur] = [cur, prev];
  }
  return prev[bb.length];
}

function isOfficialDomain(domain: string): boolean {
  const clean = domain.replace(/^www\./, "");
  return BRANDS.some((b) =>
    b.official.some((official) => {
      const off = official.replace(/^www\./, "");
      return clean === off || clean.endsWith(`.${off}`);
    }),
  );
}

function isOfficialHost(host: string): boolean {
  return BRANDS.some((b) =>
    b.official.some((official) => {
      const off = official.replace(/^www\./, "");
      return host === off || host.endsWith(`.${off}`);
    }),
  );
}

function push(reasons: Finding[], code: string, message: string, weight: number): void {
  if (reasons.some((r) => r.code === code)) return;
  reasons.push({ code, message, weight });
}

function levelFor(score: number): RiskLevel {
  if (score >= DANGEROUS_THRESHOLD) return "dangerous";
  if (score >= SUSPICIOUS_THRESHOLD) return "suspicious";
  return "safe";
}

function finalize(report: PhishReport): PhishReport {
  const total = report.reasons.reduce((sum, r) => sum + r.weight, 0);
  report.score = Math.max(0, Math.min(100, total));
  report.level = levelFor(report.score);
  return report;
}

export function analyzeUrl(raw: string): PhishReport {
  const trimmed = raw.trim();
  const report: PhishReport = {
    url: trimmed,
    host: "",
    domain: "",
    score: 0,
    level: "safe",
    reasons: [],
  };

  let parsed: URL;
  try {
    parsed = new URL(trimmed);
  } catch {
    if (trimmed.includes("://") || trimmed.toLowerCase().startsWith("http")) {
      push(report.reasons, "url-illegible", "URL illisible ou mal formée", 20);
    }
    return finalize(report);
  }

  const scheme = parsed.protocol.replace(/:$/, "").toLowerCase();
  if (scheme !== "http" && scheme !== "https") return report;

  const host = parsed.hostname.replace(/\.+$/, "").toLowerCase();
  if (!host) return finalize(report);
  report.host = host;

  const isIp = isIpLiteral(host);
  if (isIp) push(report.reasons, "ip-litterale", "Adresse IP brute au lieu d'un nom de domaine", 30);

  const domain = registrableDomain(host);
  report.domain = domain;

  if (scheme === "http") push(report.reasons, "http-clair", "Connexion non chiffrée (HTTP)", 12);
  if (parsed.port && parsed.port !== "80" && parsed.port !== "443") {
    push(report.reasons, "port-inhabituel", `Port non standard (${parsed.port})`, 8);
  }

  if (parsed.username || parsed.password) {
    push(
      report.reasons,
      "userinfo-trompeur",
      "Identifiants placés avant le @ : le vrai site est celui qui suit le @",
      55,
    );
  }

  const path = parsed.pathname.toLowerCase();
  const query = (parsed.search ? parsed.search.slice(1) : "").toLowerCase();

  // Punycode / IDN: the browser URL parser already folded Unicode labels.
  if (host.split(".").some((label) => label.startsWith("xn--"))) {
    push(report.reasons, "idn", "Nom de domaine internationalisé (punycode) à vérifier", 10);
  }

  if (!isIp) {
    const regLabel = domain.split(".")[0] ?? "";
    const regSkeleton = skeleton(regLabel);
    const regTokens = regLabel.split(/[-_]/).filter(Boolean);
    const subdomain = host.endsWith(domain) ? host.slice(0, host.length - domain.length) : host;
    const subTokens = subdomain.split(/[.\-_]/).filter(Boolean);
    const pathTokens = path.split(/[/\-_.]/).filter(Boolean);

    let best: { weight: number; code: string; detail: string } | null = null;
    const consider = (weight: number, code: string, detail: string) => {
      if (!best || weight > best.weight) best = { weight, code, detail };
    };

    if (!isOfficialHost(host)) {
      for (const brand of BRANDS) {
        const primarySkel = skeleton(brand.primary);
        const brandLower = brand.name.toLowerCase().replace(/\s+/g, "");
        const nameSkel = skeleton(brandLower);

        // 1. Exact look-alike of the registrable label or one of its tokens.
        for (const skel of [primarySkel, nameSkel]) {
          if (skel.length >= 5) {
            const matchesLabel = regSkeleton === skel || regTokens.some((t) => skeleton(t) === skel);
            if (matchesLabel) {
              consider(
                62,
                "marque-usurpee",
                `Utilise l'apparence de la marque ${brand.name} sur un domaine qui n'est pas le sien`,
              );
              break;
            }
          }
        }

        // 2. Brand token in a subdomain or path of an unrelated domain.
        const subMatch = subTokens.some(
          (t) => (brand.primary.length >= 3 && t === brand.primary) || (brandLower.length >= 3 && t === brandLower),
        );
        if (subMatch) {
          consider(48, "marque-sous-domaine", `Place la marque ${brand.name} dans un sous-domaine d'un autre domaine`);
        }

        const pathMatch = pathTokens.some(
          (t) => (brand.primary.length >= 4 && t === brand.primary) || (brandLower.length >= 4 && t === brandLower),
        );
        if (pathMatch) {
          consider(34, "marque-chemin", `Place la marque ${brand.name} dans le chemin d'un site qui n'est pas le sien`);
        }

        // 3. Close edit distance to the official primary label.
        if (regLabel.length >= 4 && !isOfficialDomain(domain)) {
          const maxDist = brand.primary.length >= 10 ? 2 : brand.primary.length >= 5 ? 1 : 0;
          if (maxDist > 0 && regLabel !== brand.primary) {
            const dist = levenshtein(regLabel, brand.primary);
            if (
              dist > 0 &&
              dist <= maxDist &&
              Math.abs(regLabel.length - brand.primary.length) <= maxDist
            ) {
              consider(58, "domaine-ressemblant", `Domaine très proche de ${brand.primary} (écart de ${dist} caractère(s))`);
            }
          }
        }
      }
    }
    if (best) {
      const chosen = best as { weight: number; code: string; detail: string };
      push(report.reasons, chosen.code, chosen.detail, chosen.weight);
    }

    // Host structure.
    const labels = host.split(".").filter(Boolean);
    if (labels.length >= 5) push(report.reasons, "sous-domaines", "Nombre inhabituel de sous-domaines", 8);
    const hyphens = (regLabel.match(/-/g) ?? []).length;
    if (hyphens >= 2) push(report.reasons, "tirets", "Nom de domaine composé de nombreux tirets", 6);
    if (host.length > 45) push(report.reasons, "host-long", "Nom d'hôte anormalement long", 6);
    const digitCount = (regLabel.match(/[0-9]/g) ?? []).length;
    if (digitCount >= 4 && digitCount * 3 >= regLabel.length) {
      push(report.reasons, "domaine-numerique", "Domaine essentiellement numérique", 8);
    }

    const tokenHits: string[] = [];
    for (const token of SUSPICIOUS_HOST_TOKENS) {
      const inHost = labels.some((label) => label.split("-").some((part) => part === token));
      const inPath = path.split(/[/\-_.]/).some((part) => part === token);
      if ((inHost || (inPath && token !== "auth" && token !== "session")) && !tokenHits.includes(token)) {
        tokenHits.push(token);
      }
    }
    if (tokenHits.length > 0) {
      push(
        report.reasons,
        "mots-cles",
        `Mots-clés de connexion dans l'URL : ${tokenHits.join(", ")}`,
        Math.min(tokenHits.length * 8, 16),
      );
    }
    if (scheme === "http" && tokenHits.some((t) => SUSPICIOUS_PATH_TOKENS.includes(t))) {
      push(report.reasons, "http-login", "Page de connexion servie en clair (HTTP)", 10);
    }

    for (const tld of RISKY_TLDS) {
      if (domain.endsWith(tld) && !isOfficialDomain(domain)) {
        push(report.reasons, "tld-risque", `Extension de domaine à fort taux d'abus (${tld})`, 12);
        break;
      }
    }

    const lowerUrl = trimmed.toLowerCase();
    const redirectHit = REDIRECT_PARAMS.some(
      (p) => lowerUrl.includes(p) && (query.includes("http") || query.includes("%3a%2f%2f") || lowerUrl.includes("=//")),
    );
    if (
      redirectHit &&
      report.reasons.some((r) => r.code === "mots-cles" || (r.weight > 0 && r.code !== "http-clair"))
    ) {
      push(report.reasons, "redirection", "Redirection vers une autre destination encodée dans l'URL", 12);
    }
    if (trimmed.length > 140) push(report.reasons, "url-longue", "URL très longue (obfuscation possible)", 5);
  }

  // Official domains never accumulate structural penalties beyond transport.
  if (isOfficialDomain(domain) || isOfficialHost(host)) {
    report.reasons = report.reasons.filter((r) =>
      ["http-clair", "port-inhabituel", "ip-litterale"].includes(r.code),
    );
  }

  return finalize(report);
}

export function riskLabel(level: RiskLevel): string {
  if (level === "dangerous") return "Dangereux";
  if (level === "suspicious") return "Suspect";
  return "Sûr";
}
