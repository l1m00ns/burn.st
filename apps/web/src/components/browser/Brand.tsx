import { cn } from "@/lib/cn";

export function BrandTile({ size = 24, className }: { size?: number; className?: string }) {
  return (
    <img
      src="/burnst.svg"
      alt="Burn.st"
      width={size}
      height={size}
      className={cn("shrink-0 select-none rounded-[6px]", className)}
      style={{ width: size, height: size }}
      draggable={false}
    />
  );
}
