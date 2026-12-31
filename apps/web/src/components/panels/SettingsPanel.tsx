"use client";

import { useState } from "react";
import { AlertTriangle, RotateCcw } from "lucide-react";

import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card, CardHeader } from "@/components/ui/Card";
import { Toggle } from "@/components/ui/Toggle";
import { APP_VERSION, ISSUE_STATS, NEWTAB_URL, SEARCH_ENGINES } from "@/lib/data";
import { formatNumber } from "@/lib/cn";
import type { SearchEngineId } from "@/lib/types";
import { useBurnst } from "@/store/useBurnst";

import { PanelNote } from "./PanelFrame";
import { PanelFrame } from "./PanelFrame";

export function SettingsPanel() {
  const settings = useBurnst((s) => s.settings);
  const setSearchEngine = useBurnst((s) => s.setSearchEngine);
  const setHomepage = useBurnst((s) => s.setHomepage);
  const setDoNotTrack = useBurnst((s) => s.setDoNotTrack);
  const setBlockThirdPartyCookies = useBurnst((s) => s.setBlockThirdPartyCookies);
  const resetAll = useBurnst((s) => s.resetAll);
  const pushToast = useBurnst((s) => s.pushToast);

  const [confirmReset, setConfirmReset] = useState(false);
  const [homepageDraft, setHomepageDraft] = useState(settings.homepage);

  return (
    <PanelFrame title="Réglages" subtitle="Recherche, accueil, vie privée et remise à zéro">
      <div className="space-y-3">
        <Card>
          <CardHeader title="Recherche et page d'accueil" />
          <div className="space-y-3">
            <div>
              <label htmlFor="engine-select" className="mono-label mb-1.5 block">
                Moteur de recherche
              </label>
              <select
                id="engine-select"
                value={settings.searchEngine}
                onChange={(e) => setSearchEngine(e.target.value as SearchEngineId)}
                className="field"
              >
                {SEARCH_ENGINES.map((e) => (
                  <option key={e.id} value={e.id}>
                    {e.label} (!{e.bang})
                  </option>
                ))}
              </select>
              <p className="mt-1.5 text-[11px] leading-4 text-muted">
                Les requêtes partent directement vers le moteur choisi. Burn.st n'ajoute aucun relais.
              </p>
            </div>

            <div className="border-t border-line pt-3">
              <label htmlFor="homepage-input" className="mono-label mb-1.5 block">
                Page d'accueil
              </label>
              <div className="flex gap-2">
                <input
                  id="homepage-input"
                  value={homepageDraft}
                  onChange={(e) => setHomepageDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") {
                      setHomepage(homepageDraft);
                      pushToast("Page d'accueil enregistrée", "success");
                    }
                  }}
                  placeholder={NEWTAB_URL}
                  spellCheck={false}
                  className="field field-mono min-w-0 flex-1"
                />
                <Button
                  variant="secondary"
                  size="sm"
                  className="h-[34px] shrink-0"
                  onClick={() => {
                    setHomepage(homepageDraft);
                    pushToast("Page d'accueil enregistrée", "success");
                  }}
                >
                  Définir
                </Button>
              </div>
              <button
                type="button"
                onClick={() => {
                  setHomepageDraft(NEWTAB_URL);
                  setHomepage(NEWTAB_URL);
                  pushToast("Page d'accueil réinitialisée");
                }}
                className="focus-ring mt-1.5 rounded-[4px] text-[11px] text-muted transition-colors hover:text-accent"
              >
                Revenir à la page « Nouvel onglet » →
              </button>
            </div>
          </div>
        </Card>

        <Card>
          <CardHeader title="Vie privée" />
          <div className="-mb-1">
            <div className="flex items-start justify-between gap-3 border-b border-line/70 py-2.5">
              <div className="min-w-0">
                <div className="text-[12.5px] font-medium leading-4 text-ink">En-tête Do Not Track</div>
                <p className="mt-0.5 text-[11px] leading-4 text-muted">
                  Demande polie aux sites de ne pas pister ; peu de sites la respectent.
                </p>
              </div>
              <Toggle checked={settings.doNotTrack} onChange={setDoNotTrack} label="Do Not Track" hideLabel />
            </div>
            <div className="flex items-start justify-between gap-3 py-2.5">
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <span className="text-[12.5px] font-medium leading-4 text-ink">Bloquer les cookies tiers</span>
                  <Badge tone="neutral">prévu</Badge>
                </div>
                <p className="mt-0.5 text-[11px] leading-4 text-muted">
                  Réglage conservé pour le moteur ; le blocage effectif dépend de Servo et n'est pas implémenté ici.
                </p>
              </div>
              <Toggle
                checked={settings.blockThirdPartyCookies}
                onChange={setBlockThirdPartyCookies}
                label="Bloquer les cookies tiers"
                hideLabel
              />
            </div>
          </div>
        </Card>

        <Card>
          <CardHeader title="Données de cette console" hint="Onglets, favoris, note et réglages vivent dans le stockage local de ce navigateur." />
          {confirmReset ? (
            <div className="rounded-ui border border-danger/35 bg-danger-soft p-3">
              <div className="flex items-start gap-2 text-[12px] leading-4 text-danger">
                <AlertTriangle size={14} className="mt-0.5 shrink-0" strokeWidth={2.1} />
                <span>Tout sera effacé : onglets, favoris, note et réglages. Action définitive.</span>
              </div>
              <div className="mt-3 flex justify-end gap-2">
                <Button variant="ghost" size="sm" onClick={() => setConfirmReset(false)}>
                  Annuler
                </Button>
                <Button
                  variant="danger"
                  size="sm"
                  onClick={() => {
                    resetAll();
                    setConfirmReset(false);
                    setHomepageDraft(NEWTAB_URL);
                    pushToast("Console réinitialisée");
                  }}
                >
                  <RotateCcw size={12} strokeWidth={2.1} />
                  Confirmer l'effacement
                </Button>
              </div>
            </div>
          ) : (
            <Button variant="danger" size="sm" onClick={() => setConfirmReset(true)}>
              <RotateCcw size={12} strokeWidth={2.1} />
              Réinitialiser la console
            </Button>
          )}
        </Card>

        <Card>
          <CardHeader title="À propos" right={<Badge tone="warning">expérimental</Badge>} />
          <dl className="space-y-2 text-[11.5px] leading-4">
            {[
              ["Version Burn.st", APP_VERSION],
              ["Moteur", "Servo (Rust) — fork local"],
              ["Interface web", "Next.js · React · Zustand · Tailwind CSS"],
              ["Licence", "MPL-2.0"],
              ["Télémétrie", "aucune"],
              ["Stockage", "localStorage de ce navigateur uniquement"],
            ].map(([k, v]) => (
              <div key={k} className="flex items-baseline justify-between gap-3 border-b border-line/60 pb-2 last:border-b-0 last:pb-0">
                <dt className="text-muted">{k}</dt>
                <dd className="text-right font-mono text-[10.5px] text-ink">{v}</dd>
              </div>
            ))}
          </dl>
        </Card>

        <Card>
          <CardHeader title="Suivi du dépôt Servo" hint="Export local des issues du fork, pour information." />
          <div className="grid grid-cols-2 gap-2">
            {[
              ["Issues exportées", ISSUE_STATS.total],
              ["Ouvertes", ISSUE_STATS.open],
              ["Fermées", ISSUE_STATS.closed],
              ["Good first (ouvertes)", ISSUE_STATS.goodFirstOpen],
            ].map(([label, value]) => (
              <div key={String(label)} className="rounded-ui border border-line bg-bg px-3 py-2">
                <div className="mono-label">{label}</div>
                <div className="mt-0.5 font-mono text-[16px] tabular-nums text-ink">{formatNumber(Number(value))}</div>
              </div>
            ))}
          </div>
          <p className="mt-2.5 text-[10.5px] leading-4 text-muted">
            Export du {ISSUE_STATS.exportedAt}. Consulter <span className="font-mono">SERVO-ISSUES.md</span> pour le
            détail et les limites.
          </p>
        </Card>

        <PanelNote tone="warning">
          Burn.st est une démonstration expérimentale. Cette console web ne charge aucune page réelle, ne route aucun
          trafic et ne remplace pas le navigateur de bureau.
        </PanelNote>
      </div>
    </PanelFrame>
  );
}
