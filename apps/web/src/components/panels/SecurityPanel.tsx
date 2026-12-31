"use client";

import { useState } from "react";

import { analyzeUrl, riskLabel } from "@/lib/phishing";
import { Badge } from "@/components/ui/Badge";
import { Button } from "@/components/ui/Button";
import { Card, CardHeader } from "@/components/ui/Card";
import { Segmented } from "@/components/ui/Segmented";
import { Toggle } from "@/components/ui/Toggle";
import { useBurnst } from "@/store/useBurnst";

import { PanelFrame, PanelNote } from "./PanelFrame";

function RiskTester() {
  const [value, setValue] = useState("");
  const [submitted, setSubmitted] = useState<string | null>(null);
  const report = submitted ? analyzeUrl(submitted) : null;

  return (
    <Card>
      <CardHeader
        title="Tester une adresse"
        hint="Heuristiques locales, déterministes et hors ligne — aucun appel réseau."
      />
      <form
        className="flex gap-2"
        onSubmit={(e) => {
          e.preventDefault();
          setSubmitted(value.trim());
        }}
      >
        <input
          value={value}
          onChange={(e) => setValue(e.target.value)}
          placeholder="https://exemple.com/connexion"
          aria-label="Adresse à analyser"
          spellCheck={false}
          className="field field-mono min-w-0 flex-1"
        />
        <Button type="submit" variant="secondary" size="sm" className="h-[34px] shrink-0" disabled={!value.trim()}>
          Analyser
        </Button>
      </form>

      {report ? (
        <div className="mt-3 rounded-ui border border-line bg-bg p-3">
          <div className="flex items-center justify-between gap-3">
            <span className="truncate font-mono text-[11px] text-muted">{report.host || report.url}</span>
            <div className="flex shrink-0 items-center gap-2">
              <Badge
                tone={report.level === "dangerous" ? "danger" : report.level === "suspicious" ? "warning" : "success"}
              >
                {report.level === "dangerous" ? "Dangereux" : report.level === "suspicious" ? "Suspect" : "Sûr"}
              </Badge>
              <span className="font-mono text-[12px] tabular-nums text-ink">{report.score}/100</span>
            </div>
          </div>
          <p className="mt-2 text-[11.5px] leading-4 text-muted">
            {report.reasons.length === 0
              ? "Aucun signal d'hameçonnage détecté."
              : `${report.reasons.length} signal${report.reasons.length > 1 ? "aux" : ""} : ${riskLabel(report.level).toLowerCase()}.`}
          </p>
          {report.reasons.length > 0 ? (
            <ul className="mt-2 space-y-1.5 border-t border-line pt-2">
              {report.reasons.map((r) => (
                <li key={r.code} className="flex items-start gap-2 text-[11.5px] leading-4 text-muted">
                  <span className="mt-px shrink-0 font-mono text-[10px] text-warning">+{r.weight}</span>
                  <span className="min-w-0 flex-1">{r.message}</span>
                </li>
              ))}
            </ul>
          ) : null}
        </div>
      ) : null}
    </Card>
  );
}

export function SecurityPanel() {
  const security = useBurnst((s) => s.settings.security);
  const updateSecurity = useBurnst((s) => s.updateSecurity);

  return (
    <PanelFrame title="Sécurité" subtitle="Anti-hameçonnage, téléchargements et garde-fous — burnst-guard">
      <div className="space-y-3">
        <Card tone={security.phishing ? "accent" : "neutral"}>
          <div className="flex items-start justify-between gap-3">
            <div className="min-w-0">
              <span className="text-[13px] font-semibold leading-5 text-ink">Bouclier anti-hameçonnage</span>
              <p className="mt-0.5 text-[11.5px] leading-4 text-muted">
                Analyse chaque adresse avant navigation : marques usurpées, typosquat, homoglyphes, TLD risqués.
              </p>
            </div>
            <Toggle
              checked={security.phishing}
              onChange={(v) => updateSecurity({ phishing: v })}
              label="Activer l'anti-hameçonnage"
              hideLabel
            />
          </div>

          <div className="mt-3 border-t border-line pt-3">
            <div className="mono-label mb-2">Comportement sur un site signalé</div>
            <Segmented
              options={[
                { value: "warn", label: "Avertir" },
                { value: "block", label: "Bloquer" },
              ]}
              value={security.phishingAction}
              onChange={(v) => updateSecurity({ phishingAction: v })}
              ariaLabel="Comportement anti-hameçonnage"
              size="sm"
            />
            <p className="mt-2 text-[11px] leading-4 text-muted">
              {security.phishingAction === "warn"
                ? "Avertir : une page d'alerte remplace la navigation ; « Continuer quand même » reste possible."
                : "Bloquer : la navigation est refusée et renvoie vers ce panneau."}
            </p>
          </div>
        </Card>

        <Card>
          <CardHeader title="Téléchargements" hint="Analyse à chaque fichier reçu avant ouverture." />
          <div className="-mb-1">
            {[
              {
                key: "downloads" as const,
                title: "Analyse des téléchargements",
                hint: "Type réel d'après les octets d'en-tête, extension double, exécutables déguisés, scripts.",
              },
              {
                key: "quarantine" as const,
                title: "Quarantaine",
                hint: "Fichier suspect déplacé dans un dossier isolé, non exécutable d'un clic.",
              },
              {
                key: "defenderBridge" as const,
                title: "Pont Microsoft Defender",
                hint: "Signal optionnel via l'antivirus Windows ; sinon, heuristiques locales uniquement.",
              },
              {
                key: "warnOnInsecureForms" as const,
                title: "Formulaires en HTTP",
                hint: "Avertit en démonstration si une page non chiffrée demande un mot de passe.",
              },
            ].map((row) => (
              <div
                key={row.key}
                className="flex items-start justify-between gap-3 border-b border-line/70 py-2.5 last:border-b-0"
              >
                <div className="min-w-0">
                  <div className="text-[12.5px] font-medium leading-4 text-ink">{row.title}</div>
                  <p className="mt-0.5 text-[11px] leading-4 text-muted">{row.hint}</p>
                </div>
                <Toggle
                  checked={security[row.key]}
                  onChange={(v) => updateSecurity({ [row.key]: v })}
                  label={row.title}
                  hideLabel
                />
              </div>
            ))}
          </div>
        </Card>

        <RiskTester />

        <Card>
          <CardHeader title="Ce qui n'est pas prétendu" />
          <ul className="space-y-2 text-[11.5px] leading-4 text-muted">
            {[
              "Pas de protection réelle contre un keylogger noyau ou un RAT déjà installé sur la machine : le coffre réduit la surface d'exposition, il n'isole pas le système.",
              "La liste de blocage provient de heuristiques locales et de listes publiques ; ce n'est pas un service de réputation en ligne.",
              "Dans Servoshell, la garde couvre les navigations lancées par l'interface, pas encore les clics internes aux pages.",
            ].map((line) => (
              <li key={line} className="flex gap-2">
                <span className="mt-[7px] h-1 w-1 shrink-0 rounded-full bg-muted" aria-hidden="true" />
                <span>{line}</span>
              </li>
            ))}
          </ul>
        </Card>

        <PanelNote tone="warning">
          Sécurité expérimentale. Ne remplacez pas votre navigateur principal ni votre gestionnaire de mots de passe
          pour des comptes critiques.
        </PanelNote>
      </div>
    </PanelFrame>
  );
}

