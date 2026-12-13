import type { JSX } from "solid-js";

interface IconProps {
  size?: number;
  style?: JSX.CSSProperties;
}

const svg = (size: number | undefined, children: JSX.Element, style?: JSX.CSSProperties) => (
  <svg
    width={size ?? 16}
    height={size ?? 16}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="2"
    stroke-linecap="round"
    stroke-linejoin="round"
    style={style}
    aria-hidden="true"
  >
    {children}
  </svg>
);

export const Check = (p: IconProps) => svg(p.size, <path d="M20 6 9 17l-5-5" />, p.style);
export const Copy = (p: IconProps) =>
  svg(p.size, <><rect width="14" height="14" x="8" y="8" rx="2" /><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2" /></>, p.style);
export const Cpu = (p: IconProps) =>
  svg(p.size, <><rect width="16" height="16" x="4" y="4" rx="2" /><rect width="6" height="6" x="9" y="9" rx="1" /><path d="M15 2v2M15 20v2M2 15h2M2 9h2M20 15h2M20 9h2M9 2v2M9 20v2" /></>, p.style);
export const Expand = (p: IconProps) =>
  svg(p.size, <path d="m21 21-6-6m6 6v-4.8m0 4.8h-4.8M3 16.2V21m0 0h4.8M3 21l6-6M21 7.8V3m0 0h-4.8M21 3l-6 6M3 7.8V3m0 0h4.8M3 3l6 6" />, p.style);
export const Keyboard = (p: IconProps) =>
  svg(p.size, <><rect width="20" height="16" x="2" y="4" rx="2" /><path d="M10 8h.01M12 12h.01M14 8h.01M16 12h.01M18 8h.01M6 8h.01M7 16h10M8 12h.01" /></>, p.style);
export const Layers = (p: IconProps) =>
  svg(p.size, <><path d="m12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83Z" /><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65" /><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65" /></>, p.style);
export const Lock = (p: IconProps) =>
  svg(p.size, <><rect width="18" height="11" x="3" y="11" rx="2" /><path d="M7 11V7a5 5 0 0 1 10 0v4" /></>, p.style);
export const Maximize2 = (p: IconProps) =>
  svg(p.size, <path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7" />, p.style);
export const Menu = (p: IconProps) => svg(p.size, <path d="M4 6h16M4 12h16M4 18h16" />, p.style);
export const Monitor = (p: IconProps) =>
  svg(p.size, <><rect width="20" height="14" x="2" y="3" rx="2" /><path d="M8 21h8M12 17v4" /></>, p.style);
export const Terminal = (p: IconProps) => svg(p.size, <path d="m4 17 6-6-6-6M12 19h8" />, p.style);
export const X = (p: IconProps) => svg(p.size, <path d="M18 6 6 18M6 6l12 12" />, p.style);
