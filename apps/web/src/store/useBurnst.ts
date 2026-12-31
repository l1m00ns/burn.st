"use client";

import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

import {
  DEFAULT_BOOKMARKS,
  DEFAULT_FOLDERS,
  DEFAULT_SETTINGS,
  DEFAULT_TAB,
  NEWTAB_URL,
  THEMES,
  defaultAccentFor,
  isValidHex,
} from "@/lib/data";
import { analyzeUrl } from "@/lib/phishing";
import { resolveInput } from "@/lib/resolve";
import type {
  Bookmark,
  Density,
  PanelId,
  PendingNavigation,
  PersistedState,
  SearchEngineId,
  Settings,
  Tab,
  ThemeId,
  Toast,
  TorSettings,
  TorStatus,
} from "@/lib/types";

export type NavigateResult = "navigated" | "held" | "ignored";

interface BurnstState extends PersistedState {
  // Runtime (never persisted)
  hydrated: boolean;
  activePanel: PanelId | null;
  pending: PendingNavigation | null;
  reloadTick: number;
  toasts: Toast[];
  vaultUnlocked: boolean;
  torStatus: TorStatus;
  torStep: number;
  torCircuit: string;

  // Lifecycle
  setHydrated: (value: boolean) => void;

  // Chrome
  newTab: (url?: string) => void;
  closeTab: (id: string) => void;
  activateTab: (id: string) => void;
  navigate: (input: string) => NavigateResult;
  back: () => void;
  forward: () => void;
  reload: () => void;
  goHome: () => void;
  confirmPending: () => void;
  cancelPending: () => void;
  openSecurityFromPending: () => void;
  setActivePanel: (panel: PanelId | null) => void;
  togglePanel: (panel: PanelId) => void;

  // Settings
  setTheme: (theme: ThemeId) => void;
  setAccent: (accent: string) => void;
  setRadius: (radius: number) => void;
  setDensity: (density: Density) => void;
  setSearchEngine: (engine: SearchEngineId) => void;
  setHomepage: (homepage: string) => void;
  setDoNotTrack: (value: boolean) => void;
  setBlockThirdPartyCookies: (value: boolean) => void;
  updateShield: (patch: Partial<Settings["shield"]>) => void;
  toggleFilterList: (id: string) => void;
  updateSecurity: (patch: Partial<Settings["security"]>) => void;
  updateTor: (patch: Partial<TorSettings>) => void;
  resetAll: () => void;

  // Bookmarks & notes
  addBookmark: (input: { title: string; url: string; folder: string; pinned?: boolean }) => boolean;
  editBookmark: (id: string, patch: Partial<Pick<Bookmark, "title" | "url" | "folder" | "pinned">>) => void;
  removeBookmark: (id: string) => void;
  togglePin: (id: string) => void;
  setNote: (note: string) => void;

  // Session tools
  unlockVault: () => void;
  lockVault: () => void;
  connectTor: () => void;
  disconnectTor: () => void;
  newTorIdentity: () => void;

  // Toasts
  pushToast: (message: string, tone?: Toast["tone"]) => void;
  dismissToast: (id: string) => void;
}

let tabCounter = 0;

function makeTab(url: string): Tab {
  tabCounter += 1;
  return {
    id: `tab-${Date.now().toString(36)}-${tabCounter}`,
    url,
    history: [url],
    historyIndex: 0,
  };
}

function makeBookmarkId(): string {
  return `bm-${Date.now().toString(36)}-${Math.floor(Math.random() * 1e5).toString(36)}`;
}

function normalizeBookmarkUrl(raw: string): string {
  const value = raw.trim();
  if (!value) return "";
  if (/^https?:\/\//i.test(value)) return value;
  if (/^[^\s/]+\.[a-z]{2,}/i.test(value)) return `https://${value}`;
  return "";
}

function sanitizeTabs(input: unknown): Tab[] {
  if (!Array.isArray(input)) return [{ ...DEFAULT_TAB }];
  const tabs: Tab[] = [];
  for (const raw of input) {
    if (!raw || typeof raw !== "object") continue;
    const t = raw as Partial<Tab>;
    if (typeof t.id !== "string" || typeof t.url !== "string") continue;
    const history = Array.isArray(t.history)
      ? t.history.filter((u): u is string => typeof u === "string")
      : [t.url];
    const historyIndex =
      typeof t.historyIndex === "number" && t.historyIndex >= 0 && t.historyIndex < history.length
        ? t.historyIndex
        : history.length - 1;
    tabs.push({
      id: t.id,
      url: history[historyIndex] ?? t.url,
      riskAccepted: Boolean(t.riskAccepted),
      history: history.length ? history : [NEWTAB_URL],
      historyIndex,
    });
  }
  return tabs.length ? tabs : [{ ...DEFAULT_TAB }];
}

function mergeSettings(base: Settings, saved: unknown): Settings {
  if (!saved || typeof saved !== "object") return base;
  const s = saved as Partial<Settings>;
  const themeValid = THEMES.some((t) => t.id === s.theme);
  const theme = themeValid ? (s.theme as ThemeId) : base.theme;
  const accent = typeof s.accent === "string" && isValidHex(s.accent) ? s.accent : base.accent;
  const radius = typeof s.radius === "number" ? Math.min(16, Math.max(4, Math.round(s.radius))) : base.radius;
  const density: Density = s.density === "compact" ? "compact" : "confortable";
  const engines: SearchEngineId[] = ["duckduckgo", "brave", "startpage", "google", "bing"];
  const searchEngine = engines.includes(s.searchEngine as SearchEngineId)
    ? (s.searchEngine as SearchEngineId)
    : base.searchEngine;
  return {
    ...base,
    ...s,
    theme,
    accent,
    radius,
    density,
    searchEngine,
    homepage: typeof s.homepage === "string" && s.homepage.trim() ? s.homepage.trim() : base.homepage,
    shield: {
      ...base.shield,
      ...(s.shield ?? {}),
      lists: { ...base.shield.lists, ...(s.shield?.lists ?? {}) },
    },
    security: { ...base.security, ...(s.security ?? {}) },
    tor: { ...base.tor, ...(s.tor ?? {}) },
    doNotTrack: typeof s.doNotTrack === "boolean" ? s.doNotTrack : base.doNotTrack,
    blockThirdPartyCookies:
      typeof s.blockThirdPartyCookies === "boolean" ? s.blockThirdPartyCookies : base.blockThirdPartyCookies,
  };
}

let toastCounter = 0;
let torTimer: ReturnType<typeof setTimeout> | null = null;

function randomCircuit(): string {
  const hex = "0123456789ABCDEF";
  let out = "";
  for (let i = 0; i < 8; i += 1) out += hex[Math.floor(Math.random() * 16)];
  return out;
}

export const useBurnst = create<BurnstState>()(
  persist<BurnstState, [], [], PersistedState>(
    (set, get) => ({
      tabs: [{ ...DEFAULT_TAB }],
      activeTabId: DEFAULT_TAB.id,
      settings: DEFAULT_SETTINGS,
      bookmarks: DEFAULT_BOOKMARKS,
      folders: [...DEFAULT_FOLDERS],
      note: "",

      hydrated: false,
      activePanel: null,
      pending: null,
      reloadTick: 0,
      toasts: [],
      vaultUnlocked: false,
      torStatus: "stopped",
      torStep: 0,
      torCircuit: "",

      setHydrated: (value) => set({ hydrated: value }),

      newTab: (url) => {
        const target = url && url.trim() ? url.trim() : NEWTAB_URL;
        const tab = makeTab(target);
        set((state) => ({
          tabs: [...state.tabs, tab],
          activeTabId: tab.id,
          pending: null,
        }));
      },

      closeTab: (id) => {
        const state = get();
        if (state.tabs.length === 1) {
          const fresh = makeTab(NEWTAB_URL);
          set({ tabs: [fresh], activeTabId: fresh.id, pending: null });
          return;
        }
        const index = state.tabs.findIndex((t) => t.id === id);
        if (index < 0) return;
        const tabs = state.tabs.filter((t) => t.id !== id);
        let activeTabId = state.activeTabId;
        if (activeTabId === id) {
          const next = tabs[Math.min(index, tabs.length - 1)];
          activeTabId = next.id;
        }
        set({ tabs, activeTabId, pending: null });
      },

      activateTab: (id) => {
        if (!get().tabs.some((t) => t.id === id)) return;
        set({ activeTabId: id, pending: null });
      },

      navigate: (input) => {
        const state = get();
        const resolved = resolveInput(input, state.settings.searchEngine);
        if (!resolved) return "ignored";
        const tab = state.tabs.find((t) => t.id === state.activeTabId);
        if (!tab) return "ignored";

        if (state.settings.security.phishing) {
          const report = analyzeUrl(resolved.url);
          if (report.level !== "safe") {
            set({ pending: { url: resolved.url, report } });
            return "held";
          }
        }
        commitNavigation(set, get, resolved.url, false);
        return "navigated";
      },

      back: () => {
        const state = get();
        const tab = state.tabs.find((t) => t.id === state.activeTabId);
        if (!tab || tab.historyIndex <= 0) return;
        const index = tab.historyIndex - 1;
        const url = tab.history[index];
        set({
          pending: null,
          tabs: state.tabs.map((t) =>
            t.id === tab.id ? { ...t, historyIndex: index, url, riskAccepted: false } : t,
          ),
        });
      },

      forward: () => {
        const state = get();
        const tab = state.tabs.find((t) => t.id === state.activeTabId);
        if (!tab || tab.historyIndex >= tab.history.length - 1) return;
        const index = tab.historyIndex + 1;
        const url = tab.history[index];
        set({
          pending: null,
          tabs: state.tabs.map((t) =>
            t.id === tab.id ? { ...t, historyIndex: index, url, riskAccepted: false } : t,
          ),
        });
      },

      reload: () => set((state) => ({ reloadTick: state.reloadTick + 1, pending: null })),

      goHome: () => {
        get().navigate(get().settings.homepage || NEWTAB_URL);
      },

      confirmPending: () => {
        const pending = get().pending;
        if (!pending) return;
        commitNavigation(set, get, pending.url, true);
      },

      cancelPending: () => set({ pending: null }),

      openSecurityFromPending: () => set({ pending: null, activePanel: "security" }),

      setActivePanel: (panel) => set({ activePanel: panel }),

      togglePanel: (panel) =>
        set((state) => ({ activePanel: state.activePanel === panel ? null : panel })),

      setTheme: (theme) =>
        set((state) => {
          if (!THEMES.some((t) => t.id === theme)) return state;
          return { settings: { ...state.settings, theme, accent: defaultAccentFor(theme) } };
        }),

      setAccent: (accent) => {
        if (!isValidHex(accent)) return;
        set((state) => ({ settings: { ...state.settings, accent: accent.toLowerCase() } }));
      },

      setRadius: (radius) =>
        set((state) => ({
          settings: { ...state.settings, radius: Math.min(16, Math.max(4, Math.round(radius))) },
        })),

      setDensity: (density) =>
        set((state) => ({ settings: { ...state.settings, density } })),

      setSearchEngine: (searchEngine) =>
        set((state) => ({ settings: { ...state.settings, searchEngine } })),

      setHomepage: (homepage) =>
        set((state) => ({ settings: { ...state.settings, homepage: homepage.trim() || NEWTAB_URL } })),

      setDoNotTrack: (doNotTrack) =>
        set((state) => ({ settings: { ...state.settings, doNotTrack } })),

      setBlockThirdPartyCookies: (blockThirdPartyCookies) =>
        set((state) => ({ settings: { ...state.settings, blockThirdPartyCookies } })),

      updateShield: (patch) =>
        set((state) => ({ settings: { ...state.settings, shield: { ...state.settings.shield, ...patch } } })),

      toggleFilterList: (id) =>
        set((state) => ({
          settings: {
            ...state.settings,
            shield: {
              ...state.settings.shield,
              lists: { ...state.settings.shield.lists, [id]: !state.settings.shield.lists[id] },
            },
          },
        })),

      updateSecurity: (patch) =>
        set((state) => ({ settings: { ...state.settings, security: { ...state.settings.security, ...patch } } })),

      updateTor: (patch) =>
        set((state) => ({ settings: { ...state.settings, tor: { ...state.settings.tor, ...patch } } })),

      resetAll: () => {
        if (torTimer) clearTimeout(torTimer);
        torTimer = null;
        const fresh = makeTab(NEWTAB_URL);
        set({
          tabs: [fresh],
          activeTabId: fresh.id,
          settings: {
            ...DEFAULT_SETTINGS,
            shield: { ...DEFAULT_SETTINGS.shield, lists: { ...DEFAULT_SETTINGS.shield.lists } },
            security: { ...DEFAULT_SETTINGS.security },
            tor: { ...DEFAULT_SETTINGS.tor },
          },
          bookmarks: DEFAULT_BOOKMARKS.map((b) => ({ ...b })),
          folders: [...DEFAULT_FOLDERS],
          note: "",
          activePanel: null,
          pending: null,
          vaultUnlocked: false,
          torStatus: "stopped",
          torStep: 0,
          torCircuit: "",
        });
      },

      addBookmark: ({ title, url, folder, pinned }) => {
        const cleanUrl = normalizeBookmarkUrl(url);
        if (!cleanUrl) return false;
        const state = get();
        const existing = state.bookmarks.find((b) => b.url === cleanUrl);
        const folderName = folder.trim() || state.folders[0] || "Favoris";
        if (existing) {
          set({
            bookmarks: state.bookmarks.map((b) =>
              b.id === existing.id
                ? { ...b, title: title.trim() || b.title, folder: folderName, pinned: pinned ?? b.pinned }
                : b,
            ),
          });
          return true;
        }
        const bookmark: Bookmark = {
          id: makeBookmarkId(),
          title: title.trim() || cleanUrl.replace(/^https?:\/\//, "").replace(/\/$/, ""),
          url: cleanUrl,
          folder: folderName,
          pinned: Boolean(pinned),
          addedAt: Date.now(),
        };
        const folders = state.folders.includes(folderName) ? state.folders : [...state.folders, folderName];
        set({ bookmarks: [bookmark, ...state.bookmarks], folders });
        return true;
      },

      editBookmark: (id, patch) =>
        set((state) => ({
          bookmarks: state.bookmarks.map((b) => {
            if (b.id !== id) return b;
            const nextUrl = patch.url !== undefined ? normalizeBookmarkUrl(patch.url) || b.url : b.url;
            return {
              ...b,
              ...patch,
              url: nextUrl,
              title: (patch.title ?? b.title).trim() || b.title,
              folder: (patch.folder ?? b.folder).trim() || b.folder,
            };
          }),
        })),

      removeBookmark: (id) =>
        set((state) => ({ bookmarks: state.bookmarks.filter((b) => b.id !== id) })),

      togglePin: (id) =>
        set((state) => ({
          bookmarks: state.bookmarks.map((b) => (b.id === id ? { ...b, pinned: !b.pinned } : b)),
        })),

      setNote: (note) => set({ note }),

      unlockVault: () => set({ vaultUnlocked: true }),
      lockVault: () => set({ vaultUnlocked: false }),

      connectTor: () => {
        const state = get();
        if (state.torStatus !== "stopped") return;
        if (torTimer) clearTimeout(torTimer);
        set({ torStatus: "connecting", torStep: 0 });
        const advance = (step: number) => {
          torTimer = setTimeout(() => {
            if (useBurnst.getState().torStatus !== "connecting") return;
            if (step >= 3) {
              set({ torStatus: "connected", torStep: 4, torCircuit: randomCircuit() });
              get().pushToast("Circuit Tor de démonstration établi", "success");
              return;
            }
            set({ torStep: step });
            advance(step + 1);
          }, 650);
        };
        advance(0);
      },

      disconnectTor: () => {
        if (torTimer) clearTimeout(torTimer);
        torTimer = null;
        set({ torStatus: "stopped", torStep: 0, torCircuit: "" });
      },

      newTorIdentity: () => {
        const state = get();
        if (state.torStatus !== "connected") return;
        if (torTimer) clearTimeout(torTimer);
        set({ torStatus: "connecting", torStep: 2, torCircuit: "" });
        torTimer = setTimeout(() => {
          if (useBurnst.getState().torStatus !== "connecting") return;
          set({ torStatus: "connected", torStep: 4, torCircuit: randomCircuit() });
          get().pushToast("Nouvelle identité : circuit reconstruit (démo)", "success");
        }, 900);
      },

      pushToast: (message, tone = "info") => {
        toastCounter += 1;
        const id = `toast-${toastCounter}`;
        set((state) => ({ toasts: [...state.toasts.slice(-2), { id, message, tone }] }));
        setTimeout(() => {
          useBurnst.setState((state) => ({ toasts: state.toasts.filter((t) => t.id !== id) }));
        }, 2800);
      },

      dismissToast: (id) =>
        set((state) => ({ toasts: state.toasts.filter((t) => t.id !== id) })),
    }),
    {
      name: "burnst-console-v1",
      version: 1,
      storage: createJSONStorage<PersistedState>(() => localStorage),
      skipHydration: true,
      partialize: (state): PersistedState => ({
        tabs: state.tabs,
        activeTabId: state.activeTabId,
        settings: state.settings,
        bookmarks: state.bookmarks,
        folders: state.folders,
        note: state.note,
      }),
      merge: (persisted, current) => {
        const p = (persisted ?? {}) as Partial<PersistedState>;
        const tabs = sanitizeTabs(p.tabs);
        const activeTabId = tabs.some((t) => t.id === p.activeTabId) ? (p.activeTabId as string) : tabs[0].id;
        const folders =
          Array.isArray(p.folders) && p.folders.length
            ? p.folders.filter((f): f is string => typeof f === "string" && f.trim().length > 0)
            : [...DEFAULT_FOLDERS];
        const bookmarks = Array.isArray(p.bookmarks)
          ? p.bookmarks.filter(
              (b): b is Bookmark =>
                Boolean(b) &&
                typeof b.id === "string" &&
                typeof b.url === "string" &&
                typeof b.title === "string",
            )
          : DEFAULT_BOOKMARKS;
        return {
          ...current,
          tabs,
          activeTabId,
          settings: mergeSettings(current.settings, p.settings),
          bookmarks: bookmarks.length ? bookmarks : DEFAULT_BOOKMARKS,
          folders: folders.length ? folders : [...DEFAULT_FOLDERS],
          note: typeof p.note === "string" ? p.note : "",
        };
      },
      onRehydrateStorage: () => () => {
        useBurnst.setState({ hydrated: true });
      },
    },
  ),
);

type StoreSet = (partial: Partial<BurnstState> | ((state: BurnstState) => Partial<BurnstState>)) => void;
type StoreGet = () => BurnstState;

function commitNavigation(set: StoreSet, get: StoreGet, url: string, riskAccepted: boolean): void {
  const state = get();
  const tabs = state.tabs.map((tab) => {
    if (tab.id !== state.activeTabId) return tab;
    if (url === tab.url) return { ...tab, riskAccepted };
    const truncated = tab.history.slice(0, tab.historyIndex + 1);
    const history = [...truncated, url].slice(-50);
    return {
      ...tab,
      url,
      riskAccepted,
      history,
      historyIndex: history.length - 1,
    };
  });
  set({ tabs, pending: null });
}
