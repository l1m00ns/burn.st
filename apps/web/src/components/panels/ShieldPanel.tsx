"use client";

import { ShieldCheck, ShieldOff } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Card, CardHeader } from "@/components/ui/Card";
import { Toggle } from "@/components/ui/Toggle";
import { FILTER_LISTS, FILTER_STATS } from "@/lib/data";
import { formatNumber } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame, PanelNote } from "./PanelFrame";

function StatTile({ label, value, muted }: { label: string; value: number; muted?: boolean }) {
  return (
    <div className="rounded-ui border border-line bg-bg px-3 py-2.5">
      <div className="mono-label">{label}</div>
      <div className={`mt-1 font-mono text-[18px] leading-6 tabular-nums ${muted ? "text-muted" : "text-ink"}`}>
        {formatNumber(value)}
      </div>
    </div>
  );
}

export function ShieldPanel() {
  const shield = useBurnst((s) => s.settings.shield);
  const updateShield = useBurnst((s) => s.updateShield);
  const toggleFilterList = useBurnst((s) => s.toggleFilterList);

  return (
    <PanelFrame title="Bouclier" subtitle="Filtrage réseau et cosmétique local — moteur burnst-shield">
      <div className="space-y-3">
        <Card tone={shield.enabled ? "accent" : "neutral"}>
          <div className="flex items-start justify-between gap-3">
            <div className="flex items-start gap-2.5">
              {shield.enabled ? (
                <ShieldCheck size={17} className="mt-0.5 shrink-0 text-accent" strokeWidth={2.1} />
              ) : (
                <ShieldOff size={17} className="mt-0.5 shrink-0 text-muted" strokeWidth={2.1} />
              )}
              <div>
                <div className="flex items-center gap-2">
                  <span className="text-[13px] font-semibold leading-5 text-ink">Bouclier</span>
                  <Badge tone={shield.enabled ? "success" : "neutral"}>
                    {shield.enabled ? "Actif" : "En pause"}
                  </Badge>
                </div>
                <p className="mt-0.5 text-[11.5px] leading-4 text-muted">
                  Coupe les requêtes publicitaires et de suivi avant qu'elles ne partent.
                </p>
              </div>
            </div>
            <Toggle
              checked={shield.enabled}
              onChange={(v) => updateShield({ enabled: v })}
              label="Activer le bouclier"
              hideLabel
            />
          </div>

          <div className="mt-3.5 space-y-0 border-t border-line pt-1">
            {[
              {
                key: "network" as const,
                title: "Filtrage réseau",
                hint: "Règles ABP et listes hosts appliquées aux requêtes.",
              },
              {
                key: "cosmetic" as const,
                title: "Filtrage cosmétique",
                hint: "Masque les éléments publicitaires résiduels dans la page.",
              },
              {
                key: "stripTrackingParams" as const,
                title: "Paramètres de suivi",
                hint: "Retire utm_*, fbclid, gclid… des URL naviguées.",
              },
            ].map((row) => (
              <div key={row.key} className="flex items-start justify-between gap-3 border-b border-line/70 py-2.5 last:border-b-0">
                <div className="min-w-0">
                  <div className="text-[12.5px] font-medium leading-4 text-ink">{row.title}</div>
                  <p className="mt-0.5 text-[11px] leading-4 text-muted">{row.hint}</p>
                </div>
                <Toggle
                  checked={shield[row.key]}
                  onChange={(v) => updateShield({ [row.key]: v })}
                  label={row.title}
                  hideLabel
                  disabled={!shield.enabled}
                />
              </div>
            ))}
          </div>
        </Card>

        <Card>
          <CardHeader title="Listes de filtres" hint="Mesurées sur les listes embarquées — 31/12/2026." />
          <ul className="-mx-1">
            {FILTER_LISTS.map((list) => (
              <li
                key={list.id}
                className="flex items-start justify-between gap-3 rounded-[6px] px-1 py-2.5 transition-colors hover:bg-raised/60"
              >
                <div className="flex min-w-0 items-start gap-2.5">
                  <span
                    className="mt-0.5 flex h-4 w-4 shrink-0 items-center justify-center rounded-[3px] border border-line bg-bg font-mono text-[8px] uppercase text-muted"
                    aria-hidden="true"
                  >
                    {list.kind === "hosts" ? "H" : "A"}
                  </span>
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <span className="text-[12.5px] font-medium leading-4 text-ink">{list.name}</span>
                      <span className="font-mono text-[9.5px] text-muted/80">{list.license}</span>
                    </div>
                    <p className="mt-0.5 text-[11px] leading-4 text-muted">{list.role}</p>
                  </div>
                </div>
                <Toggle
                  checked={Boolean(shield.lists[list.id])}
                  onChange={() => toggleFilterList(list.id)}
                  label={`Activer ${list.name}`}
                  hideLabel
                  disabled={!shield.enabled}
                />
              </li>
            ))}
          </ul>
        </Card>

        <Card>
          <CardHeader title="Règles compilées" hint="Issues du moteur Rust, reprises telles quelles dans cette console." />
          <div className="grid grid-cols-2 gap-2">
            <StatTile label="Réseau" value={FILTER_STATS.network} />
            <StatTile label="Cosmétiques" value={FILTER_STATS.cosmetic} />
            <StatTile label="Exceptions" value={FILTER_STATS.exceptions} />
            <StatTile label="Hosts" value={FILTER_STATS.hosts} />
            <StatTile label="Non supportées" value={FILTER_STATS.unsupported} muted />
            <StatTile label="Badfilter" value={FILTER_STATS.badfilter} muted />
          </div>
        </Card>

        <PanelNote>
          Le filtrage réel s'applique dans Servoshell via le crate <span className="font-mono">burnst-shield</span>. Cette
          console reproduit les réglages et les compteurs, pas le blocage réseau lui-même.
        </PanelNote>
      </div>
    </PanelFrame>
  );
}
