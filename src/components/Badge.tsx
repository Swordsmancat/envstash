import { Check } from "lucide-react";
import { useI18n } from "../i18n";
import type { Confidence } from "../types";

const CONF_STYLE: Record<Confidence, { pill: string; dot: string }> = {
  verified_pkg: {
    pill: "bg-emerald-500/10 text-emerald-300 border-emerald-400/20",
    dot: "bg-emerald-400",
  },
  zone_url: {
    pill: "bg-sky-500/10 text-sky-300 border-sky-400/20",
    dot: "bg-sky-400",
  },
  github_api: {
    pill: "bg-indigo-500/10 text-indigo-300 border-indigo-400/20",
    dot: "bg-indigo-400",
  },
  ai_suggested: {
    pill: "bg-amber-500/10 text-amber-300 border-amber-400/25",
    dot: "bg-amber-400",
  },
  unresolved: {
    pill: "bg-white/[0.04] text-slate-400 border-white/[0.08]",
    dot: "bg-slate-500",
  },
  manual: {
    pill: "bg-rose-500/10 text-rose-300 border-rose-400/20",
    dot: "bg-rose-400",
  },
};

export function ConfidenceBadge({ value }: { value: Confidence }) {
  const { t } = useI18n();
  const style = CONF_STYLE[value] ?? CONF_STYLE.unresolved;
  const label = t.confidence[value] ?? t.confidence.unresolved;
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2 py-0.5 text-[11px] font-medium rounded-full border whitespace-nowrap ${style.pill}`}
    >
      <span className={`w-1.5 h-1.5 rounded-full ${style.dot}`} />
      {label}
    </span>
  );
}

export function StatusPill({
  ok,
  label,
}: {
  ok: boolean;
  label: string;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-[11px] font-medium rounded-full border whitespace-nowrap ${
        ok
          ? "bg-emerald-500/[0.08] text-emerald-300 border-emerald-400/20"
          : "bg-white/[0.03] text-slate-400 border-white/[0.07]"
      }`}
    >
      <span
        className={`w-1.5 h-1.5 rounded-full ${
          ok ? "bg-emerald-400 shadow-[0_0_6px_rgba(52,211,153,0.7)]" : "bg-slate-600"
        }`}
      />
      {label}
    </span>
  );
}

const FALLBACK_PALETTES = [
  "from-sky-500/25 to-blue-600/25 text-sky-200 border-sky-400/20",
  "from-indigo-500/25 to-violet-600/25 text-indigo-200 border-indigo-400/20",
  "from-emerald-500/25 to-teal-600/25 text-emerald-200 border-emerald-400/20",
  "from-amber-500/25 to-orange-600/25 text-amber-200 border-amber-400/20",
  "from-rose-500/25 to-pink-600/25 text-rose-200 border-rose-400/20",
  "from-cyan-500/25 to-sky-600/25 text-cyan-200 border-cyan-400/20",
];

function hashName(name: string): number {
  let h = 0;
  for (let i = 0; i < name.length; i++) {
    h = (h * 31 + name.charCodeAt(i)) | 0;
  }
  return Math.abs(h);
}

export function AppIcon({
  src,
  name,
  size = "md",
}: {
  src?: string;
  name: string;
  size?: "sm" | "md";
}) {
  const dim = size === "sm" ? "w-6 h-6 rounded-md" : "w-7 h-7 rounded-lg";
  if (src) {
    return (
      <img
        src={src}
        alt={name}
        className={`${dim} shrink-0 object-contain bg-white/[0.04] p-0.5 ring-1 ring-white/[0.08]`}
        draggable={false}
      />
    );
  }
  const letter = (name.trim().charAt(0) || "?").toUpperCase();
  const palette = FALLBACK_PALETTES[hashName(name) % FALLBACK_PALETTES.length];
  return (
    <div
      className={`${dim} shrink-0 bg-gradient-to-br border flex items-center justify-center text-[11px] font-semibold ${palette}`}
    >
      {letter}
    </div>
  );
}

export function CheckMark({
  checked,
  tone = "sky",
}: {
  checked: boolean;
  tone?: "sky" | "indigo" | "emerald";
}) {
  const activeMap = {
    sky: "bg-sky-500 border-sky-400 text-slate-950 shadow-[0_0_8px_rgba(14,165,233,0.45)]",
    indigo: "bg-indigo-500 border-indigo-400 text-white shadow-[0_0_8px_rgba(99,102,241,0.45)]",
    emerald: "bg-emerald-500 border-emerald-400 text-slate-950 shadow-[0_0_8px_rgba(16,185,129,0.4)]",
  };
  return (
    <span
      className={`w-4 h-4 rounded-[5px] border flex items-center justify-center shrink-0 transition-all duration-150 ${
        checked
          ? activeMap[tone]
          : "bg-white/[0.02] border-white/[0.16] group-hover:border-white/[0.3]"
      }`}
    >
      {checked && <Check className="w-3 h-3 stroke-[3]" />}
    </span>
  );
}

export function ToggleSwitch({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (next: boolean) => void;
  label?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="inline-flex items-center gap-2 cursor-pointer group"
    >
      <span
        className={`relative inline-flex h-5 w-9 shrink-0 rounded-full border transition-colors duration-150 ${
          checked
            ? "bg-sky-500 border-sky-400"
            : "bg-white/[0.06] border-white/[0.12] group-hover:bg-white/[0.1]"
        }`}
      >
        <span
          className={`pointer-events-none inline-block h-3.5 w-3.5 rounded-full bg-white shadow transform transition duration-150 mt-[2px] ${
            checked ? "translate-x-[17px]" : "translate-x-[2px]"
          }`}
        />
      </span>
      {label && <span className="text-xs text-slate-300">{label}</span>}
    </button>
  );
}

export function BrandMark() {
  return (
    <div className="w-8 h-8 rounded-[10px] bg-gradient-to-br from-sky-400 via-sky-500 to-indigo-600 p-[1px] shadow-[0_4px_16px_rgba(14,165,233,0.28)] shrink-0">
      <div className="w-full h-full rounded-[9px] bg-gradient-to-br from-sky-500/90 to-indigo-600/90 flex items-center justify-center">
        <svg viewBox="0 0 24 24" className="w-4 h-4 text-white" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round">
          <path d="M4 12a8 8 0 0 1 13.66-5.66L20 8.5" />
          <path d="M20 4v4.5h-4.5" />
          <path d="M20 12a8 8 0 0 1-13.66 5.66L4 15.5" />
          <path d="M4 20v-4.5h4.5" />
        </svg>
      </div>
    </div>
  );
}

export function formatVersion(ver: string): string {
  const v = ver.trim();
  if (!v) return "";
  return v.startsWith("v") || v.startsWith("V") ? v : `v${v}`;
}
