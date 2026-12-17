import type { SVGProps } from "react";

export function LogoMark({ className, ...props }: SVGProps<SVGSVGElement>) {
  return (
    <svg
      viewBox="0 0 40 40"
      fill="none"
      aria-hidden="true"
      className={className}
      {...props}
    >
      <circle
        cx="20"
        cy="20"
        r="14"
        stroke="#38bdf8"
        strokeOpacity="0.25"
        strokeWidth="1.5"
      />
      <path
        d="M28.6 9A14 14 0 1 0 33.3 24.3"
        stroke="#7dd3fc"
        strokeWidth="2.5"
        strokeLinecap="round"
      />
      <circle
        cx="20"
        cy="20"
        r="7"
        stroke="#38bdf8"
        strokeOpacity="0.3"
        strokeWidth="1"
        strokeDasharray="2 3.5"
      />
      <circle cx="20" cy="20" r="3.2" fill="#e0f2fe" />
    </svg>
  );
}

export function Logo({ compact = false }: { compact?: boolean }) {
  return (
    <span className="inline-flex items-center gap-2.5">
      <LogoMark className="h-8 w-8 shrink-0" />
      <span className="flex flex-col leading-none">
        <span className="font-display text-lg font-semibold tracking-tight text-white">
          Starless
        </span>
        {!compact && (
          <span className="mt-1 text-[10px] font-medium uppercase tracking-[0.24em] text-glow-300/80">
            OGFN · 13.40
          </span>
        )}
      </span>
    </span>
  );
}
