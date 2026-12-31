"use client";

import { Network, Orbit, Play, Shuffle, Square } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card, CardHeader } from "@/components/ui/Card";
import { Toggle } from "@/components/ui/Toggle";
import { cn } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame, PanelNote } from "./PanelFrame";

const STEPS = [
  { label: "Connexion au démon Tor local", detail: "SOCKS 127.0.0.1:9050 · contrôle 9051" },
  { label: "Circuit d'introduction", detail: "Sélection des nœuds d'entrée" },
  { label: "Relais intermédiaire", detail: "Chiffrement en couches" },
  { label: "Nœud de sortie", detail: "Circuit prêt" },
];

export function TorPanel() {
  const status = useBurnst((s) => s.torStatus);
  const step = useBurnst((s) => s.torStep);
  const circuit = useBurnst((s) => s.torCircuit);
  const tor = useBurnst((s) => s.settings.tor);
  const updateTor = useBurnst((s) => s.updateTor);
  const connectTor = useBurnst((s) => s.connectTor);
  const disconnectTor = useBurnst((s) => s.disconnectTor);
  const newTorIdentity = useBurnst((s) => s.newTorIdentity);

  const connected = status === "connected";
  const connecting = status === "connecting";

  return (
    <PanelFrame title="Tor" subtitle="Connexion en un clic — burnst-net (orchestration du démon Tor)">
      <div className="space-y-3">
        <Card tone={connected ? "success" : connecting ? "warning" : "neutral"}>
          <div className="flex items-start justify-between gap-3">
            <div className="flex items-start gap-2.5">
              <span
                className={cn(
                  "mt-1 h-2.5 w-2.5 shrink-0 rounded-full",
                  connected ? "bg-success" : connecting ? "bg-warning anim-blink" : "bg-muted/50",
                )}
                aria-hidden="true"
              />
              <div>
                <div className="flex items-center gap-2">
                  <span className="text-[13px] font-semibold leading-5 text-ink">
                    {connected ? "Tor connecté" : connecting ? "Établissement du circuit…" : "Tor arrêté"}
                  </span>
                  <Badge tone={connected ? "success" : connecting ? "warning" : "neutral"}>
                    {connected ? "En ligne" : connecting ? "Connexion" : "Hors ligne"}
                  </Badge>
                </div>
                <p className="mt-0.5 text-[11.5px] leading-4 text-muted">
                  {connected
                    ? "Le trafic de la console est symboliquement routé via ce circuit de démonstration."
                    : "Aucun trafic n'est routé tant que le circuit n'est pas établi."}
                </p>
              </div>
            </div>

            <div className="flex shrink-0 flex-col items-end gap-1">
              {connected ? (
                <span className="rounded-[5px] border border-line bg-bg px-2 py-1 font-mono text-[11px] tracking-[0.08em] text-ink">
                  {circuit}
                </span>
              ) : null}
              <span className="font-mono text-[9.5px] text-muted">démonstration</span>
            </div>
          </div>

          <ol className="mt-3.5 space-y-0 border-t border-line pt-1">
            {STEPS.map((s, i) => {
              const done = connected || (connecting && i < step);
              const active = status === "connecting" && i === step;
              return (
                <li key={s.label} className="flex items-center gap-3 py-2">
                  <span
                    className={cn(
                      "flex h-5 w-5 shrink-0 items-center justify-center rounded-full border font-mono text-[9px] tabular-nums",
                      done
                        ? "border-success/50 bg-success-soft text-success"
                        : active
                          ? "border-warning/50 bg-warning-soft text-warning"
                          : "border-line bg-bg text-muted",
                    )}
                  >
                    {i + 1}
                  </span>
                  <div className="min-w-0 flex-1">
                    <div className={cn("text-[12px] leading-4", done || active ? "text-ink" : "text-muted")}>
                      {s.label}
                    </div>
                    <div className="font-mono text-[10px] leading-4 text-muted/80">{s.detail}</div>
                  </div>
                </li>
              );
            })}
          </ol>

          <div className="mt-3 flex flex-wrap gap-2">
            {connected ? (
              <>
                <Button variant="primary" size="sm" onClick={newTorIdentity}>
                  <Shuffle size={13} strokeWidth={2.1} />
                  Nouvelle identité
                </Button>
                <Button variant="secondary" size="sm" onClick={disconnectTor}>
                  <Square size={12} strokeWidth={2.2} />
                  Déconnecter
                </Button>
              </>
            ) : (
              <Button variant="primary" size="sm" onClick={connectTor} disabled={connecting}>
                {connecting ? <Orbit size={13} className="animate-spin" /> : <Play size={13} strokeWidth={2.2} />}
                {connecting ? "Connexion…" : "Se connecter à Tor"}
              </Button>
            )}
          </div>
        </Card>

        <Card>
          <CardHeader
            title="Démon local"
            hint="Paramètres transmis au contrôleur Tor dans l'application de bureau."
            right={<Network size={14} className="text-muted" />}
          />
          <div className="space-y-2.5">
            <div>
              <label htmlFor="tor-host" className="mono-label mb-1.5 block">
                Hôte du démon
              </label>
              <input
                id="tor-host"
                value={tor.host}
                onChange={(e) => updateTor({ host: e.target.value })}
                spellCheck={false}
                className="field field-mono"
              />
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              <div>
                <label htmlFor="tor-socks" className="mono-label mb-1.5 block">
                  Port SOCKS
                </label>
                <input
                  id="tor-socks"
                  type="number"
                  min={1}
                  max={65535}
                  value={tor.socksPort}
                  onChange={(e) => {
                    const n = Number(e.target.value);
                    if (Number.isFinite(n)) updateTor({ socksPort: Math.min(65535, Math.max(1, Math.round(n))) });
                  }}
                  className="field field-mono"
                />
              </div>
              <div>
                <label htmlFor="tor-control" className="mono-label mb-1.5 block">
                  Port de contrôle
                </label>
                <input
                  id="tor-control"
                  type="number"
                  min={1}
                  max={65535}
                  value={tor.controlPort}
                  onChange={(e) => {
                    const n = Number(e.target.value);
                    if (Number.isFinite(n)) updateTor({ controlPort: Math.min(65535, Math.max(1, Math.round(n))) });
                  }}
                  className="field field-mono"
                />
              </div>
            </div>
            <div className="flex items-start justify-between gap-3 border-t border-line pt-3">
              <div>
                <div className="text-[12.5px] font-medium leading-4 text-ink">Lancer le démon avec Burn.st</div>
                <p className="mt-0.5 text-[11px] leading-4 text-muted">
                  Démarre un processus tor local si aucun démon n'écoute déjà.
                </p>
              </div>
              <Toggle
                checked={tor.launchDaemon}
                onChange={(v) => updateTor({ launchDaemon: v })}
                label="Lancer le démon avec Burn.st"
                hideLabel
              />
            </div>
          </div>
        </Card>

        <PanelNote tone="warning">
          Hors ligne, aucun port n'est réellement contacté : la console simule le déroulé de l'orchestration. Le
          routage réel du moteur Servo via SOCKS reste à câbler dans <span className="font-mono">burnst-net</span>.
        </PanelNote>
      </div>
    </PanelFrame>
  );
}
