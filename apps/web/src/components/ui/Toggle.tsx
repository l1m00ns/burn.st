"use client";

import type { ReactNode } from "react";

import { cn } from "@/lib/cn";

interface ToggleProps {
  checked: boolean;
  onChange: (value: boolean) => void;
  label: string;
  hideLabel?: boolean;
  disabled?: boolean;
}

export function Toggle({ checked, onChange, label, hideLabel = false, disabled = false }: ToggleProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={hideLabel ? label : undefined}
      title={label}
      disabled={disabled}
      onClick={() => onChange(!checked)}
      className={cn(
        "focus-ring inline-flex items-center gap-2.5 rounded-ui text-left disabled:cursor-not-allowed disabled:opacity-45",
        hideLabel ? "p-0" : "py-0.5",
      )}
    >
      <span
        className={cn(
          "relative inline-flex h-[18px] w-[32px] shrink-0 items-center rounded-full border transition-colors duration-150",
          checked ? "border-accent bg-accent" : "border-line bg-raised",
        )}
      >
        <span
          className={cn(
            "absolute top-1/2 block h-[12px] w-[12px] -translate-y-1/2 rounded-full transition-all duration-150",
            checked ? "left-[16px] bg-accent-ink" : "left-[2px] bg-muted",
          )}
        />
      </span>
      {!hideLabel ? <span className="text-[12.5px] leading-4 text-ink">{label}</span> : null}
    </button>
  );
}

export function SettingRow({
  title,
  hint,
  children,
  stacked = false,
}: {
  title: string;
  hint?: string;
  children: ReactNode;
  stacked?: boolean;
}) {
  return (
    <div
      className={cn(
        "flex gap-3 border-b border-line/70 py-2.5 last:border-b-0",
        stacked ? "flex-col" : "items-start justify-between",
      )}
    >
      <div className="min-w-0">
        <div className="text-[12.5px] font-medium leading-4 text-ink">{title}</div>
        {hint ? <p className="mt-0.5 text-[11px] leading-4 text-muted">{hint}</p> : null}
      </div>
      <div className={cn("shrink-0", stacked && "w-full")}>{children}</div>
    </div>
  );
}
