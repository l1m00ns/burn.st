"use client";

import type { ReactNode } from "react";
import { useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowRight,
  ArrowUpRight,
  Download,
  EyeOff,
  Globe,
  Pin,
  Search,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
} from "lucide-react";
import { useShallow } from "zustand/react/shallow";

import { FILTER_STATS, QUICK_TILES, SEARCH_ENGINES } from "@/lib/data";
import { cn, formatNumber, hostOf } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { BrandTile } from "./Brand";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";
import { Toggle } from "../ui/Toggle";

function useClock(): Date {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 1000);
    return () => window.clearInterval(id);
  }, []);
  return now;
}

function formatClock(now: Date): string {
  return now.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });
}

function formatDate(now: Date): string {
  const label = now.toLocaleDateString("fr-FR", { weekday: "long", day: "numeric", month: "long" });
  return label.charAt(0).toUpperCase() + label.slice(1);
}

function SectionLabel({ children, right }: { children: ReactNode; right?: ReactNode }) {
  return (
    <div className="mb-2.5 flex items-center justify-between gap-3">
      <span className="mono-label">{children}</span>
      {right ? <div className="flex items-center gap-2">{right}</div> : null}
    </div>
  );
}

export function HomePage() {
  const now = useClock();
  const {
    searchEngine,
    shield,
    security,
    bookmarks,
    note,
    setNote,
    setActivePanel,
    updateShield,
    navigate,
    torStatus,
    torCircuit,
    connectTor,
    disconnectTor,
    openPanel,
  } = useBurnst(
    useShallow((s) => ({
      searchEngine: s.settings.searchEngine,
      shield: s.settings.shield,
      security: s.settings.security,
      bookmarks: s.bookmarks,
      note: s.note,
      setNote: s.setNote,
      setActivePanel: s.setActivePanel,
      updateShield: s.updateShield,
      navigate: s.navigate,
      torStatus: s.torStatus,
      torCircuit: s.torCircuit,
      connectTor: s.connectTor,
      disconnectTor: s.disconnectTor,
      openPanel: s.setActivePanel,
    })),
  );

  const [query, setQuery] = useState("");
  const searchRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      const typing =
        target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable);
      if (e.key === "/" && !typing) {
        e.preventDefault();
        searchRef.current?.focus();
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, []);

  const engine = SEARCH_ENGINES.find((e) => e.id === searchEngine) ?? SEARCH_ENGINES[0];
  const pinned = useMemo(
    () => [...bookmarks].filter((b) => b.pinned).sort((a, b) => b.addedAt - a.addedAt).slice(0, 4),
    [bookmarks],
  );

  const onSearch = (e: React.FormEvent) => {
    e.preventDefault();
    const value = query.trim();
    if (!value) return;
    const result = navigate(value);
    if (result === "navigated") setQuery("");
  };

  const shieldActive = shield.enabled;
  const listsEnabled = Object.values(shield.lists).filter(Boolean).length;

  return (
    <div className="page-scroll scroll-thin h-full w-full bg-bg">
      <div className="mx-auto flex min-h-full w-full max-w-[1020px] flex-col px-4 pb-8 pt-8 sm:px-8 sm:pt-11">
        {/* Hero */}
        <div className="flex items-start justify-between gap-4">
          <div className="flex items-center gap-3.5">
            <BrandTile size={46} className="rounded-[11px]" />
            <div>
              <div className="flex items-center gap-2.5">
                <h1 className="text-[27px] font-semibold leading-8 tracking-[-0.025em] text-ink">Burn.st</h1>
                <Badge tone="neutral" className="hidden sm:inline-flex">
                  sur Servo
                </Badge>
              </div>
              <p className="mt-0.5 text-[12.5px] text-muted">
                Navigateur expérimental en Rust — console web de démonstration.
              </p>
            </div>
          </div>

          <div className="shrink-0 text-right">
            <div className="font-mono text-[22px] font-medium leading-7 tabular-nums tracking-[-0.02em] text-ink sm:text-[24px]">
              {formatClock(now)}
            </div>
            <div className="mt-0.5 text-[11.5px] text-muted">{formatDate(now)}</div>
          </div>
        </div>

        {/* Search */}
        <form onSubmit={onSearch} className="mt-8" role="search">
          <SectionLabel
            right={
              <span className="hidden font-mono text-[10px] text-muted sm:inline">
                Recherche : <span className="text-ink/80">{engine.label}</span>
              </span>
            }
          >
            Rechercher ou saisir une adresse
          </SectionLabel>
          <div className="flex h-[52px] items-center gap-3 rounded-ui border border-line bg-surface px-4 transition-colors focus-within:border-accent">
            <Search size={17} className="shrink-0 text-muted" strokeWidth={1.9} />
            <input
              ref={searchRef}
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={`Rechercher avec ${engine.label} ou ouvrir une adresse…`}
              aria-label="Recherche ou adresse"
              spellCheck={false}
              autoComplete="off"
              className="min-w-0 flex-1 bg-transparent text-[15px] text-ink outline-none placeholder:text-muted/80"
            />
            <kbd className="hidden rounded-[5px] border border-line bg-bg px-1.5 py-1 font-mono text-[10px] leading-none text-muted sm:inline">
              /
            </kbd>
            <button
              type="submit"
              aria-label="Rechercher"
              className="focus-ring flex h-8 w-8 shrink-0 items-center justify-center rounded-[7px] bg-accent text-accent-ink transition-opacity hover:opacity-90"
            >
              <ArrowRight size={15} strokeWidth={2.2} />
            </button>
          </div>
          <p className="mt-2 text-[11px] text-muted">
            Aucune requête n'est envoyée par Burn.st : la recherche part directement vers {engine.label}.
          </p>
        </form>

        {/* Quick tiles */}
        <section className="mt-7">
          <SectionLabel
            right={
              <button
                type="button"
                onClick={() => setActivePanel("bookmarks")}
                className="focus-ring rounded-[4px] font-mono text-[10px] text-muted transition-colors hover:text-accent"
              >
                Gérer les favoris →
              </button>
            }
          >
            Raccourcis
          </SectionLabel>
          <div className="grid grid-cols-2 gap-2 sm:grid-cols-3">
            {QUICK_TILES.map((tile) => (
              <button
                key={tile.url}
                type="button"
                onClick={() => navigate(tile.url)}
                className="group flex items-center gap-3 rounded-ui border border-line bg-surface p-3 text-left transition-colors duration-100 hover:border-accent/45 hover:bg-raised"
              >
                <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-[7px] border border-line bg-bg font-mono text-[10px] font-medium tracking-[0.04em] text-muted transition-colors group-hover:border-accent/40 group-hover:text-accent">
                  {tile.glyph}
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-[13px] font-medium leading-4 text-ink">{tile.label}</span>
                  <span className="mt-0.5 block truncate font-mono text-[10px] leading-3.5 text-muted">
                    {tile.hint}
                  </span>
                </span>
                <ArrowUpRight
                  size={13}
                  className="shrink-0 text-muted/50 transition-colors group-hover:text-accent"
                  strokeWidth={1.9}
                />
              </button>
            ))}
          </div>
        </section>

        {/* Widgets */}
        <section className="mt-7">
          <SectionLabel>Widgets</SectionLabel>
          <div className="grid gap-3 md:grid-cols-2 xl:grid-cols-3">
            {/* Shield widget */}
            <div className="ember-rule relative overflow-hidden rounded-ui border border-line bg-surface p-4">
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2">
                  {shieldActive ? (
                    <ShieldCheck size={15} className="text-accent" strokeWidth={2.1} />
                  ) : (
                    <ShieldOff size={15} className="text-muted" strokeWidth={2.1} />
                  )}
                  <h3 className="text-[13px] font-semibold leading-5 text-ink">Bouclier</h3>
                </div>
                <Toggle
                  checked={shieldActive}
                  onChange={(v) => updateShield({ enabled: v })}
                  label="Activer le bouclier"
                  hideLabel
                />
              </div>
              <div className="mt-3.5 flex items-baseline gap-2">
                <span
                  className={cn(
                    "font-mono text-[26px] font-medium leading-8 tabular-nums tracking-[-0.02em]",
                    shieldActive ? "text-ink" : "text-muted",
                  )}
                >
                  {formatNumber(FILTER_STATS.network)}
                </span>
                <span className="text-[11.5px] text-muted">règles réseau</span>
              </div>
              <div className="mt-1 flex items-center gap-2">
                <Badge tone={shieldActive ? "success" : "neutral"}>
                  {shieldActive ? "Actif" : "En pause"}
                </Badge>
                <span className="text-[11px] text-muted">
                  {listsEnabled}/4 listes chargées
                </span>
              </div>
              <dl className="mt-3.5 grid grid-cols-2 gap-x-4 gap-y-2 border-t border-line pt-3">
                <div className="flex items-baseline justify-between gap-2">
                  <dt className="text-[11px] text-muted">Cosmétiques</dt>
                  <dd className="font-mono text-[11px] tabular-nums text-ink/90">{formatNumber(FILTER_STATS.cosmetic)}</dd>
                </div>
                <div className="flex items-baseline justify-between gap-2">
                  <dt className="text-[11px] text-muted">Exceptions</dt>
                  <dd className="font-mono text-[11px] tabular-nums text-ink/90">{formatNumber(FILTER_STATS.exceptions)}</dd>
                </div>
                <div className="flex items-baseline justify-between gap-2">
                  <dt className="text-[11px] text-muted">Hosts</dt>
                  <dd className="font-mono text-[11px] tabular-nums text-ink/90">{formatNumber(FILTER_STATS.hosts)}</dd>
                </div>
                <div className="flex items-baseline justify-between gap-2">
                  <dt className="text-[11px] text-muted">Non supportées</dt>
                  <dd className="font-mono text-[11px] tabular-nums text-muted">{formatNumber(FILTER_STATS.unsupported)}</dd>
                </div>
              </dl>
              <button
                type="button"
                onClick={() => setActivePanel("shield")}
                className="focus-ring mt-3.5 inline-flex items-center gap-1.5 rounded-[4px] text-[11.5px] font-medium text-accent transition-opacity hover:opacity-80"
              >
                Régler le bouclier <ArrowRight size={12} strokeWidth={2.1} />
              </button>
            </div>

            {/* Pinned bookmarks widget */}
            <div className="flex flex-col rounded-ui border border-line bg-surface p-4">
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <Pin size={14} className="text-accent" strokeWidth={2.1} />
                  <h3 className="text-[13px] font-semibold leading-5 text-ink">Favoris épinglés</h3>
                </div>
                <span className="font-mono text-[10px] text-muted">{pinned.length}/4</span>
              </div>
              <div className="-mx-1.5 mt-2.5 flex-1">
                {pinned.length === 0 ? (
                  <p className="px-1.5 py-2 text-[12px] leading-5 text-muted">
                    Aucun favori épinglé. Ouvrez le panneau Favoris pour en ajouter ou épingler une page.
                  </p>
                ) : (
                  <ul className="space-y-0.5">
                    {pinned.map((b) => (
                      <li key={b.id}>
                        <button
                          type="button"
                          onClick={() => navigate(b.url)}
                          className="group flex w-full items-center gap-2.5 rounded-[6px] px-1.5 py-1.5 text-left transition-colors hover:bg-raised"
                        >
                          <Globe size={13} className="shrink-0 text-muted" strokeWidth={1.9} />
                          <span className="min-w-0 flex-1 truncate text-[12.5px] text-ink group-hover:text-accent">
                            {b.title}
                          </span>
                          <span className="hidden max-w-[38%] shrink-0 truncate font-mono text-[10px] text-muted min-[420px]:inline">
                            {hostOf(b.url)}
                          </span>
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </div>
              <button
                type="button"
                onClick={() => openPanel("bookmarks")}
                className="focus-ring mt-3 inline-flex items-center gap-1.5 self-start rounded-[4px] text-[11.5px] font-medium text-accent transition-opacity hover:opacity-80"
              >
                Tous les favoris <ArrowRight size={12} strokeWidth={2.1} />
              </button>
            </div>

            {/* Note widget */}
            <div className="flex flex-col rounded-ui border border-line bg-surface p-4 md:col-span-2 xl:col-span-1">
              <div className="flex items-center justify-between gap-2">
                <h3 className="text-[13px] font-semibold leading-5 text-ink">Note rapide</h3>
                <span className="font-mono text-[10px] text-muted">{note.length} car.</span>
              </div>
              <textarea
                value={note}
                onChange={(e) => setNote(e.target.value)}
                placeholder="Une idée, une commande, un lien à retenir…"
                aria-label="Note rapide"
                className="scroll-thin mt-2.5 min-h-[104px] flex-1 resize-none rounded-ui border border-line bg-bg p-2.5 text-[12.5px] leading-5 text-ink outline-none transition-colors placeholder:text-muted/75 focus:border-accent"
              />
              <p className="mt-2 text-[10.5px] text-muted">
                Enregistrée dans le stockage local de ce navigateur. Jamais envoyée ailleurs.
              </p>
            </div>

            {/* Tor widget */}
            <div className="flex flex-col rounded-ui border border-line bg-surface p-4">
              <div className="flex items-start justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span
                    className={cn(
                      "h-2 w-2 rounded-full",
                      torStatus === "connected"
                        ? "bg-success"
                        : torStatus === "connecting"
                          ? "bg-warning anim-blink"
                          : "bg-muted/60",
                    )}
                    aria-hidden="true"
                  />
                  <h3 className="text-[13px] font-semibold leading-5 text-ink">Tor</h3>
                </div>
                <Badge
                  tone={
                    torStatus === "connected" ? "success" : torStatus === "connecting" ? "warning" : "neutral"
                  }
                >
                  {torStatus === "connected" ? "Connecté" : torStatus === "connecting" ? "Connexion" : "Arrêté"}
                </Badge>
              </div>
              {torStatus === "connected" ? (
                <p className="mt-3 font-mono text-[11px] leading-5 text-muted">
                  Circuit de démonstration
                  <span className="ml-2 text-ink">{torCircuit}</span>
                </p>
              ) : (
                <p className="mt-2.5 text-[12px] leading-5 text-muted">
                  Connexion en un clic vers un démon Tor local. Le routage réel du moteur Servo reste à câbler.
                </p>
              )}
              <div className="mt-auto flex items-center gap-2 pt-4">
                {torStatus === "connected" ? (
                  <Button size="sm" variant="secondary" onClick={disconnectTor}>
                    Déconnecter
                  </Button>
                ) : (
                  <Button
                    size="sm"
                    variant="primary"
                    onClick={connectTor}
                    disabled={torStatus === "connecting"}
                  >
                    {torStatus === "connecting" ? "Établissement…" : "Connexion rapide"}
                  </Button>
                )}
                <button
                  type="button"
                  onClick={() => openPanel("tor")}
                  className="focus-ring rounded-[4px] px-1.5 py-1 text-[11.5px] font-medium text-muted transition-colors hover:text-accent"
                >
                  Panneau Tor →
                </button>
              </div>
            </div>

            {/* Protection summary widget */}
            <div className="flex flex-col rounded-ui border border-line bg-surface p-4">
              <div className="flex items-center gap-2">
                <ShieldAlert size={14} className="text-accent" strokeWidth={2.1} />
                <h3 className="text-[13px] font-semibold leading-5 text-ink">Protections</h3>
              </div>
              <ul className="mt-3 space-y-2.5">
                <li className="flex items-center justify-between gap-3">
                  <span className="text-[12px] text-muted">Anti-hameçonnage local</span>
                  <Badge tone={security.phishing ? "success" : "neutral"}>
                    {security.phishing ? "Actif" : "Inactif"}
                  </Badge>
                </li>
                <li className="flex items-center justify-between gap-3">
                  <span className="text-[12px] text-muted">Analyse des téléchargements</span>
                  <Badge tone={security.downloads ? "success" : "neutral"}>
                    {security.downloads ? "Active" : "Inactive"}
                  </Badge>
                </li>
                <li className="flex items-center justify-between gap-3">
                  <span className="text-[12px] text-muted">Télémétrie Burn.st</span>
                  <Badge tone="success">Aucune</Badge>
                </li>
              </ul>
              <div className="mt-3 flex items-center gap-2 text-[11px] text-muted">
                <EyeOff size={12} strokeWidth={1.9} />
                Aucun compte, aucun serveur Burn.st.
              </div>
              <button
                type="button"
                onClick={() => openPanel("security")}
                className="focus-ring mt-auto inline-flex items-center gap-1.5 self-start rounded-[4px] pt-3.5 text-[11.5px] font-medium text-accent transition-opacity hover:opacity-80"
              >
                Ouvrir la sécurité <ArrowRight size={12} strokeWidth={2.1} />
              </button>
            </div>
          </div>
        </section>

        {/* Footer */}
        <footer className="mt-8 flex flex-col gap-2 border-t border-line pt-4 text-[11px] text-muted sm:flex-row sm:items-center sm:justify-between">
          <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span>Burn.st 0.1.0 — expérimental</span>
            <span className="hidden text-muted/50 sm:inline">·</span>
            <span className="inline-flex items-center gap-1">
              <Download size={11} strokeWidth={2} /> Rendu des pages par Servo (application de bureau)
            </span>
          </div>
          <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
            <span className="hidden sm:inline">
              <kbd className="rounded-[4px] border border-line bg-surface px-1 py-0.5 font-mono text-[9.5px]">Ctrl L</kbd>{" "}
              adresse
            </span>
            <span className="hidden sm:inline">
              <kbd className="rounded-[4px] border border-line bg-surface px-1 py-0.5 font-mono text-[9.5px]">Ctrl T</kbd>{" "}
              onglet
            </span>
            <span>
              <kbd className="rounded-[4px] border border-line bg-surface px-1 py-0.5 font-mono text-[9.5px]">Ctrl D</kbd>{" "}
              favori
            </span>
          </div>
        </footer>
      </div>
    </div>
  );
}
