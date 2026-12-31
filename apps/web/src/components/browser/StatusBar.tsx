"use client";

import { APP_VERSION } from "@/lib/data";
import { cn } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

export function StatusBar() {
  const torStatus = useBurnst((s) => s.torStatus);

  const torLabel =
    torStatus === "connected" ? "Tor connecté (démo)" : torStatus === "connecting" ? "Tor : connexion…" : "Tor arrêté";
  const torColor =
    torStatus === "connected" ? "bg-success" : torStatus === "connecting" ? "bg-warning anim-blink" : "bg-muted/60";

  return (
    <footer className="flex h-[26px] shrink-0 items-center justify-between gap-3 border-t border-line bg-bg px-3 font-mono text-[10px] leading-none text-muted">
      <div className="flex min-w-0 items-center gap-2">
        <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-accent" aria-hidden="true" />
        <span className="shrink-0 uppercase tracking-[0.08em] text-ink/80">Expérimental</span>
        <span className="hidden truncate sm:inline text-muted/80">
          · console web de démonstration — le rendu réel tourne dans Servoshell
        </span>
      </div>
      <div className="flex shrink-0 items-center gap-3">
        <span className="hidden items-center gap-1.5 md:flex">
          <span className={cn("h-1.5 w-1.5 rounded-full", torColor)} aria-hidden="true" />
          {torLabel}
        </span>
        <span className="hidden text-muted/70 lg:inline">Servo · Burn.st {APP_VERSION}</span>
        <span className="lg:hidden">v{APP_VERSION}</span>
      </div>
    </footer>
  );
}
