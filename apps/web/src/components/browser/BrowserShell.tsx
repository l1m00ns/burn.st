"use client";

import type { CSSProperties } from "react";
import { useEffect, useRef } from "react";

import { THEMES, accentInk } from "@/lib/data";
import { useBurnst } from "@/store/useBurnst";

import { AddressBar } from "./AddressBar";
import { BrandTile } from "./Brand";
import { SidePanel } from "./SidePanel";
import { StatusBar } from "./StatusBar";
import { TabStrip } from "./TabStrip";
import { Toasts } from "./Toasts";
import { WebView } from "./WebView";

function BootSplash() {
  return (
    <div className="flex h-dvh w-full flex-col items-center justify-center gap-3 bg-[#0d0d0f] text-[#f2efe9]">
      <BrandTile size={40} className="rounded-[10px]" />
      <div className="font-mono text-[10px] uppercase tracking-[0.14em] text-[#98948c]">Chargement de la console…</div>
    </div>
  );
}

export function BrowserShell() {
  const hydrated = useBurnst((s) => s.hydrated);
  const settings = useBurnst((s) => s.settings);
  const activePanel = useBurnst((s) => s.activePanel);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    void useBurnst.persist.rehydrate();
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      if (mod) {
        const key = e.key.toLowerCase();
        if (key === "l") {
          e.preventDefault();
          inputRef.current?.focus();
          inputRef.current?.select();
          return;
        }
        if (key === "t") {
          e.preventDefault();
          useBurnst.getState().newTab();
          return;
        }
        if (key === "w") {
          e.preventDefault();
          const s = useBurnst.getState();
          s.closeTab(s.activeTabId);
          return;
        }
        if (key === "d") {
          e.preventDefault();
          const s = useBurnst.getState();
          const tab = s.tabs.find((t) => t.id === s.activeTabId);
          if (!tab || tab.url === "servo:newtab") return;
          const existing = s.bookmarks.find((b) => b.url === tab.url);
          if (existing) {
            s.removeBookmark(existing.id);
            s.pushToast("Favori retiré");
          } else {
            const ok = s.addBookmark({ title: tab.url.replace(/^https?:\/\//, "").replace(/\/$/, ""), url: tab.url, folder: "Favoris" });
            if (ok) s.pushToast("Ajouté aux favoris", "success");
          }
          return;
        }
        return;
      }
      if (e.key === "Escape" && activePanel && !useBurnst.getState().pending) {
        useBurnst.getState().setActivePanel(null);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [activePanel]);

  if (!hydrated) return <BootSplash />;

  const theme = THEMES.find((t) => t.id === settings.theme) ?? THEMES[0];
  const vars = {
    ...theme.vars,
    "--accent": settings.accent,
    "--accent-ink": accentInk(settings.accent),
    "--radius": `${settings.radius}px`,
    colorScheme: theme.dark ? "dark" : "light",
  } as CSSProperties;

  return (
    <div
      style={vars}
      data-theme={theme.id}
      data-density={settings.density}
      className="flex h-dvh w-full flex-col overflow-hidden bg-bg font-sans text-ink antialiased"
    >
      <TabStrip />
      <AddressBar inputRef={inputRef} />
      <div className="relative flex min-h-0 flex-1">
        <main className="relative flex min-w-0 flex-1 flex-col">
          <WebView />
        </main>
        <SidePanel />
      </div>
      <StatusBar />
      <Toasts />
    </div>
  );
}
