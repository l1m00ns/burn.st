"use client";

import { AlertTriangle, Globe, Plus, Search, X } from "lucide-react";
import { useShallow } from "zustand/react/shallow";

import { NEWTAB_URL } from "@/lib/data";
import { cn } from "@/lib/cn";
import { searchQueryOf, siteUrl, tabTitleFor } from "@/lib/resolve";
import { useBurnst } from "@/store/useBurnst";

import { BrandTile } from "./Brand";

function TabIcon({ url, risky }: { url: string; risky?: boolean }) {
  if (risky) return <AlertTriangle size={13} className="shrink-0 text-danger" strokeWidth={2} />;
  if (url === NEWTAB_URL) return <BrandTile size={13} className="rounded-[3px]" />;
  if (searchQueryOf(url)) return <Search size={13} className="shrink-0 text-muted" strokeWidth={1.9} />;
  const u = siteUrl(url);
  if (u && u.protocol === "https:") {
    return <Globe size={13} className="shrink-0 text-muted" strokeWidth={1.9} />;
  }
  return <AlertTriangle size={13} className="shrink-0 text-warning" strokeWidth={2} />;
}

export function TabStrip() {
  const tabs = useBurnst((s) => s.tabs);
  const activeTabId = useBurnst((s) => s.activeTabId);
  const { activateTab, closeTab, newTab } = useBurnst(
    useShallow((s) => ({ activateTab: s.activateTab, closeTab: s.closeTab, newTab: s.newTab })),
  );

  return (
    <header className="flex h-11 shrink-0 items-center gap-1.5 border-b border-line bg-bg px-2 sm:px-2.5">
      <div className="mr-1 flex shrink-0 items-center gap-2 pl-0.5">
        <BrandTile size={22} />
        <span className="hidden text-[13px] font-semibold tracking-[-0.01em] text-ink md:inline">
          Burn.st
        </span>
        <span className="hidden rounded-[4px] border border-line px-1.5 py-px font-mono text-[9px] uppercase tracking-[0.08em] text-muted lg:inline">
          expérimental
        </span>
      </div>

      <div
        role="tablist"
        aria-label="Onglets"
        className="scroll-none flex h-full min-w-0 flex-1 items-center gap-1 overflow-x-auto"
      >
        {tabs.map((tab) => {
          const active = tab.id === activeTabId;
          const risky = Boolean(tab.riskAccepted);
          return (
            <div
              key={tab.id}
              role="tab"
              aria-selected={active}
              tabIndex={0}
              onClick={() => activateTab(tab.id)}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  activateTab(tab.id);
                }
              }}
              onAuxClick={(e) => {
                if (e.button === 1) closeTab(tab.id);
              }}
              className={cn(
                "focus-ring group relative flex h-8 min-w-[112px] max-w-[200px] shrink-0 cursor-default items-center gap-2 rounded-ui border px-2.5 text-[12px] transition-colors duration-100",
                active
                  ? "border-line bg-surface text-ink"
                  : "border-transparent bg-transparent text-muted hover:bg-raised/70 hover:text-ink",
              )}
            >
              {active ? (
                <span className="absolute inset-x-0 top-0 h-[2px] rounded-t-ui bg-accent" aria-hidden="true" />
              ) : null}
              <TabIcon url={tab.url} risky={risky} />
              <span className="min-w-0 flex-1 truncate font-medium">
                {risky ? `${tabTitleFor(tab.url)} — risque accepté` : tabTitleFor(tab.url)}
              </span>
              <button
                type="button"
                aria-label={`Fermer l'onglet ${tabTitleFor(tab.url)}`}
                title="Fermer l'onglet (Ctrl+W)"
                onClick={(e) => {
                  e.stopPropagation();
                  closeTab(tab.id);
                }}
                className={cn(
                  "focus-ring -mr-1 flex h-5 w-5 shrink-0 items-center justify-center rounded-[5px] text-muted transition-colors hover:bg-raised hover:text-ink",
                  active ? "opacity-100" : "opacity-0 group-hover:opacity-100 focus-visible:opacity-100",
                )}
              >
                <X size={12} strokeWidth={2.2} />
              </button>
            </div>
          );
        })}

        <button
          type="button"
          aria-label="Nouvel onglet"
          title="Nouvel onglet (Ctrl+T)"
          onClick={() => newTab()}
          className="focus-ring ml-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-ui text-muted transition-colors hover:bg-raised hover:text-ink"
        >
          <Plus size={15} strokeWidth={2} />
        </button>
      </div>
    </header>
  );
}
