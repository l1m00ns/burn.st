"use client";

import { AlertTriangle, Check, Info, X } from "lucide-react";

import { cn } from "@/lib/cn";
import { useBurnst } from "@/store/useBurnst";

export function Toasts() {
  const toasts = useBurnst((s) => s.toasts);
  const dismiss = useBurnst((s) => s.dismissToast);

  if (toasts.length === 0) return null;

  return (
    <div className="pointer-events-none fixed bottom-9 left-1/2 z-[70] flex w-[min(92vw,380px)] -translate-x-1/2 flex-col gap-2 sm:left-4 sm:translate-x-0">
      {toasts.map((toast) => (
        <div
          key={toast.id}
          role="status"
          className="anim-toast pointer-events-auto flex items-center gap-2.5 rounded-ui border border-line bg-surface px-3 py-2.5 text-[12.5px] text-ink"
        >
          <span
            className={cn(
              "flex h-5 w-5 shrink-0 items-center justify-center rounded-[5px]",
              toast.tone === "success" && "bg-success-soft text-success",
              toast.tone === "danger" && "bg-danger-soft text-danger",
              toast.tone === "info" && "bg-raised text-accent",
            )}
          >
            {toast.tone === "success" ? (
              <Check size={12} strokeWidth={2.4} />
            ) : toast.tone === "danger" ? (
              <AlertTriangle size={12} strokeWidth={2.2} />
            ) : (
              <Info size={12} strokeWidth={2.2} />
            )}
          </span>
          <span className="min-w-0 flex-1 leading-4">{toast.message}</span>
          <button
            type="button"
            aria-label="Fermer la notification"
            onClick={() => dismiss(toast.id)}
            className="focus-ring flex h-5 w-5 shrink-0 items-center justify-center rounded-[4px] text-muted transition-colors hover:bg-raised hover:text-ink"
          >
            <X size={12} strokeWidth={2.2} />
          </button>
        </div>
      ))}
    </div>
  );
}
