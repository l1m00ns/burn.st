"use client";

import type { ReactNode } from "react";
import { X } from "lucide-react";

import { useBurnst } from "@/store/useBurnst";

export function PanelFrame({
  title,
  subtitle,
  children,
}: {
  title: string;
  subtitle?: string;
  children: ReactNode;
}) {
  const close = useBurnst((s) => s.setActivePanel);

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex shrink-0 items-start justify-between gap-3 border-b border-line px-4 py-3.5">
        <div className="min-w-0">
          <h2 className="text-[15px] font-semibold leading-5 tracking-[-0.01em] text-ink">{title}</h2>
          {subtitle ? <p className="mt-0.5 text-[11.5px] leading-4 text-muted">{subtitle}</p> : null}
        </div>
        <button
          type="button"
          aria-label="Fermer le panneau"
          onClick={() => close(null)}
          className="focus-ring -mr-1 flex h-7 w-7 shrink-0 items-center justify-center rounded-[6px] text-muted transition-colors hover:bg-raised hover:text-ink"
        >
          <X size={14} strokeWidth={2.2} />
        </button>
      </div>
      <div className="scroll-thin min-h-0 flex-1 overflow-y-auto px-4 py-4">{children}</div>
    </div>
  );
}

export function PanelNote({ children, tone = "neutral" }: { children: ReactNode; tone?: "neutral" | "warning" }) {
  return (
    <p
      className={
        tone === "warning"
          ? "rounded-ui border border-warning/30 bg-warning-soft px-3 py-2.5 text-[11.5px] leading-4 text-warning"
          : "rounded-ui border border-line bg-bg px-3 py-2.5 text-[11.5px] leading-4 text-muted"
      }
    >
      {children}
    </p>
  );
}
