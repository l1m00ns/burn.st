"use client";

import type { ComponentType } from "react";

import { PANELS } from "@/lib/data";
import { cn } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { AppearancePanel } from "../panels/AppearancePanel";
import { BookmarksPanel } from "../panels/BookmarksPanel";
import { ExtensionsPanel } from "../panels/ExtensionsPanel";
import { SecurityPanel } from "../panels/SecurityPanel";
import { SettingsPanel } from "../panels/SettingsPanel";
import { ShieldPanel } from "../panels/ShieldPanel";
import { TorPanel } from "../panels/TorPanel";
import { VaultPanel } from "../panels/VaultPanel";

const BODIES: Record<string, ComponentType> = {
  shield: ShieldPanel,
  security: SecurityPanel,
  vault: VaultPanel,
  tor: TorPanel,
  bookmarks: BookmarksPanel,
  appearance: AppearancePanel,
  extensions: ExtensionsPanel,
  settings: SettingsPanel,
};

export function SidePanel() {
  const activePanel = useBurnst((s) => s.activePanel);
  const setActivePanel = useBurnst((s) => s.setActivePanel);

  if (!activePanel) return null;

  const Body = BODIES[activePanel];
  if (!Body) return null;

  return (
    <>
      <div
        className="anim-fade absolute inset-0 z-30 bg-black/45 lg:hidden"
        aria-hidden="true"
        onClick={() => setActivePanel(null)}
      />
      <aside
        aria-label="Panneau Burn.st"
        className="anim-panel absolute inset-y-0 right-0 z-40 flex w-[min(100%,400px)] flex-col border-l border-line bg-surface shadow-none lg:static lg:z-auto lg:w-[372px] lg:shrink-0 lg:animate-none"
      >
        <nav aria-label="Panneaux" className="grid shrink-0 grid-cols-4 gap-1 border-b border-line bg-bg p-2">
          {PANELS.map((p) => {
            const active = p.id === activePanel;
            return (
              <button
                key={p.id}
                type="button"
                aria-current={active ? "page" : undefined}
                onClick={() => setActivePanel(p.id)}
                className={cn(
                  "focus-ring flex flex-col items-center gap-1 rounded-[7px] border px-1 py-1.5 transition-colors duration-100",
                  active
                    ? "border-accent/45 bg-accent-soft text-accent"
                    : "border-transparent text-muted hover:bg-raised hover:text-ink",
                )}
              >
                <span
                  className={cn(
                    "flex h-5 w-7 items-center justify-center rounded-[4px] border font-mono text-[9px] leading-none tracking-[0.04em]",
                    active ? "border-accent/40 text-accent" : "border-line text-muted",
                  )}
                >
                  {p.glyph}
                </span>
                <span className="max-w-full truncate text-[10px] font-medium leading-3">{p.short}</span>
              </button>
            );
          })}
        </nav>

        <div className="min-h-0 flex-1">
          <Body />
        </div>
      </aside>
    </>
  );
}
