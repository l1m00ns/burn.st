"use client";

import type { RefObject } from "react";
import { useEffect, useMemo, useRef, useState } from "react";
import {
  ArrowUpRight,
  ChevronLeft,
  ChevronRight,
  Home,
  LayoutGrid,
  RotateCw,
  Search,
  ShieldAlert,
  ShieldCheck,
  ShieldOff,
  Star,
} from "lucide-react";
import { useShallow } from "zustand/react/shallow";

import { FILTER_STATS, NEWTAB_URL, SEARCH_ENGINES } from "@/lib/data";
import { cn, compactNumber, hostOf } from "@/lib/cn";
import { resolveInput, tabTitleFor } from "@/lib/resolve";
import { useBurnst } from "@/store/useBurnst";

import { IconButton } from "../ui/Button";

interface AddressBarProps {
  inputRef: RefObject<HTMLInputElement | null>;
}

export function AddressBar({ inputRef }: AddressBarProps) {
  const tabs = useBurnst((s) => s.tabs);
  const activeTabId = useBurnst((s) => s.activeTabId);
  const pending = useBurnst((s) => s.pending);
  const searchEngine = useBurnst((s) => s.settings.searchEngine);
  const shieldEnabled = useBurnst((s) => s.settings.shield.enabled);
  const bookmarks = useBurnst((s) => s.bookmarks);
  const activePanel = useBurnst((s) => s.activePanel);
  const {
    navigate,
    back,
    forward,
    reload,
    goHome,
    togglePanel,
    addBookmark,
    removeBookmark,
    pushToast,
  } = useBurnst(
    useShallow((s) => ({
      navigate: s.navigate,
      back: s.back,
      forward: s.forward,
      reload: s.reload,
      goHome: s.goHome,
      togglePanel: s.togglePanel,
      addBookmark: s.addBookmark,
      removeBookmark: s.removeBookmark,
      pushToast: s.pushToast,
    })),
  );

  const tab = tabs.find((t) => t.id === activeTabId) ?? tabs[0];
  const currentUrl = tab.url;
  const displayUrl = currentUrl === NEWTAB_URL ? "" : currentUrl;

  const [text, setText] = useState(pending ? pending.url : displayUrl);
  const [focused, setFocused] = useState(false);
  const [suggestOpen, setSuggestOpen] = useState(false);
  const wrapRef = useRef<HTMLDivElement>(null);

  // Sync the field whenever the active tab, its URL, or the pending navigation changes.
  // This is a controlled mirror of external store state, not derived render state.
  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setText(pending ? pending.url : displayUrl);
  }, [pending, displayUrl, activeTabId, tab.id]);

  const engine = SEARCH_ENGINES.find((e) => e.id === searchEngine) ?? SEARCH_ENGINES[0];
  const isNewtab = currentUrl === NEWTAB_URL;
  const saved = !isNewtab && bookmarks.some((b) => b.url === currentUrl);
  const isHttps = currentUrl.startsWith("https://");
  const isHttp = currentUrl.startsWith("http://");
  const riskAccepted = Boolean(tab?.riskAccepted);

  const inputUrl = resolveInput(text, searchEngine);
  const suggestions = useMemo(() => {
    if (!suggestOpen) return [];
    const q = text.trim().toLowerCase();
    if (!q) {
      return bookmarks
        .filter((b) => b.pinned)
        .slice(0, 5)
        .map((b) => ({ kind: "bookmark" as const, title: b.title, url: b.url, hint: hostOf(b.url) }));
    }
    const matches = bookmarks
      .filter((b) => b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q))
      .slice(0, 4)
      .map((b) => ({ kind: "bookmark" as const, title: b.title, url: b.url, hint: hostOf(b.url) }));
    return matches;
  }, [bookmarks, suggestOpen, text]);

  useEffect(() => {
    if (!suggestOpen) return;
    const onDown = (e: MouseEvent) => {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) setSuggestOpen(false);
    };
    window.addEventListener("mousedown", onDown);
    return () => window.removeEventListener("mousedown", onDown);
  }, [suggestOpen]);

  const submit = (value?: string) => {
    const target = (value ?? text).trim();
    if (!target) return;
    setSuggestOpen(false);
    inputRef.current?.blur();
    navigate(target);
  };

  const toggleBookmark = () => {
    if (isNewtab) return;
    if (saved) {
      const existing = bookmarks.find((b) => b.url === currentUrl);
      if (existing) {
        removeBookmark(existing.id);
        pushToast("Favori retiré");
      }
      return;
    }
    const ok = addBookmark({ title: tabTitleFor(currentUrl), url: currentUrl, folder: "Favoris" });
    if (ok) pushToast("Ajouté aux favoris", "success");
  };

  return (
    <div className="relative z-30 flex shrink-0 items-center gap-1 border-b border-line bg-bg px-2 py-2 sm:gap-1.5 sm:px-3">
      <div className="flex shrink-0 items-center gap-0.5">
        <IconButton
          label="Précédent"
          onClick={back}
          disabled={!tab || tab.historyIndex <= 0}
        >
          <ChevronLeft size={16} strokeWidth={1.9} />
        </IconButton>
        <span className="hidden sm:contents">
          <IconButton
            label="Suivant"
            onClick={forward}
            disabled={!tab || tab.historyIndex >= tab.history.length - 1}
          >
            <ChevronRight size={16} strokeWidth={1.9} />
          </IconButton>
        </span>
        <IconButton label="Recharger" onClick={reload}>
          <RotateCw size={14} strokeWidth={1.9} />
        </IconButton>
        <span className="hidden sm:contents">
          <IconButton label="Accueil" onClick={goHome}>
            <Home size={15} strokeWidth={1.9} />
          </IconButton>
        </span>
      </div>

      <div ref={wrapRef} className="relative min-w-0 flex-1">
        <div
          className={cn(
            "flex h-10 items-center gap-2 rounded-ui border bg-surface px-2.5 transition-colors duration-100",
            focused ? "border-accent" : "border-line hover:border-muted/50",
          )}
        >
          {pending ? (
            <ShieldAlert size={15} className="shrink-0 text-warning" strokeWidth={2} />
          ) : riskAccepted ? (
            <ShieldAlert size={15} className="shrink-0 text-danger" strokeWidth={2} />
          ) : isHttp ? (
            <ShieldAlert size={15} className="shrink-0 text-warning" strokeWidth={2} />
          ) : isHttps ? (
            <ShieldCheck size={15} className="shrink-0 text-success" strokeWidth={2} />
          ) : (
            <Search size={14} className="shrink-0 text-muted" strokeWidth={1.9} />
          )}

          <input
            ref={inputRef}
            value={text}
            onChange={(e) => {
              setText(e.target.value);
              setSuggestOpen(true);
            }}
            onFocus={(e) => {
              setFocused(true);
              setSuggestOpen(true);
              e.currentTarget.select();
            }}
            onBlur={() => setFocused(false)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                submit();
              } else if (e.key === "Escape") {
                setText(pending ? pending.url : displayUrl);
                setSuggestOpen(false);
                inputRef.current?.blur();
              }
            }}
            aria-label="Rechercher ou saisir une adresse"
            placeholder="Adresse ou recherche"
            spellCheck={false}
            autoComplete="off"
            autoCapitalize="off"
            className="min-w-0 flex-1 bg-transparent text-[13px] text-ink outline-none placeholder:text-muted/80"
          />

          {riskAccepted && !pending ? (
            <span className="hidden rounded-[4px] border border-danger/35 bg-danger-soft px-1.5 py-0.5 font-mono text-[9px] uppercase tracking-[0.06em] text-danger sm:inline">
              risque accepté
            </span>
          ) : isHttp && !pending ? (
            <span className="hidden rounded-[4px] border border-warning/35 bg-warning-soft px-1.5 py-0.5 font-mono text-[9px] uppercase tracking-[0.06em] text-warning sm:inline">
              non chiffré
            </span>
          ) : null}

          <button
            type="button"
            aria-label={saved ? "Retirer des favoris" : "Ajouter aux favoris"}
            title={saved ? "Retirer des favoris (Ctrl+D)" : "Ajouter aux favoris (Ctrl+D)"}
            disabled={isNewtab}
            onClick={toggleBookmark}
            className={cn(
              "focus-ring flex h-7 w-7 shrink-0 items-center justify-center rounded-[6px] transition-colors hover:bg-raised disabled:opacity-30",
              saved ? "text-accent" : "text-muted hover:text-ink",
            )}
          >
            <Star size={14} strokeWidth={2} fill={saved ? "currentColor" : "none"} />
          </button>

          <span className="hidden h-4 w-px bg-line sm:block" aria-hidden="true" />

          <button
            type="button"
            onClick={() => togglePanel("shield")}
            title={`Bouclier — ${FILTER_STATS.network.toLocaleString("fr-FR")} règles réseau`}
            aria-label="Ouvrir le panneau Bouclier"
            className={cn(
              "focus-ring hidden h-6 shrink-0 items-center gap-1.5 rounded-[6px] border px-1.5 font-mono text-[10px] leading-none transition-colors sm:flex",
              shieldEnabled
                ? "border-accent/30 bg-accent-soft text-accent hover:border-accent/60"
                : "border-line bg-raised text-muted hover:text-ink",
            )}
          >
            {shieldEnabled ? (
              <ShieldCheck size={12} strokeWidth={2.2} />
            ) : (
              <ShieldOff size={12} strokeWidth={2.2} />
            )}
            <span className="tabular-nums">{compactNumber(FILTER_STATS.network)}</span>
          </button>
        </div>

        {suggestOpen ? (
          <div className="anim-fade absolute inset-x-0 top-[calc(100%+6px)] z-40 overflow-hidden rounded-ui border border-line bg-surface shadow-none">
            {inputUrl ? (
              <button
                type="button"
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => submit(text)}
                className="flex w-full items-center gap-2.5 border-b border-line px-3 py-2.5 text-left transition-colors hover:bg-raised"
              >
                {inputUrl.isSearch ? (
                  <Search size={14} className="shrink-0 text-accent" strokeWidth={2} />
                ) : (
                  <ArrowUpRight size={14} className="shrink-0 text-accent" strokeWidth={2} />
                )}
                <span className="min-w-0 flex-1 truncate text-[12.5px] text-ink">
                  {inputUrl.isSearch ? (
                    <>
                      Rechercher <span className="font-medium">« {text.trim()} »</span> avec {engine.label}
                    </>
                  ) : (
                    <>Ouvrir {inputUrl.url}</>
                  )}
                </span>
                <span className="hidden font-mono text-[10px] text-muted sm:inline">Entrée</span>
              </button>
            ) : null}

            {suggestions.length > 0 ? (
              <div className="py-1">
                <div className="mono-label px-3 pb-1 pt-1.5">
                  {text.trim() ? "Favoris correspondants" : "Favoris épinglés"}
                </div>
                {suggestions.map((s) => (
                  <button
                    key={s.url}
                    type="button"
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={() => {
                      setText(s.url);
                      setSuggestOpen(false);
                      inputRef.current?.blur();
                      navigate(s.url);
                    }}
                    className="flex w-full items-center gap-2.5 px-3 py-2 text-left transition-colors hover:bg-raised"
                  >
                    <Star size={13} className="shrink-0 text-accent" strokeWidth={2} fill="currentColor" />
                    <span className="min-w-0 flex-1 truncate text-[12.5px] text-ink">{s.title}</span>
                    <span className="hidden max-w-[40%] shrink-0 truncate font-mono text-[10px] text-muted sm:inline">
                      {s.hint}
                    </span>
                  </button>
                ))}
              </div>
            ) : null}

            {!inputUrl && suggestions.length === 0 ? (
              <div className="px-3 py-3 text-[12px] text-muted">
                Saisissez une adresse ou un terme à rechercher.
              </div>
            ) : null}
          </div>
        ) : null}
      </div>

      <button
        type="button"
        aria-label="Panneaux Burn.st"
        title="Panneaux (Bouclier, Sécurité, Coffre, Tor…)"
        onClick={() => togglePanel(activePanel ?? "shield")}
        className={cn(
          "focus-ring flex h-9 w-9 shrink-0 items-center justify-center rounded-ui border transition-colors duration-100 sm:h-10 sm:w-10",
          activePanel
            ? "border-accent/45 bg-accent-soft text-accent"
            : "border-line bg-surface text-muted hover:bg-raised hover:text-ink",
        )}
      >
        <LayoutGrid size={16} strokeWidth={1.9} />
      </button>
    </div>
  );
}
