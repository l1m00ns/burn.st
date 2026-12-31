"use client";

import { Check, Pipette } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Card, CardHeader } from "@/components/ui/Card";
import { Segmented } from "@/components/ui/Segmented";
import { ACCENT_PRESETS, THEMES, accentInk, isValidHex } from "@/lib/data";
import { cn } from "@/lib/cn";
import type { Density } from "@/lib/types";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame } from "./PanelFrame";

export function AppearancePanel() {
  const settings = useBurnst((s) => s.settings);
  const setTheme = useBurnst((s) => s.setTheme);
  const setAccent = useBurnst((s) => s.setAccent);
  const setRadius = useBurnst((s) => s.setRadius);
  const setDensity = useBurnst((s) => s.setDensity);

  return (
    <PanelFrame title="Apparence" subtitle="Thèmes, accent et densité — miroir de burnst-core::theme">
      <div className="space-y-3">
        <Card>
          <CardHeader title="Thème" hint="Cinq palettes complètes, reprises du moteur Rust." />
          <div className="grid grid-cols-1 gap-1.5">
            {THEMES.map((t) => {
              const active = settings.theme === t.id;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setTheme(t.id)}
                  className={cn(
                    "focus-ring flex items-center gap-3 rounded-ui border px-2.5 py-2 text-left transition-colors",
                    active ? "border-accent/55 bg-accent-soft" : "border-line bg-bg hover:border-muted/50",
                  )}
                >
                  <span
                    className="flex h-9 w-12 shrink-0 items-center gap-0.5 overflow-hidden rounded-[6px] border p-1"
                    style={{ background: t.vars["--bg"], borderColor: t.vars["--line"] }}
                    aria-hidden="true"
                  >
                    <span className="h-full w-1/3 rounded-[3px]" style={{ background: t.vars["--surface"] }} />
                    <span className="h-full w-1/3 rounded-[3px]" style={{ background: t.vars["--raised"] }} />
                    <span
                      className="h-full w-1/3 rounded-[3px]"
                      style={{ background: t.id === "midnight" ? "#ff6b35" : t.id === "paper" ? "#d64b2a" : t.id === "nord" ? "#88c0d0" : t.id === "moss" ? "#9ccf4a" : "#ff6b35" }}
                    />
                  </span>
                  <span className="min-w-0 flex-1">
                    <span className="flex items-center gap-1.5">
                      <span className="text-[12.5px] font-medium leading-4 text-ink">{t.label}</span>
                      {t.id === "midnight" ? <Badge tone="neutral">défaut</Badge> : null}
                    </span>
                    <span className="mt-0.5 block truncate text-[11px] leading-4 text-muted">{t.hint}</span>
                  </span>
                  {active ? (
                    <span className="flex h-5 w-5 shrink-0 items-center justify-center rounded-full bg-accent text-accent-ink">
                      <Check size={12} strokeWidth={2.6} />
                    </span>
                  ) : null}
                </button>
              );
            })}
          </div>
        </Card>

        <Card>
          <CardHeader title="Couleur d'accent" hint="Appliquée aux boutons, liens et états actifs." />
          <div className="grid grid-cols-3 gap-2">
            {ACCENT_PRESETS.map((p) => {
              const active = settings.accent.toLowerCase() === p.hex.toLowerCase();
              return (
                <button
                  key={p.hex}
                  type="button"
                  onClick={() => setAccent(p.hex)}
                  aria-label={`Accent ${p.name}`}
                  className={cn(
                    "focus-ring flex items-center gap-2 rounded-ui border px-2 py-2 text-left transition-colors",
                    active ? "border-accent/55 bg-accent-soft" : "border-line bg-bg hover:border-muted/50",
                  )}
                >
                  <span
                    className="h-4 w-4 shrink-0 rounded-full border border-black/10"
                    style={{ background: p.hex }}
                    aria-hidden="true"
                  />
                  <span className="min-w-0 truncate text-[11.5px] text-ink">{p.name}</span>
                </button>
              );
            })}
          </div>

          <div className="mt-3 flex items-center gap-2 border-t border-line pt-3">
            <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-ui border border-line" style={{ background: settings.accent, color: accentInk(settings.accent) }}>
              <Pipette size={15} strokeWidth={2} />
            </span>
            <div className="min-w-0 flex-1">
              <label htmlFor="accent-hex" className="mono-label mb-1 block">
                Hexadécimal personnalisé
              </label>
              <input
                id="accent-hex"
                key={settings.accent}
                defaultValue={settings.accent}
                spellCheck={false}
                maxLength={7}
                onBlur={(e) => {
                  if (isValidHex(e.target.value)) setAccent(e.target.value);
                  else e.target.value = settings.accent;
                }}
                onKeyDown={(e) => {
                  if (e.key === "Enter") e.currentTarget.blur();
                }}
                className="field field-mono h-8 py-1"
              />
            </div>
            <input
              type="color"
              value={settings.accent}
              onChange={(e) => setAccent(e.target.value)}
              aria-label="Sélecteur de couleur"
              className="h-9 w-9 shrink-0 cursor-pointer rounded-ui border border-line bg-bg p-1"
            />
          </div>
        </Card>

        <Card>
          <CardHeader title="Géométrie et densité" />
          <div className="flex items-center justify-between text-[11.5px]">
            <label htmlFor="radius-range" className="text-muted">
              Arrondi des panneaux
            </label>
            <span className="font-mono text-[11px] tabular-nums text-ink">{settings.radius} px</span>
          </div>
          <input
            id="radius-range"
            type="range"
            min={4}
            max={16}
            value={settings.radius}
            onChange={(e) => setRadius(Number(e.target.value))}
            className="mt-2 w-full accent-[var(--accent)]"
          />
          <div className="mt-3">
            <div className="mono-label mb-1.5">Densité de l'interface</div>
            <Segmented<Density>
              options={[
                { value: "confortable", label: "Confortable" },
                { value: "compact", label: "Compacte" },
              ]}
              value={settings.density}
              onChange={setDensity}
              ariaLabel="Densité"
              size="sm"
            />
          </div>
        </Card>
      </div>
    </PanelFrame>
  );
}
