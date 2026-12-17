import type { SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement>;

function Svg(props: IconProps) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      {...props}
    />
  );
}

/** A Starless jel (ugyanaz, mint a weboldalon és az app ikonon). */
export function LogoMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 40 40" fill="none" aria-hidden="true" className={className}>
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

export function IconPlay(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M8 5.5v13l11-6.5-11-6.5z" fill="currentColor" stroke="none" />
    </Svg>
  );
}

export function IconStop(props: IconProps) {
  return (
    <Svg {...props}>
      <rect x="6.5" y="6.5" width="11" height="11" rx="2" fill="currentColor" stroke="none" />
    </Svg>
  );
}

export function IconPlus(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M12 5v14M5 12h14" />
    </Svg>
  );
}

export function IconFolder(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M3.5 7.5a2 2 0 012-2h3.6l2 2.2h7.4a2 2 0 012 2v7.3a2 2 0 01-2 2h-13a2 2 0 01-2-2V7.5z" />
    </Svg>
  );
}

export function IconRefresh(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M19.5 12a7.5 7.5 0 01-13 5.1M4.5 12a7.5 7.5 0 0113-5.1M17.5 3.5v3.6h-3.6M6.5 20.5v-3.6h3.6" />
    </Svg>
  );
}

export function IconTrash(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M4.5 7h15M9.5 7V5a1.5 1.5 0 011.5-1.5h2A1.5 1.5 0 0114.5 5v2M6.5 7l.8 11.2a2 2 0 002 1.8h5.4a2 2 0 002-1.8L17.5 7M10 11v5.5M14 11v5.5" />
    </Svg>
  );
}

export function IconCheck(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M5 12.5l4.5 4.5L19 7.5" />
    </Svg>
  );
}

export function IconAlert(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M12 4.5l8.5 15h-17l8.5-15zM12 10v4.2M12 17.2h.01" />
    </Svg>
  );
}

export function IconX(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M6 6l12 12M18 6L6 18" />
    </Svg>
  );
}

export function IconTerminal(props: IconProps) {
  return (
    <Svg {...props}>
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <path d="M7 9.5l3 2.5-3 2.5M12.5 15H17" />
    </Svg>
  );
}

export function IconGamepad(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M7.5 8.5h9a4.5 4.5 0 014.4 5.4l-.5 2.6a2.4 2.4 0 01-4.3 1l-1.3-1.7H9.2l-1.3 1.7a2.4 2.4 0 01-4.3-1l-.5-2.6a4.5 4.5 0 014.4-5.4z" />
      <path d="M8 11.5v2.6M6.7 12.8h2.6M15 12h.01M17 13.6h.01" />
    </Svg>
  );
}

export function IconWaves(props: IconProps) {
  return (
    <Svg {...props}>
      <path d="M3 9c2.2 0 2.2-1.5 4.5-1.5S9.8 9 12 9s2.2-1.5 4.5-1.5S18.8 9 21 9M3 14c2.2 0 2.2-1.5 4.5-1.5s2.3 1.5 4.5 1.5 2.2-1.5 4.5-1.5 2.3 1.5 4.5 1.5M3 19c2.2 0 2.2-1.5 4.5-1.5S9.8 19 12 19s2.2-1.5 4.5-1.5S18.8 19 21 19" />
    </Svg>
  );
}

export function IconInfo(props: IconProps) {
  return (
    <Svg {...props}>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M12 11v5M12 7.8h.01" />
    </Svg>
  );
}

export function IconNews(props: IconProps) {
  return (
    <Svg {...props}>
      <rect x="4" y="5" width="13" height="14" rx="2" />
      <path d="M17 9h1.5a1.5 1.5 0 011.5 1.5V17a2 2 0 01-2 2M8 9h5M8 12h5M8 15h3" />
    </Svg>
  );
}
