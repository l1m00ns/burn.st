"use client";

import { useState } from "react";
import {
  AlertTriangle,
  ArrowLeft,
  ArrowRight,
  Check,
  Copy,
  ExternalLink,
  Globe,
  Lock,
  Plus,
  Search,
  ShieldAlert,
  ShieldCheck,
} from "lucide-react";

import { BrandTile } from "@/components/browser/Brand";
import { Button } from "@/components/ui/Button";
import { searchQueryOf, siteUrl } from "@/lib/resolve";

export interface PageProps {
  url: string;
  onOpen: (url: string) => void;
  onHome: () => void;
  onNewTab: () => void;
}

function engineSearchUrl(engine: string, query: string): string {
  const q = encodeURIComponent(query);
  switch (engine) {
    case "Brave Search":
      return `https://search.brave.com/search?q=${q}`;
    case "Startpage":
      return `https://www.startpage.com/sp/search?query=${q}`;
    case "Google":
      return `https://www.google.com/search?q=${q}`;
    case "Bing":
      return `https://www.bing.com/search?q=${q}`;
    default:
      return `https://duckduckgo.com/?q=${q}`;
  }
}

/* ------------------------------------------------------------------ */
/* Search results (theme-aware)                                        */
/* ------------------------------------------------------------------ */

function SearchResultsPage({ url, onOpen, onHome }: PageProps) {
  const parsed = searchQueryOf(url)!;
  const [query, setQuery] = useState(parsed.query);
  const q = parsed.query.toLowerCase();

  const allResults = [
    {
      title: "Servo — Un moteur web écrit en Rust",
      url: "https://servo.org/",
      host: "servo.org",
      snippet:
        "Servo est un moteur de rendu web écrit en Rust, conçu pour tirer parti du parallélisme et de la sécurité mémoire. Employé par des moteurs de jeu, des navigateurs et des projets embarqués.",
    },
    {
      title: "l1m00ns/burn.st — Navigateur expérimental sur Servo",
      url: "https://github.com/l1m00ns/burn.st",
      host: "github.com › l1m00ns › burn.st",
      snippet:
        "Burn.st ajoute une interface egui graphite & braise, un bouclier publicitaire, un coffre Argon2id + XChaCha20-Poly1305, un anti-hameçonnage local et un convertisseur d'extensions Chrome/Firefox.",
    },
    {
      title: "Le livre Servo — Documentation officielle",
      url: "https://book.servo.org/",
      host: "book.servo.org",
      snippet:
        "Guide du moteur Servo : architecture, pipeline de rendu, int gouche de contribution, construction du port servoshell et gestion des ressources.",
    },
    {
      title: "Rust — Le langage de programmation système",
      url: "https://www.rust-lang.org/fr/",
      host: "rust-lang.org",
      snippet:
        "Un langage rapide et sûr, sans ramasse-miettes. Garanties de mémoire, concurrence sans peur et outillage de qualité pour les projets système.",
    },
    {
      title: "MDN Web Docs — Documentation des standards du Web",
      url: "https://developer.mozilla.org/fr/",
      host: "developer.mozilla.org",
      snippet:
        "Références HTML, CSS, JavaScript et Web APIs. Les plateformes web sont documentées par la communauté Mozilla et des contributeurs du monde entier.",
    },
    {
      title: "Navigateur web — Wikipédia",
      url: "https://fr.wikipedia.org/wiki/Navigateur_web",
      host: "fr.wikipedia.org › wiki › Navigateur_web",
      snippet:
        "Un navigateur web est un logiciel conçu pour consulter et afficher les pages web. Il interprète HTML, CSS et JavaScript et s'appuie sur un moteur de rendu.",
    },
  ];

  const terms = q.split(/\s+/).filter(Boolean);
  const filtered =
    terms.length > 0
      ? allResults.filter((r) => {
          const haystack = `${r.title} ${r.snippet} ${r.url} ${r.host}`.toLowerCase();
          return terms.every((term) => haystack.includes(term));
        })
      : allResults;
  const results = filtered.length ? filtered : allResults;

  return (
    <div className="page-scroll scroll-thin h-full bg-bg">
      <div className="mx-auto max-w-[780px] px-4 py-6 sm:px-7">
        <div className="flex flex-col gap-4 sm:flex-row sm:items-center">
          <button
            type="button"
            onClick={onHome}
            className="focus-ring flex shrink-0 items-center gap-2 self-start rounded-ui"
          >
            <BrandTile size={24} />
            <span className="font-mono text-[11px] uppercase tracking-[0.08em] text-muted">Console web</span>
          </button>
          <form
            className="flex h-11 min-w-0 flex-1 items-center gap-2.5 rounded-ui border border-line bg-surface px-3 transition-colors focus-within:border-accent"
            onSubmit={(e) => {
              e.preventDefault();
              const next = query.trim();
              if (next) onOpen(engineSearchUrl(parsed.engine, next));
            }}
          >
            <Search size={15} className="shrink-0 text-muted" strokeWidth={1.9} />
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              aria-label="Rechercher"
              className="min-w-0 flex-1 bg-transparent text-[13.5px] text-ink outline-none"
            />
            <button
              type="submit"
              className="focus-ring rounded-[5px] px-2 py-1 text-[11.5px] font-medium text-accent transition-opacity hover:opacity-80"
            >
              Rechercher
            </button>
          </form>
        </div>

        <div className="mt-4 flex items-center gap-4 border-b border-line text-[12px]">
          <span className="border-b-2 border-accent pb-2 font-medium text-ink">Web</span>
          <span className="pb-2 text-muted/70">Images</span>
          <span className="pb-2 text-muted/70">Actualités</span>
          <span className="ml-auto hidden pb-2 font-mono text-[10px] text-muted sm:inline">
            {parsed.engine.toLowerCase().replace(/\s+/g, "")} · démo locale
          </span>
        </div>

        <p className="mt-4 text-[11.5px] text-muted">
          {results.length} résultat{results.length > 1 ? "s" : ""} de démonstration pour{" "}
          <span className="text-ink">« {parsed.query} »</span> — la console web n'appelle aucun moteur réel.
        </p>

        <ol className="mt-3 divide-y divide-line/70">
          {results.map((r) => (
            <li key={r.url} className="py-4 first:pt-2">
              <button type="button" onClick={() => onOpen(r.url)} className="focus-ring group block w-full rounded-ui text-left">
                <div className="flex items-center gap-2">
                  <span className="flex h-5 w-5 shrink-0 items-center justify-center rounded-[4px] border border-line bg-surface font-mono text-[8px] text-muted">
                    {r.host.slice(0, 2).toUpperCase()}
                  </span>
                  <span className="truncate font-mono text-[10.5px] text-muted">{r.host}</span>
                </div>
                <div className="mt-1.5 text-[16px] font-medium leading-6 text-accent group-hover:underline">
                  {r.title}
                </div>
                <p className="mt-1 max-w-[640px] text-[12.5px] leading-5 text-muted">{r.snippet}</p>
              </button>
            </li>
          ))}
        </ol>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Servo landing                                                       */
/* ------------------------------------------------------------------ */

function ServoPage({ onOpen }: PageProps) {
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#131110", color: "#f5f1eb" }}>
      <div className="mx-auto max-w-[1040px] px-5 pb-12 sm:px-8">
        <header className="flex items-center justify-between border-b border-[#2a2522] py-4">
          <div className="flex items-center gap-2.5">
            <span className="inline-block h-6 w-6 rounded-[6px]" style={{ background: "#ff5b2e" }} />
            <span className="font-mono text-[17px] font-medium tracking-[-0.02em]">servo</span>
          </div>
          <nav className="flex items-center gap-5 text-[12.5px]" style={{ color: "#b8b0a6" }}>
            <span className="hidden sm:inline">Fonctionnalités</span>
            <span className="hidden sm:inline">Réalisations</span>
            <button
              type="button"
              onClick={() => onOpen("https://book.servo.org/")}
              className="focus-ring rounded-[4px] transition-colors hover:text-white"
            >
              Le livre
            </button>
            <button
              type="button"
              onClick={() => onOpen("https://github.com/l1m00ns/burn.st")}
              className="focus-ring rounded-[4px] transition-colors hover:text-white"
            >
              GitHub
            </button>
          </nav>
        </header>

        <section className="pb-10 pt-12 sm:pt-16">
          <div className="mb-5 inline-flex items-center gap-2 rounded-[5px] border border-[#2f2925] px-2.5 py-1 font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#ff8f6b" }}>
            Moteur web écrit en Rust
          </div>
          <h1 className="max-w-[720px] text-[36px] font-semibold leading-[1.08] tracking-[-0.03em] sm:text-[50px]">
            Le web, rendu en parallèle.
          </h1>
          <p className="mt-5 max-w-[560px] text-[15px] leading-7" style={{ color: "#b8b0a6" }}>
            Servo est un moteur de rendu et une plateforme de navigateur écrite en Rust. Il explore un modèle
            de rendu parallèle, sûr en mémoire, pensé pour les processeurs modernes et embarqué dans Burn.st.
          </p>
          <div className="mt-7 flex flex-wrap items-center gap-3">
            <button
              type="button"
              onClick={() => onOpen("https://book.servo.org/")}
              className="focus-ring inline-flex h-10 items-center gap-2 rounded-[8px] px-4 text-[13px] font-semibold transition-opacity hover:opacity-90"
              style={{ background: "#ff5b2e", color: "#180a05" }}
            >
              Lire le livre Servo <ArrowRight size={14} strokeWidth={2.2} />
            </button>
            <button
              type="button"
              onClick={() => onOpen("https://github.com/l1m00ns/burn.st")}
              className="focus-ring inline-flex h-10 items-center gap-2 rounded-[8px] border border-[#342d28] px-4 text-[13px] font-medium transition-colors hover:bg-[#1e1a18]"
            >
              Voir Burn.st sur GitHub <ExternalLink size={13} strokeWidth={2} />
            </button>
          </div>
        </section>

        <section className="grid gap-3 border-t border-[#2a2522] pt-8 sm:grid-cols-3">
          {[
            {
              k: "01",
              t: "Parallélisme",
              d: "Layout, style et peinture sont conçus pour exploiter plusieurs cœurs plutôt qu'un seul thread propriétaire.",
            },
            {
              k: "02",
              t: "Sûreté mémoire",
              d: "Rust élimine à la compilation les erreurs de mémoire qui touchent les moteurs écrits en C++.",
            },
            {
              k: "03",
              t: "Embarquable",
              d: "Le moteur s'intègre dans des hôtes variés. Burn.st l'enveloppe via servoshell et une UI egui.",
            },
          ].map((card) => (
            <div key={card.k} className="rounded-[10px] border border-[#2a2522] p-5" style={{ background: "#191614" }}>
              <div className="font-mono text-[10px] tracking-[0.08em]" style={{ color: "#ff8f6b" }}>
                {card.k}
              </div>
              <h2 className="mt-2.5 text-[15px] font-semibold">{card.t}</h2>
              <p className="mt-1.5 text-[12.5px] leading-5" style={{ color: "#a9a198" }}>
                {card.d}
              </p>
            </div>
          ))}
        </section>

        <footer className="mt-10 flex flex-col gap-2 border-t border-[#2a2522] pt-5 text-[11px]" style={{ color: "#8d857c" }}>
          <span>Page de démonstration inspirée de servo.org — le texte réel est chargé par Servo dans l'application de bureau.</span>
        </footer>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Le livre Servo                                                      */
/* ------------------------------------------------------------------ */

function BookServoPage({ onOpen }: PageProps) {
  const chapters = ["Bienvenue", "Premiers pas", "Architecture", "Le pipeline de rendu", "Intégrer un hôte", "Contribuer"];
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#faf9f6", color: "#202226" }}>
      <div className="mx-auto flex max-w-[1060px] flex-col px-5 sm:px-8">
        <header className="flex items-center justify-between border-b py-4" style={{ borderColor: "#e5e1d8" }}>
          <button type="button" onClick={() => onOpen("https://servo.org/")} className="focus-ring flex items-center gap-2 rounded-[5px]">
            <span className="inline-block h-5 w-5 rounded-[5px]" style={{ background: "#ff5b2e" }} />
            <span className="font-mono text-[14px] font-medium">servo · book</span>
          </button>
          <span className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#77736b" }}>
            Documentation
          </span>
        </header>

        <div className="flex gap-10 py-8">
          <aside className="hidden w-[200px] shrink-0 md:block">
            <div className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#8a857b" }}>
              Sommaire
            </div>
            <ul className="mt-3 space-y-1 text-[12.5px]">
              {chapters.map((c, i) => (
                <li
                  key={c}
                  className="rounded-[6px] px-2 py-1.5"
                  style={i === 0 ? { background: "#f0ece3", fontWeight: 600 } : { color: "#5c5952" }}
                >
                  {c}
                </li>
              ))}
            </ul>
          </aside>

          <main className="min-w-0 max-w-[640px] flex-1">
            <div className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#b0492a" }}>
              Bienvenue
            </div>
            <h1 className="mt-2 text-[30px] font-semibold tracking-[-0.02em]">Le livre Servo</h1>
            <p className="mt-4 text-[14px] leading-7" style={{ color: "#45433e" }}>
              Servo est un moteur de navigateur expérimental écrit en Rust. Ce livre décrit son architecture, son
              pipeline de rendu, ses outils de développement et la manière de l'intégrer dans une application hôte.
            </p>
            <div className="mt-6 rounded-[8px] border p-4 pl-5" style={{ borderColor: "#e3ddd1", background: "#fffdf9", borderLeft: "3px solid #d64b2a" }}>
              <div className="text-[13px] font-semibold">Burn.st s'appuie sur ce moteur</div>
              <p className="mt-1 text-[12.5px] leading-5" style={{ color: "#5b574f" }}>
                Le fork Burn.st ajoute l'interface graphite & braise, le bouclier, le coffre et l'anti-hameçonnage
                autour de servoshell. Le code vit dans un workspace Rust séparé.
              </p>
            </div>

            <h2 className="mt-8 text-[20px] font-semibold tracking-[-0.01em]">Commencer</h2>
            <p className="mt-2 text-[13.5px] leading-6" style={{ color: "#45433e" }}>
              Clonez le dépôt, installez la chaîne d'outils Rust du projet avec <code className="rounded bg-[#efece5] px-1 py-0.5 font-mono text-[11.5px]">./mach bootstrap</code>, puis
              construisez le port <code className="rounded bg-[#efece5] px-1 py-0.5 font-mono text-[11.5px]">servoshell</code> pour lancer le navigateur.
            </p>
            <div className="mt-5 grid gap-3 sm:grid-cols-2">
              {[
                { t: "Architecture", d: "Constellation, script, layout, compositing." },
                { t: "Guide de contribution", d: "Politique du projet et bons premiers tickets." },
              ].map((c) => (
                <button
                  key={c.t}
                  type="button"
                  onClick={() => onOpen("https://servo.org/")}
                  className="focus-ring rounded-[8px] border p-4 text-left transition-colors hover:bg-[#f2eee6]"
                  style={{ borderColor: "#e3ddd1" }}
                >
                  <div className="text-[13px] font-semibold">{c.t}</div>
                  <div className="mt-1 text-[12px]" style={{ color: "#6a665e" }}>{c.d}</div>
                </button>
              ))}
            </div>
          </main>
        </div>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* GitHub repository                                                   */
/* ------------------------------------------------------------------ */

function GithubPage({ onOpen }: PageProps) {
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#0d1117", color: "#e6edf3" }}>
      <div style={{ background: "#010409", borderBottom: "1px solid #21262d" }}>
        <div className="mx-auto flex max-w-[1080px] items-center justify-between gap-4 px-5 py-3 sm:px-8">
          <div className="flex items-center gap-3">
            <span className="flex h-7 w-7 items-center justify-center rounded-full" style={{ background: "#30363d" }}>
              <span className="font-mono text-[10px]">GH</span>
            </span>
            <span className="text-[13px] font-semibold">github.com</span>
          </div>
          <div className="hidden h-7 w-[280px] items-center rounded-[6px] border px-2.5 font-mono text-[10.5px] sm:flex" style={{ borderColor: "#30363d", color: "#7d8590" }}>
            Rechercher ou accéder à…
          </div>
        </div>
      </div>

      <div className="mx-auto max-w-[1080px] px-5 py-7 sm:px-8">
        <div className="flex flex-wrap items-center gap-2 text-[19px]">
          <span style={{ color: "#7d8590" }}>l1m00ns /</span>
          <span className="font-semibold">burn.st</span>
          <span className="ml-1 rounded-full border px-2 py-0.5 text-[10.5px]" style={{ borderColor: "#30363d", color: "#7d8590" }}>
            Public
          </span>
        </div>
        <p className="mt-2 max-w-[640px] text-[13px] leading-5" style={{ color: "#8b949e" }}>
          Navigateur Rust expérimental sur Servo : interface graphite & braise, bouclier, coffre, anti-hameçonnage,
          Tor, convertisseur d'extensions Chrome/Firefox.
        </p>

        <div className="mt-5 flex gap-5 border-b text-[12.5px]" style={{ borderColor: "#21262d" }}>
          <span className="flex items-center gap-1.5 border-b-2 pb-2.5 font-semibold" style={{ borderColor: "#f78166" }}>
            Code
          </span>
          <span className="pb-2.5" style={{ color: "#8b949e" }}>Issues</span>
          <span className="pb-2.5" style={{ color: "#8b949e" }}>Pull requests</span>
        </div>

        <div className="mt-5 flex flex-col gap-6 lg:flex-row">
          <div className="min-w-0 flex-1">
            <div className="flex flex-wrap items-center gap-2 border rounded-t-[6px] px-3 py-2 text-[11.5px]" style={{ borderColor: "#30363d", background: "#161b22" }}>
              <span className="font-semibold">main</span>
              <span style={{ color: "#8b949e" }}>· 3 commits · workspace Rust + Next.js</span>
            </div>
            <div className="rounded-b-[6px] border border-t-0 p-5" style={{ borderColor: "#30363d", background: "#0d1117" }}>
              <h2 className="flex items-center gap-2 border-b pb-3 text-[18px] font-semibold" style={{ borderColor: "#21262d" }}>
                README.md
              </h2>
              <div className="mt-4 space-y-3 text-[13px] leading-6" style={{ color: "#b1bac4" }}>
                <p style={{ color: "#e6edf3", fontSize: 16, fontWeight: 600 }}>Burn.st</p>
                <blockquote className="border-l-2 pl-3" style={{ borderColor: "#30363d", color: "#8b949e" }}>
                  Statut : expérimental, non audité, pas prêt pour un usage quotidien sensible.
                </blockquote>
                <p>
                  Navigateur construit sur le moteur <strong>Servo</strong>, avec une interface egui dessinée sur
                  mesure et une console web Next.js + React + Zustand.
                </p>
                <ul className="ml-5 list-disc space-y-1">
                  <li>9 crates Rust : core, shield, ext, vault, guard, net, ui, cli — 85 tests.</li>
                  <li>129 073 règles réseau, 28 167 filtres cosmétiques, 1 607 exceptions.</li>
                  <li>Coffre Argon2id + XChaCha20-Poly1305, enveloppe DPAPI Windows.</li>
                  <li>Convertisseur Chrome MV2/MV3 et Firefox WebExtension — pas un runtime.</li>
                </ul>
                <div className="flex flex-wrap gap-2 pt-2">
                  {["Rust", "Servo", "egui", "Next.js", "MPL-2.0"].map((b) => (
                    <span key={b} className="rounded-full border px-2.5 py-0.5 font-mono text-[10px]" style={{ borderColor: "#30363d", color: "#8b949e" }}>
                      {b}
                    </span>
                  ))}
                </div>
              </div>
            </div>
          </div>

          <aside className="w-full shrink-0 lg:w-[240px]">
            <div className="font-semibold text-[13px]">À propos</div>
            <p className="mt-2 text-[12px] leading-5" style={{ color: "#8b949e" }}>
              Navigator expérimental en Rust. Licence MPL-2.0.
            </p>
            <div className="mt-4 space-y-2 border-t pt-4 text-[12px]" style={{ borderColor: "#21262d", color: "#8b949e" }}>
              <div className="flex justify-between gap-2"><span>Crates</span><span style={{ color: "#e6edf3" }}>9</span></div>
              <div className="flex justify-between gap-2"><span>Tests Rust</span><span style={{ color: "#e6edf3" }}>85</span></div>
              <div className="flex justify-between gap-2"><span>Licence</span><span style={{ color: "#e6edf3" }}>MPL-2.0</span></div>
            </div>
            <button
              type="button"
              onClick={() => onOpen("https://servo.org/")}
              className="focus-ring mt-4 flex w-full items-center justify-between rounded-[6px] border px-3 py-2 text-[12px] transition-colors hover:bg-[#161b22]"
              style={{ borderColor: "#30363d" }}
            >
              Moteur Servo <ExternalLink size={12} />
            </button>
          </aside>
        </div>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* MDN                                                                 */
/* ------------------------------------------------------------------ */

function MdnPage({ onOpen }: PageProps) {
  const [copied, setCopied] = useState(false);
  const snippet = `<dialog open>\n  <p>Bonjour depuis Servo.</p>\n</dialog>`;
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#13161a", color: "#e2e8f0" }}>
      <header className="border-b px-5 py-3 sm:px-8" style={{ borderColor: "#262b33" }}>
        <div className="mx-auto flex max-w-[980px] items-center justify-between">
          <div className="flex items-center gap-2.5">
            <span className="rounded-[5px] px-1.5 py-0.5 font-mono text-[12px] font-semibold" style={{ background: "#1b1f24", border: "1px solid #313841" }}>
              MDN
            </span>
            <span className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#8a94a3" }}>
              Web Docs
            </span>
          </div>
          <span className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#8a94a3" }}>
            Français
          </span>
        </div>
      </header>
      <div className="mx-auto max-w-[820px] px-5 py-8 sm:px-8">
        <div className="font-mono text-[10.5px]" style={{ color: "#8a94a3" }}>
          Web › Guides › Documentation
        </div>
        <h1 className="mt-2 text-[30px] font-semibold tracking-[-0.02em]">MDN Web Docs</h1>
        <p className="mt-3 max-w-[620px] text-[14px] leading-7" style={{ color: "#aab4c2" }}>
          MDN documente les technologies du Web : HTML, CSS, JavaScript et les API des navigateurs. Les exemples
          ci-dessous sont statiques et servent d'aperçu de démonstration.
        </p>

        <div className="mt-6 grid gap-3 sm:grid-cols-3">
          {[
            { k: "HTML", d: "La structure et le sens du contenu web." },
            { k: "CSS", d: "Mise en page, couleurs, typographie et animations." },
            { k: "JavaScript", d: "Le langage de programmation du Web." },
          ].map((c) => (
            <div key={c.k} className="rounded-[8px] border p-4" style={{ borderColor: "#262b33", background: "#181c21" }}>
              <div className="font-mono text-[11px] font-medium" style={{ color: "#8db3ff" }}>{c.k}</div>
              <p className="mt-1.5 text-[12px] leading-5" style={{ color: "#9aa5b4" }}>{c.d}</p>
            </div>
          ))}
        </div>

        <div className="mt-7 overflow-hidden rounded-[8px] border" style={{ borderColor: "#262b33" }}>
          <div className="flex items-center justify-between border-b px-3.5 py-2" style={{ borderColor: "#262b33", background: "#181c21" }}>
            <span className="font-mono text-[10.5px]" style={{ color: "#8a94a3" }}>exemple.html</span>
            <button
              type="button"
              onClick={() => {
                navigator.clipboard?.writeText(snippet).then(
                  () => {
                    setCopied(true);
                    setTimeout(() => setCopied(false), 1600);
                  },
                  () => undefined,
                );
              }}
              className="focus-ring flex items-center gap-1.5 rounded-[5px] px-1.5 py-0.5 font-mono text-[10px] transition-colors hover:bg-[#222831]"
              style={{ color: "#aab4c2" }}
            >
              {copied ? <Check size={11} /> : <Copy size={11} />}
              {copied ? "Copié" : "Copier"}
            </button>
          </div>
          <pre className="overflow-x-auto p-4 font-mono text-[11.5px] leading-5" style={{ background: "#0f1215", color: "#cbd5e1" }}>
            <code>{snippet}</code>
          </pre>
        </div>

        <div className="mt-6">
          <button
            type="button"
            onClick={() => onOpen("https://servo.org/")}
            className="focus-ring inline-flex items-center gap-2 rounded-[6px] border px-3 py-1.5 text-[12px] font-medium transition-colors hover:bg-[#181c21]"
            style={{ borderColor: "#30363f" }}
          >
            Découvrir le moteur Servo <ArrowRight size={13} />
          </button>
        </div>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Rust                                                                */
/* ------------------------------------------------------------------ */

function RustPage({ onOpen }: PageProps) {
  const [copied, setCopied] = useState(false);
  const command = "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh";
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#f7f4ef", color: "#1c1a17" }}>
      <div className="mx-auto max-w-[1000px] px-5 py-6 sm:px-8">
        <header className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <span className="font-mono text-[16px] font-semibold tracking-[-0.02em]">rust</span>
            <span className="rounded-[4px] border px-1.5 py-0.5 font-mono text-[9px] uppercase tracking-[0.06em]" style={{ borderColor: "#d8d1c6", color: "#6e675d" }}>
              langage système
            </span>
          </div>
          <span className="font-mono text-[10px] uppercase tracking-[0.08em]" style={{ color: "#7a7267" }}>
            rust-lang.org
          </span>
        </header>

        <section className="pb-9 pt-12">
          <h1 className="max-w-[680px] text-[36px] font-semibold leading-[1.1] tracking-[-0.03em] sm:text-[46px]" style={{ color: "#b7410e" }}>
            Rapidité. Sûreté. Sans compromis.
          </h1>
          <p className="mt-4 max-w-[560px] text-[14.5px] leading-7" style={{ color: "#4e4942" }}>
            Rust est un langage système rapide et économe en mémoire, sûr en concurrence, avec un outillage de
            première classe. Il alimente le moteur Servo et toute la couche Burn.st.
          </p>
          <div className="mt-6 flex flex-wrap items-center gap-2 rounded-[8px] border px-3 py-2 font-mono text-[11.5px]" style={{ borderColor: "#ded8ce", background: "#fffdfa" }}>
            <span className="select-all break-all">$ {command}</span>
            <button
              type="button"
              onClick={() => {
                navigator.clipboard?.writeText(command).then(
                  () => {
                    setCopied(true);
                    setTimeout(() => setCopied(false), 1600);
                  },
                  () => undefined,
                );
              }}
              className="focus-ring ml-auto flex shrink-0 items-center gap-1 rounded-[5px] border px-2 py-1 text-[10.5px] transition-colors hover:bg-[#f1ece4]"
              style={{ borderColor: "#d8d1c6" }}
            >
              {copied ? <Check size={11} /> : <Copy size={11} />}
              {copied ? "Copié" : "Copier"}
            </button>
          </div>
        </section>

        <section className="grid gap-3 sm:grid-cols-3">
          {[
            { t: "Performance", d: "Aucun ramasse-miettes, abstractions à coût nul, contrôle fin de la mémoire." },
            { t: "Fiabilité", d: "Le vérificateur d'emprunts élimine les courses de données et les fuites d'usage." },
            { t: "Productivité", d: "Cargo, rustfmt, clippy et une documentation riche pour livrer vite." },
          ].map((c) => (
            <div key={c.t} className="rounded-[8px] border p-4" style={{ borderColor: "#ded8ce", background: "#fffdfa" }}>
              <div className="text-[13.5px] font-semibold">{c.t}</div>
              <p className="mt-1.5 text-[12px] leading-5" style={{ color: "#5c554d" }}>{c.d}</p>
            </div>
          ))}
        </section>

        <div className="mt-8 flex flex-wrap gap-2">
          <button
            type="button"
            onClick={() => onOpen("https://servo.org/")}
            className="focus-ring inline-flex items-center gap-2 rounded-[6px] px-3.5 py-2 text-[12px] font-semibold transition-opacity hover:opacity-90"
            style={{ background: "#b7410e", color: "#fff8f2" }}
          >
            Voir Servo, écrit en Rust <ArrowRight size={13} />
          </button>
        </div>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Hacker News                                                         */
/* ------------------------------------------------------------------ */

function HackerNewsPage({ onOpen }: PageProps) {
  const stories = [
    { t: "Servo — un moteur web en Rust", u: "https://servo.org/", pts: 412, c: 128 },
    { t: "Burn.st : interface graphite & braise pour Servoshell", u: "https://github.com/l1m00ns/burn.st", pts: 287, c: 64 },
    { t: "Le livre Servo est en ligne", u: "https://book.servo.org/", pts: 203, c: 41 },
    { t: "Rust 2026 : bilan et feuille de route", u: "https://www.rust-lang.org/fr/", pts: 188, c: 96 },
    { t: "MDN Web Docs — les bases du Web", u: "https://developer.mozilla.org/fr/", pts: 154, c: 22 },
    { t: "Navigateur web — Wikipédia", u: "https://fr.wikipedia.org/wiki/Navigateur_web", pts: 97, c: 35 },
    { t: "Example Domain : la page la plus utile d'Internet", u: "https://example.org/", pts: 61, c: 18 },
  ];
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#f6f6ef", color: "#1c1c1c" }}>
      <div style={{ background: "#ff6600" }}>
        <div className="mx-auto flex max-w-[960px] items-center gap-2.5 px-4 py-1.5 text-[13px] font-semibold">
          <span className="flex h-5 w-5 items-center justify-center border-2 border-white text-[11px] leading-none text-white">Y</span>
          <span>Hacker News</span>
          <span className="ml-3 hidden gap-3 text-[11px] font-normal sm:flex">
            <span>new</span><span>past</span><span>comments</span><span>ask</span><span>show</span>
          </span>
          <span className="ml-auto text-[11px] font-normal">démo statique</span>
        </div>
      </div>
      <div className="mx-auto max-w-[960px] px-4 py-4">
        <ol className="space-y-0">
          {stories.map((s, i) => (
            <li key={s.u} className="flex gap-2.5 py-1.5 text-[13px] leading-4">
              <span className="w-5 shrink-0 text-right font-mono text-[11px]" style={{ color: "#828282" }}>{i + 1}.</span>
              <div className="min-w-0">
                <button
                  type="button"
                  onClick={() => onOpen(s.u)}
                  className="focus-ring rounded-[3px] text-left hover:underline"
                  style={{ color: "#000" }}
                >
                  {s.t}
                </button>
                <span className="ml-1.5 font-mono text-[10px]" style={{ color: "#828282" }}>
                  ({s.u.replace(/^https?:\/\//, "").split("/")[0]})
                </span>
                <div className="mt-0.5 font-mono text-[10px]" style={{ color: "#828282" }}>
                  {s.pts} points · par hn_demo · {s.c} commentaires
                </div>
              </div>
            </li>
          ))}
        </ol>
        <p className="mt-4 border-t pt-3 text-[11px]" style={{ borderColor: "#e2e2d5", color: "#7a7a6d" }}>
          Page de démonstration — les titres et scores sont fictifs.
        </p>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Wikipédia                                                           */
/* ------------------------------------------------------------------ */

function WikipediaPage({ onOpen }: PageProps) {
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#ffffff", color: "#202122" }}>
      <div className="mx-auto max-w-[1000px] px-5 py-5 sm:px-8">
        <header className="flex items-center justify-between border-b pb-3" style={{ borderColor: "#a2a9b1" }}>
          <button type="button" onClick={() => onOpen("https://fr.wikipedia.org/")} className="focus-ring flex items-center gap-2 rounded-[4px]">
            <span className="flex h-8 w-8 items-center justify-center rounded-full border font-serif text-[16px]" style={{ borderColor: "#a2a9b1" }}>W</span>
            <span className="font-serif text-[17px]">Wikipédia</span>
          </button>
          <span className="font-mono text-[10px]" style={{ color: "#54595d" }}>fr.wikipedia.org · aperçu</span>
        </header>

        <div className="mt-4 flex flex-col gap-6 md:flex-row">
          <main className="min-w-0 flex-1">
            <h1 className="border-b pb-1.5 font-serif text-[28px] leading-tight" style={{ borderColor: "#a2a9b1" }}>
              Navigateur web
            </h1>
            <p className="mt-1 text-[12px]" style={{ color: "#54595d" }}>Un article de Wikipédia, l'encyclopédie libre.</p>
            <p className="mt-4 text-[13.5px] leading-6">
              Un <strong>navigateur web</strong> est un logiciel conçu pour consulter et afficher les pagesweb. Il
              interprète le <button type="button" onClick={() => onOpen("https://developer.mozilla.org/fr/")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>HTML</button>, le{" "}
              <button type="button" onClick={() => onOpen("https://developer.mozilla.org/fr/")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>CSS</button> et le{" "}
              <button type="button" onClick={() => onOpen("https://developer.mozilla.org/fr/")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>JavaScript</button>{" "}
              au moyen d'un moteur de rendu.
            </p>
            <p className="mt-3 text-[13.5px] leading-6">
              Des moteurs écrits en <button type="button" onClick={() => onOpen("https://www.rust-lang.org/fr/")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>Rust</button> comme{" "}
              <button type="button" onClick={() => onOpen("https://servo.org/")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>Servo</button> explorent le
              rendu parallèle et la sûreté mémoire. <strong>Burn.st</strong> est un projet expérimental construit
              autour de ce moteur.
            </p>

            <h2 className="mt-7 border-b pb-1 font-serif text-[20px]" style={{ borderColor: "#a2a9b1" }}>Architecture</h2>
            <p className="mt-2 text-[13.5px] leading-6">
              Un navigateur combine généralement une interface, un moteur de rendu, un moteur JavaScript, un
              gestionnaire réseau et un bac à sable. La séparation entre ces composants conditionne la sécurité et
              la stabilité de l'ensemble.
            </p>

            <h2 className="mt-6 border-b pb-1 font-serif text-[20px]" style={{ borderColor: "#a2a9b1" }}>Sécurité</h2>
            <p className="mt-2 text-[13.5px] leading-6">
              Les menaces courantes incluent l'hameçonnage, les traceurs publicitaires et les téléchargements
              malveillants. Burn.st documente ses limites honnêtes dans son dépôt{" "}
              <button type="button" onClick={() => onOpen("https://github.com/l1m00ns/burn.st")} className="focus-ring rounded-[2px] hover:underline" style={{ color: "#3366cc" }}>GitHub</button>.
            </p>
          </main>

          <aside className="w-full shrink-0 rounded-[2px] border p-3 text-[11.5px] md:w-[240px]" style={{ borderColor: "#a2a9b1", background: "#f8f9fa" }}>
            <div className="mb-2 text-center font-semibold">Navigateur web</div>
            <div className="flex justify-center py-3">
              <BrandTile size={56} className="rounded-[14px]" />
            </div>
            <dl className="space-y-2">
              <div><dt className="font-semibold">Projet expérimental</dt><dd style={{ color: "#54595d" }}>Burn.st</dd></div>
              <div><dt className="font-semibold">Moteur</dt><dd style={{ color: "#54595d" }}>Servo (Rust)</dd></div>
              <div><dt className="font-semibold">Interface</dt><dd style={{ color: "#54595d" }}>egui · Next.js</dd></div>
              <div><dt className="font-semibold">Licence</dt><dd style={{ color: "#54595d" }}>MPL-2.0</dd></div>
            </dl>
          </aside>
        </div>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Example Domain                                                      */
/* ------------------------------------------------------------------ */

function ExamplePage({ onOpen }: PageProps) {
  return (
    <div className="page-scroll scroll-thin h-full" style={{ background: "#ffffff", color: "#111111" }}>
      <div className="mx-auto max-w-[600px] px-6 py-24 sm:px-8">
        <h1 className="text-[32px] font-semibold tracking-[-0.02em]">Example Domain</h1>
        <p className="mt-4 text-[15px] leading-7">
          This domain is for use in illustrative examples in documents. You may use this domain in literature
          without prior permission or charge.
        </p>
        <p className="mt-5 text-[13px]">
          <button
            type="button"
            onClick={() => onOpen("https://www.iana.org/domains/example")}
            className="focus-ring rounded-[2px] hover:underline"
            style={{ color: "#3366cc" }}
          >
            More information...
          </button>
        </p>
        <p className="mt-10 border-t pt-4 text-[11px]" style={{ borderColor: "#e5e5e5", color: "#777777" }}>
          Page de démonstration locale reproduisant example.org — le texte réel est chargé par Servo dans l'application de bureau.
        </p>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Generic page                                                        */
/* ------------------------------------------------------------------ */

function GenericPage({ url, onOpen, onHome, onNewTab }: PageProps) {
  const u = siteUrl(url);
  const isHttp = u?.protocol === "http:";
  const host = u?.hostname ?? url;
  return (
    <div className="page-scroll scroll-thin flex h-full items-center justify-center bg-bg p-5">
      <div className="w-full max-w-[560px]">
        <div className="overflow-hidden rounded-ui border border-line bg-surface">
          <div className={isHttp ? "h-[3px] bg-warning" : "h-[3px] bg-accent"} aria-hidden="true" />
          <div className="p-6">
            <div className="flex items-center gap-2.5">
              <span className="flex h-8 w-8 items-center justify-center rounded-[7px] border border-line bg-bg text-muted">
                <Globe size={15} strokeWidth={1.9} />
              </span>
              <span className="mono-label">Aperçu de démonstration</span>
            </div>
            <h1 className="mt-4 break-all text-[21px] font-semibold leading-7 tracking-[-0.01em] text-ink">
              {host}
            </h1>
            <div className="mt-2 flex items-start gap-2 rounded-ui border border-line bg-bg px-2.5 py-2">
              {isHttp ? (
                <AlertTriangle size={13} className="mt-0.5 shrink-0 text-warning" strokeWidth={2} />
              ) : (
                <Lock size={13} className="mt-0.5 shrink-0 text-success" strokeWidth={2} />
              )}
              <code className="min-w-0 break-all font-mono text-[11px] leading-4 text-muted">{url}</code>
            </div>

            {isHttp ? (
              <div className="mt-4 rounded-ui border border-warning/35 bg-warning-soft px-3 py-2.5 text-[12px] leading-5 text-warning">
                Connexion non chiffrée (HTTP). Ne transmettez ni mot de passe ni donnée sensible sur cette page.
              </div>
            ) : null}

            <p className="mt-4 text-[13px] leading-6 text-muted">
              Cette console web ne charge pas de vrai moteur de rendu : elle simule la navigation pour présenter
              l'interface Burn.st. Dans l'application de bureau, <span className="text-ink">Servoshell</span>{" "}
              charge cette adresse avec le moteur Servo.
            </p>

            <div className="mt-5 flex flex-wrap gap-2">
              <Button variant="primary" size="sm" onClick={onHome}>
                <ArrowLeft size={13} strokeWidth={2.2} />
                Retour à l'accueil
              </Button>
              <Button variant="secondary" size="sm" onClick={onNewTab}>
                <Plus size={13} strokeWidth={2.2} />
                Nouvel onglet
              </Button>
              <Button
                variant="ghost"
                size="sm"
                onClick={() => onOpen("https://github.com/l1m00ns/burn.st")}
              >
                Code source <ExternalLink size={12} strokeWidth={2} />
              </Button>
            </div>
          </div>
        </div>
        <p className="mt-3 text-center font-mono text-[10px] text-muted/80">
          Servo · Servoshell · Burn.st 0.1.0 — expérimental
        </p>
      </div>
    </div>
  );
}

/* ------------------------------------------------------------------ */
/* Dispatcher                                                          */
/* ------------------------------------------------------------------ */

export function SimulatedPage({ url, onOpen, onHome, onNewTab }: PageProps) {
  if (searchQueryOf(url)) {
    return <SearchResultsPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  }
  const u = siteUrl(url);
  const host = (u?.hostname ?? "").replace(/^www\./, "");

  if (host === "servo.org") return <ServoPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  if (host === "book.servo.org") return <BookServoPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  if (host === "github.com") return <GithubPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  if (host === "developer.mozilla.org" || host === "mdn.io") {
    return <MdnPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  }
  if (host === "rust-lang.org") return <RustPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  if (host === "news.ycombinator.com") {
    return <HackerNewsPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  }
  if (host === "wikipedia.org" || host.endsWith(".wikipedia.org")) {
    return <WikipediaPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  }
  if (host === "example.org" || host === "example.com") {
    return <ExamplePage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
  }
  return <GenericPage url={url} onOpen={onOpen} onHome={onHome} onNewTab={onNewTab} />;
}

export function RiskBanner({ onBack }: { onBack: () => void }) {
  return (
    <div className="flex shrink-0 flex-wrap items-center gap-x-3 gap-y-1.5 border-b border-danger/30 bg-danger-soft px-4 py-2 text-[12px] text-danger">
      <ShieldAlert size={14} strokeWidth={2.1} />
      <span className="min-w-0 flex-1 leading-4">
        Avertissement ignoré : ce site a été signalé par l'analyse locale. N'y saisissez aucun identifiant.
      </span>
      <button
        type="button"
        onClick={onBack}
        className="focus-ring inline-flex items-center gap-1.5 rounded-[5px] border border-danger/40 px-2 py-1 text-[11.5px] font-medium transition-colors hover:bg-danger/10"
      >
        <ShieldCheck size={12} strokeWidth={2} />
        Revenir en sécurité
      </button>
    </div>
  );
}

export { ShieldCheck };
