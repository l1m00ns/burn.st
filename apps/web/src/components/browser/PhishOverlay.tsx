"use client";

import { useEffect } from "react";
import { ArrowLeft, ShieldAlert, ShieldCheck, SlidersHorizontal } from "lucide-react";

import { riskLabel } from "@/lib/phishing";
import { cn } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

import { BrandTile } from "./Brand";
import { Badge } from "../ui/Badge";
import { Button } from "../ui/Button";

export function PhishOverlay() {
  const pending = useBurnst((s) => s.pending);
  const action = useBurnst((s) => s.settings.security.phishingAction);
  const cancelPending = useBurnst((s) => s.cancelPending);
  const confirmPending = useBurnst((s) => s.confirmPending);
  const openSecurity = useBurnst((s) => s.openSecurityFromPending);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        cancelPending();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [cancelPending]);

  if (!pending) return null;

  const { report, url } = pending;
  const dangerous = report.level === "dangerous";

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="phish-title"
      className="anim-fade absolute inset-0 z-20 flex overflow-y-auto bg-bg p-4 sm:p-6"
    >
      <div className="m-auto w-full max-w-[640px]">
        <div className="mb-4 flex items-center justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <BrandTile size={22} />
            <span className="text-[12.5px] font-medium text-ink">Bouclier anti-hameçonnage</span>
          </div>
          <Badge tone="neutral">Analyse locale · 0 requête</Badge>
        </div>

        <div
          className={cn(
            "overflow-hidden rounded-ui border border-line bg-surface",
            "relative before:absolute before:inset-y-0 before:left-0 before:z-10 before:w-[3px]",
            dangerous ? "before:bg-danger" : "before:bg-warning",
          )}
        >
          <div className="p-5 pl-6 sm:p-6 sm:pl-7">
            <div className="flex flex-col-reverse gap-4 sm:flex-row sm:items-start sm:justify-between">
              <div className="min-w-0">
                <div
                  className={cn(
                    "mb-2 flex items-center gap-2 font-mono text-[10px] uppercase tracking-[0.09em]",
                    dangerous ? "text-danger" : "text-warning",
                  )}
                >
                  <ShieldAlert size={13} strokeWidth={2.2} />
                  Navigation retenue
                </div>
                <h2
                  id="phish-title"
                  className="break-all text-[20px] font-semibold leading-7 tracking-[-0.01em] text-ink"
                >
                  {report.host || report.url}
                </h2>
                <div className="mt-3 flex items-start gap-2 rounded-ui border border-line bg-bg px-2.5 py-2">
                  <ShieldCheck size={13} className="mt-0.5 shrink-0 text-muted" strokeWidth={1.9} />
                  <code className="min-w-0 break-all font-mono text-[11px] leading-4 text-muted">{url}</code>
                </div>
              </div>

              <div className="flex shrink-0 items-center gap-4 sm:flex-col sm:items-end sm:gap-1.5">
                <div className="flex items-baseline gap-1">
                  <span
                    className={cn(
                      "font-mono text-[40px] font-medium leading-none tabular-nums tracking-[-0.03em]",
                      dangerous ? "text-danger" : "text-warning",
                    )}
                  >
                    {report.score}
                  </span>
                  <span className="font-mono text-[12px] text-muted">/100</span>
                </div>
                <Badge tone={dangerous ? "danger" : "warning"}>{riskLabel(report.level)}</Badge>
              </div>
            </div>
          </div>

          <div className="border-t border-line px-5 py-4 pl-6 sm:px-6 sm:pl-7">
            <div className="mono-label mb-2.5">
              Signaux détectés ({report.reasons.length})
            </div>
            <ul className="divide-y divide-line/60">
              {report.reasons.map((reason) => (
                <li key={reason.code} className="flex items-start gap-3 py-2 first:pt-0 last:pb-0">
                  <span
                    className={cn(
                      "mt-px w-9 shrink-0 rounded-[4px] border px-1 py-0.5 text-center font-mono text-[10px] leading-4 tabular-nums",
                      reason.weight >= 45
                        ? "border-danger/35 bg-danger-soft text-danger"
                        : reason.weight >= 12
                          ? "border-warning/35 bg-warning-soft text-warning"
                          : "border-line bg-raised text-muted",
                    )}
                  >
                    +{reason.weight}
                  </span>
                  <span className="min-w-0 flex-1 text-[12.5px] leading-[18px] text-ink/90">{reason.message}</span>
                  <code className="mt-px hidden shrink-0 font-mono text-[10px] leading-[18px] text-muted/80 sm:block">
                    {reason.code}
                  </code>
                </li>
              ))}
            </ul>
          </div>

          <div className="flex flex-col gap-3 border-t border-line bg-bg/40 px-5 py-4 pl-6 sm:flex-row sm:items-center sm:justify-between sm:px-6 sm:pl-7">
            <p className="max-w-[300px] text-[11px] leading-4 text-muted">
              {action === "warn"
                ? "La page précédente reste affichée. Si vous continuez, ne saisissez aucun identifiant sur ce site."
                : "Mode bloquer : la navigation vers ce site n'est pas proposée. Vous pouvez ouvrir le panneau Sécurité pour ajuster la protection."}
            </p>
            <div className="flex shrink-0 flex-wrap items-center gap-2">
              {action === "warn" ? (
                <Button
                  variant="outline"
                  size="sm"
                  onClick={confirmPending}
                  className={cn(
                    "h-8",
                    dangerous && "border-danger/35 text-danger hover:bg-danger-soft",
                  )}
                >
                  Continuer quand même
                </Button>
              ) : (
                <Button variant="secondary" size="sm" onClick={openSecurity} className="h-8">
                  <SlidersHorizontal size={13} strokeWidth={2} />
                  Panneau Sécurité
                </Button>
              )}
              <Button variant="primary" size="sm" onClick={cancelPending} className="h-8" autoFocus>
                <ArrowLeft size={13} strokeWidth={2.2} />
                Retour en sécurité
              </Button>
            </div>
          </div>
        </div>

        <p className="mt-3 text-center font-mono text-[10px] text-muted/80">
          Échap — revenir en sécurité · heuristiques locales, aucun appel réseau
        </p>
      </div>
    </div>
  );
}
