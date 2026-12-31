import type { HTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/cn";

interface CardProps extends HTMLAttributes<HTMLDivElement> {
  tone?: "neutral" | "accent" | "danger" | "warning" | "success";
  padded?: boolean;
}

const toneRule: Record<string, string> = {
  neutral: "",
  accent: "before:bg-accent",
  danger: "before:bg-danger",
  warning: "before:bg-warning",
  success: "before:bg-success",
};

export function Card({ tone = "neutral", padded = true, className, children, ...rest }: CardProps) {
  return (
    <div
      className={cn(
        "relative rounded-ui border border-line bg-surface",
        tone !== "neutral" && "overflow-hidden before:absolute before:inset-y-0 before:left-0 before:w-[2px]",
        toneRule[tone],
        padded && "p-3.5",
        className,
      )}
      {...rest}
    >
      {children}
    </div>
  );
}

export function CardHeader({
  title,
  hint,
  right,
}: {
  title: string;
  hint?: string;
  right?: ReactNode;
}) {
  return (
    <div className="mb-3 flex items-start justify-between gap-3">
      <div className="min-w-0">
        <h3 className="text-[13px] font-semibold leading-5 text-ink">{title}</h3>
        {hint ? <p className="mt-0.5 text-[11.5px] leading-4 text-muted">{hint}</p> : null}
      </div>
      {right ? <div className="shrink-0">{right}</div> : null}
    </div>
  );
}
