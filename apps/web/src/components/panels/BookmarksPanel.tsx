"use client";

import { useMemo, useState } from "react";
import { ExternalLink, Folder, Pencil, Pin, PinOff, Plus, Search, Trash2, X } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { Toggle } from "@/components/ui/Toggle";
import { hostOf } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame } from "./PanelFrame";

interface Draft {
  title: string;
  url: string;
  folder: string;
  pinned: boolean;
}

const EMPTY_DRAFT: Draft = { title: "", url: "", folder: "Favoris", pinned: false };

export function BookmarksPanel() {
  const bookmarks = useBurnst((s) => s.bookmarks);
  const folders = useBurnst((s) => s.folders);
  const addBookmark = useBurnst((s) => s.addBookmark);
  const editBookmark = useBurnst((s) => s.editBookmark);
  const removeBookmark = useBurnst((s) => s.removeBookmark);
  const togglePin = useBurnst((s) => s.togglePin);
  const navigate = useBurnst((s) => s.navigate);
  const pushToast = useBurnst((s) => s.pushToast);

  const [query, setQuery] = useState("");
  const [folder, setFolder] = useState<string>("__all");
  const [draft, setDraft] = useState<Draft>(EMPTY_DRAFT);
  const [draftError, setDraftError] = useState("");
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editDraft, setEditDraft] = useState<Draft>(EMPTY_DRAFT);

  const visible = useMemo(() => {
    const q = query.trim().toLowerCase();
    return [...bookmarks]
      .filter((b) => (folder === "__all" ? true : b.folder === folder))
      .filter((b) => !q || `${b.title} ${b.url} ${b.folder}`.toLowerCase().includes(q))
      .sort((a, b) => Number(b.pinned) - Number(a.pinned) || b.addedAt - a.addedAt);
  }, [bookmarks, folder, query]);

  const submitNew = (e: React.FormEvent) => {
    e.preventDefault();
    if (!draft.url.trim()) {
      setDraftError("Indiquez une adresse (ex. https://servo.org).");
      return;
    }
    const ok = addBookmark({
      title: draft.title,
      url: draft.url,
      folder: draft.folder || folders[0] || "Favoris",
      pinned: draft.pinned,
    });
    if (!ok) {
      setDraftError("Adresse invalide : utilisez http(s)://… ou un domaine comme servo.org.");
      return;
    }
    setDraft({ ...EMPTY_DRAFT, folder: draft.folder });
    setDraftError("");
    pushToast("Favori ajouté", "success");
  };

  const startEdit = (id: string) => {
    const b = bookmarks.find((x) => x.id === id);
    if (!b) return;
    setEditingId(id);
    setEditDraft({ title: b.title, url: b.url, folder: b.folder, pinned: b.pinned });
  };

  const saveEdit = () => {
    if (!editingId) return;
    editBookmark(editingId, {
      title: editDraft.title,
      url: editDraft.url,
      folder: editDraft.folder,
      pinned: editDraft.pinned,
    });
    setEditingId(null);
    pushToast("Favori modifié", "success");
  };

  return (
    <PanelFrame title="Favoris" subtitle={`${bookmarks.length} favori${bookmarks.length > 1 ? "s" : ""} · ${folders.length} dossiers`}>
      <div className="space-y-3">
        <Card>
          <form onSubmit={submitNew} className="space-y-2">
            <div className="mono-label">Ajouter un favori</div>
            <input
              value={draft.title}
              onChange={(e) => setDraft({ ...draft, title: e.target.value })}
              placeholder="Titre (optionnel)"
              aria-label="Titre du favori"
              className="field"
            />
            <input
              value={draft.url}
              onChange={(e) => {
                setDraft({ ...draft, url: e.target.value });
                setDraftError("");
              }}
              placeholder="https://exemple.com ou exemple.com"
              aria-label="Adresse du favori"
              spellCheck={false}
              className={`field field-mono ${draftError ? "field-error" : ""}`}
            />
            {draftError ? <p className="text-[11px] leading-4 text-danger">{draftError}</p> : null}
            <div className="flex gap-2">
              <select
                value={draft.folder}
                onChange={(e) => setDraft({ ...draft, folder: e.target.value })}
                aria-label="Dossier"
                className="field min-w-0 flex-1"
              >
                {folders.map((f) => (
                  <option key={f} value={f}>
                    {f}
                  </option>
                ))}
              </select>
              <Button type="submit" variant="primary" size="sm" className="h-[34px] shrink-0">
                <Plus size={13} strokeWidth={2.2} />
                Ajouter
              </Button>
            </div>
            <Toggle
              checked={draft.pinned}
              onChange={(v) => setDraft({ ...draft, pinned: v })}
              label="Épingler sur la page d'accueil"
            />
          </form>
        </Card>

        <div className="flex h-9 items-center gap-2 rounded-ui border border-line bg-surface px-2.5 transition-colors focus-within:border-accent">
          <Search size={13} className="shrink-0 text-muted" strokeWidth={1.9} />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filtrer les favoris…"
            aria-label="Filtrer les favoris"
            className="min-w-0 flex-1 bg-transparent text-[12.5px] text-ink outline-none placeholder:text-muted/75"
          />
          {query ? (
            <button
              type="button"
              aria-label="Effacer le filtre"
              onClick={() => setQuery("")}
              className="focus-ring flex h-5 w-5 items-center justify-center rounded-[4px] text-muted hover:bg-raised hover:text-ink"
            >
              <X size={11} strokeWidth={2.2} />
            </button>
          ) : null}
        </div>

        <div className="flex flex-wrap gap-1">
          {[{ id: "__all", label: "Tous" }, ...folders.map((f) => ({ id: f, label: f }))].map((f) => {
            const count = f.id === "__all" ? bookmarks.length : bookmarks.filter((b) => b.folder === f.id).length;
            const active = folder === f.id;
            return (
              <button
                key={f.id}
                type="button"
                onClick={() => setFolder(f.id)}
                className={`focus-ring flex h-7 shrink-0 items-center gap-1.5 rounded-[6px] border px-2.5 text-[11.5px] font-medium transition-colors ${
                  active
                    ? "border-accent/40 bg-accent-soft text-accent"
                    : "border-line bg-surface text-muted hover:text-ink"
                }`}
              >
                {f.id !== "__all" ? <Folder size={11} strokeWidth={1.9} /> : null}
                {f.label}
                <span className="font-mono text-[9.5px] opacity-75">{count}</span>
              </button>
            );
          })}
        </div>

        {visible.length === 0 ? (
          <div className="rounded-ui border border-dashed border-line px-4 py-8 text-center text-[12px] text-muted">
            Aucun favori ne correspond à ce filtre.
          </div>
        ) : (
          <ul className="space-y-1.5">
            {visible.map((b) => {
              if (editingId === b.id) {
                return (
                  <li key={b.id} className="rounded-ui border border-accent/45 bg-surface p-3">
                    <div className="space-y-2">
                      <input
                        value={editDraft.title}
                        onChange={(e) => setEditDraft({ ...editDraft, title: e.target.value })}
                        aria-label="Titre"
                        className="field"
                      />
                      <input
                        value={editDraft.url}
                        onChange={(e) => setEditDraft({ ...editDraft, url: e.target.value })}
                        aria-label="Adresse"
                        spellCheck={false}
                        className="field field-mono"
                      />
                      <select
                        value={editDraft.folder}
                        onChange={(e) => setEditDraft({ ...editDraft, folder: e.target.value })}
                        aria-label="Dossier"
                        className="field"
                      >
                        {folders.map((f) => (
                          <option key={f} value={f}>
                            {f}
                          </option>
                        ))}
                      </select>
                      <Toggle
                        checked={editDraft.pinned}
                        onChange={(v) => setEditDraft({ ...editDraft, pinned: v })}
                        label="Épingler sur la page d'accueil"
                      />
                      <div className="flex justify-end gap-2 pt-1">
                        <Button variant="ghost" size="sm" onClick={() => setEditingId(null)}>
                          Annuler
                        </Button>
                        <Button variant="primary" size="sm" onClick={saveEdit}>
                          Enregistrer
                        </Button>
                      </div>
                    </div>
                  </li>
                );
              }
              return (
                <li
                  key={b.id}
                  className="group flex items-start gap-2 rounded-ui border border-line bg-surface p-2.5 transition-colors hover:border-muted/45"
                >
                  <button
                    type="button"
                    onClick={() => togglePin(b.id)}
                    aria-label={b.pinned ? `Désépingler ${b.title}` : `Épingler ${b.title}`}
                    title={b.pinned ? "Désépingler" : "Épingler sur l'accueil"}
                    className={`focus-ring mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-[5px] transition-colors hover:bg-raised ${
                      b.pinned ? "text-accent" : "text-muted/60 hover:text-ink"
                    }`}
                  >
                    {b.pinned ? <Pin size={13} strokeWidth={2} fill="currentColor" /> : <PinOff size={13} strokeWidth={1.9} />}
                  </button>
                  <div className="min-w-0 flex-1">
                    <button
                      type="button"
                      onClick={() => navigate(b.url)}
                      className="focus-ring block max-w-full truncate rounded-[4px] text-left text-[12.5px] font-medium leading-4 text-ink transition-colors hover:text-accent"
                    >
                      {b.title}
                    </button>
                    <div className="mt-0.5 truncate font-mono text-[10px] leading-4 text-muted">{hostOf(b.url)}</div>
                    <div className="mt-1.5 flex items-center gap-1.5">
                      <Badge tone="neutral">{b.folder}</Badge>
                      {b.pinned ? <Badge tone="accent">épinglé</Badge> : null}
                    </div>
                  </div>
                  <div className="flex shrink-0 items-center gap-0.5 opacity-70 transition-opacity group-hover:opacity-100">
                    <button
                      type="button"
                      onClick={() => navigate(b.url)}
                      aria-label={`Ouvrir ${b.title}`}
                      title="Ouvrir"
                      className="focus-ring flex h-6 w-6 items-center justify-center rounded-[5px] text-muted transition-colors hover:bg-raised hover:text-ink"
                    >
                      <ExternalLink size={12} strokeWidth={1.9} />
                    </button>
                    <button
                      type="button"
                      onClick={() => startEdit(b.id)}
                      aria-label={`Modifier ${b.title}`}
                      title="Modifier"
                      className="focus-ring flex h-6 w-6 items-center justify-center rounded-[5px] text-muted transition-colors hover:bg-raised hover:text-ink"
                    >
                      <Pencil size={12} strokeWidth={1.9} />
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        removeBookmark(b.id);
                        pushToast("Favori supprimé");
                      }}
                      aria-label={`Supprimer ${b.title}`}
                      title="Supprimer"
                      className="focus-ring flex h-6 w-6 items-center justify-center rounded-[5px] text-muted transition-colors hover:bg-danger-soft hover:text-danger"
                    >
                      <Trash2 size={12} strokeWidth={1.9} />
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </PanelFrame>
  );
}
