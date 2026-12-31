import {
  ArrowUpRight,
  Blocks,
  DownloadCloud,
  FolderGit2,
  Package,
  RefreshCw,
  ScanSearch,
  Sparkles,
  Terminal,
  UploadCloud,
} from "lucide-react";
import { StatusPill } from "../components/Badge";
import { useI18n } from "../i18n";
import type { GitStatus, ScanResult, ToolsAvailable } from "../types";

export type NavTab =
  | "overview"
  | "scan"
  | "resolve"
  | "sync"
  | "restore"
  | "settings";

interface OverviewProps {
  tools: ToolsAvailable | null;
  gitStatus: GitStatus | null;
  scan: ScanResult | null;
  scanning: boolean;
  onScan: () => void;
  onRefreshGit: () => void;
  onNavigate: (tab: NavTab) => void;
}

export function Overview({
  tools,
  gitStatus,
  scan,
  scanning,
  onScan,
  onRefreshGit,
  onNavigate,
}: OverviewProps) {
  const { t } = useI18n();
  const swSelected = scan ? scan.software.filter((s) => s.selected).length : 0;
  const skillSelected = scan ? scan.skills.filter((s) => s.selected).length : 0;
  const cfgSelected = scan ? scan.configs.filter((c) => c.selected).length : 0;
  const extCount = scan ? scan.vscode_extensions.length : 0;

  return (
    <div className="space-y-5">
      {/* Header */}
      <div className="flex items-end justify-between gap-4 pb-1">
        <div>
          <h1 className="text-[22px] font-semibold tracking-tight text-white">
            {t.overview.title}
          </h1>
          <p className="text-[13px] text-slate-400 mt-1 max-w-2xl leading-relaxed">
            {t.overview.subtitle}
          </p>
        </div>
        <button
          onClick={onScan}
          disabled={scanning}
          className="btn-primary inline-flex items-center gap-2 px-4 py-2 rounded-lg text-[13px] disabled:opacity-50 shrink-0"
        >
          <ScanSearch className={`w-4 h-4 ${scanning ? "animate-pulse" : ""}`} />
          {scanning ? t.overview.scanningBtn : t.overview.scanBtn}
        </button>
      </div>

      {/* Tools row */}
      <div className="flex flex-wrap items-center gap-2">
        <span className="text-[11px] font-medium text-slate-500 mr-1">
          {t.overview.toolsLabel}
        </span>
        <StatusPill
          ok={Boolean(tools?.git)}
          label={`Git · ${tools?.git ? t.overview.ready : t.overview.missing}`}
        />
        <StatusPill
          ok={Boolean(tools?.winget)}
          label={`winget · ${
            tools?.winget ? t.overview.ready : t.overview.notInstalledFallback
          }`}
        />
        <StatusPill
          ok={Boolean(tools?.scoop)}
          label={`scoop · ${tools?.scoop ? t.overview.ready : t.overview.notInstalled}`}
        />
        <StatusPill
          ok={Boolean(tools?.code)}
          label={`VS Code · ${
            tools?.code ? t.overview.ready : t.overview.notDetected
          }`}
        />
      </div>

      {/* Metrics */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3.5">
        <StatCard
          icon={<Package className="w-4 h-4 text-sky-400" />}
          accent="bg-sky-500/12 border-sky-400/20"
          label={t.overview.statSoftware}
          value={scan ? `${swSelected}` : "—"}
          total={scan ? `/ ${scan.software.length}` : undefined}
          onClick={() => onNavigate("scan")}
        />
        <StatCard
          icon={<Sparkles className="w-4 h-4 text-indigo-400" />}
          accent="bg-indigo-500/12 border-indigo-400/20"
          label={t.overview.statSkills}
          value={scan ? `${skillSelected}` : "—"}
          total={scan ? `/ ${scan.skills.length}` : undefined}
          onClick={() => onNavigate("scan")}
        />
        <StatCard
          icon={<Terminal className="w-4 h-4 text-emerald-400" />}
          accent="bg-emerald-500/12 border-emerald-400/20"
          label={t.overview.statConfigs}
          value={scan ? `${cfgSelected}` : "—"}
          total={scan ? `/ ${scan.configs.length}` : undefined}
          onClick={() => onNavigate("scan")}
        />
        <StatCard
          icon={<Blocks className="w-4 h-4 text-amber-400" />}
          accent="bg-amber-500/12 border-amber-400/20"
          label={t.overview.statExtensions}
          value={scan ? `${extCount}` : "—"}
          onClick={() => onNavigate("scan")}
        />
      </div>

      {/* Primary Workflow Cards */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
        <div className="surface-card rounded-2xl p-5 flex flex-col justify-between gap-5 relative overflow-hidden">
          <div className="absolute -top-12 -right-12 w-32 h-32 rounded-full bg-sky-500/10 blur-2xl pointer-events-none" />
          <div className="space-y-2.5">
            <div className="w-9 h-9 rounded-xl bg-sky-500/15 border border-sky-400/25 flex items-center justify-center text-sky-400">
              <UploadCloud className="w-4.5 h-4.5" />
            </div>
            <div className="text-[15px] font-semibold text-white">
              {t.overview.exportCardTitle}
            </div>
            <p className="text-[12.5px] text-slate-400 leading-relaxed">
              {t.overview.exportCardDesc}
            </p>
          </div>
          <div className="flex flex-wrap gap-2">
            <button
              onClick={() => onNavigate("scan")}
              className="btn-secondary px-3 py-1.5 rounded-lg text-[12px] font-medium"
            >
              {t.overview.exportStep1}
            </button>
            <button
              onClick={() => onNavigate("resolve")}
              className="btn-secondary px-3 py-1.5 rounded-lg text-[12px] font-medium"
            >
              {t.overview.exportStep2}
            </button>
            <button
              onClick={() => onNavigate("sync")}
              className="btn-primary px-3 py-1.5 rounded-lg text-[12px]"
            >
              {t.overview.exportStep3}
            </button>
          </div>
        </div>

        <div className="surface-card rounded-2xl p-5 flex flex-col justify-between gap-5 relative overflow-hidden">
          <div className="absolute -top-12 -right-12 w-32 h-32 rounded-full bg-emerald-500/10 blur-2xl pointer-events-none" />
          <div className="space-y-2.5">
            <div className="w-9 h-9 rounded-xl bg-emerald-500/15 border border-emerald-400/25 flex items-center justify-center text-emerald-400">
              <DownloadCloud className="w-4.5 h-4.5" />
            </div>
            <div className="text-[15px] font-semibold text-white">
              {t.overview.restoreCardTitle}
            </div>
            <p className="text-[12.5px] text-slate-400 leading-relaxed">
              {t.overview.restoreCardDesc}
            </p>
          </div>
          <div>
            <button
              onClick={() => onNavigate("restore")}
              className="btn-emerald inline-flex items-center gap-2 px-4 py-1.5 rounded-lg text-[12px]"
            >
              <DownloadCloud className="w-3.5 h-3.5" />
              {t.overview.restoreBtn}
            </button>
          </div>
        </div>
      </div>

      {/* Git Status */}
      <div className="surface-card rounded-2xl overflow-hidden">
        <div className="px-5 py-3.5 border-b border-white/[0.06] flex items-center justify-between">
          <div className="flex items-center gap-2 text-[13px] font-semibold text-white">
            <FolderGit2 className="w-4 h-4 text-sky-400" />
            {t.overview.gitCardTitle}
          </div>
          <button
            onClick={onRefreshGit}
            className="inline-flex items-center gap-1.5 px-2 py-1 rounded-md text-[11px] text-slate-400 hover:text-white hover:bg-white/[0.06] transition"
          >
            <RefreshCw className="w-3 h-3" />
            {t.overview.refresh}
          </button>
        </div>

        {gitStatus ? (
          <div className="grid grid-cols-1 md:grid-cols-2 divide-y md:divide-y-0 md:divide-x divide-white/[0.05]">
            <div className="divide-y divide-white/[0.05]">
              <InfoRow
                label={t.overview.localPath}
                value={gitStatus.repo_path || t.overview.notConfigured}
                mono
              />
              <InfoRow
                label={t.overview.status}
                value={
                  gitStatus.is_git_repo
                    ? t.overview.gitSummary(
                        gitStatus.branch,
                        gitStatus.dirty_files.length
                      )
                    : gitStatus.message
                }
              />
            </div>
            <div className="divide-y divide-white/[0.05]">
              <InfoRow
                label={t.overview.remoteUrl}
                value={gitStatus.remote_url || t.overview.noRemote}
                mono
              />
              <InfoRow
                label={t.overview.lastCommit}
                value={gitStatus.last_commit || t.overview.noCommit}
                mono
              />
            </div>
          </div>
        ) : (
          <div className="px-5 py-6 text-xs text-slate-500">
            {t.overview.loadingGit}
          </div>
        )}
      </div>

      {scan?.warnings && scan.warnings.length > 0 && (
        <div className="bg-amber-500/[0.07] border border-amber-400/20 rounded-xl px-4 py-3 space-y-1">
          {scan.warnings.map((w, idx) => (
            <div key={idx} className="text-[12px] text-amber-200/90">
              {w}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function StatCard({
  icon,
  accent,
  label,
  value,
  total,
  onClick,
}: {
  icon: React.ReactNode;
  accent: string;
  label: string;
  value: string;
  total?: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className="group text-left surface-card hover:border-white/[0.14] rounded-2xl p-4 transition-all duration-150"
    >
      <div className="flex items-center justify-between mb-3">
        <div className={`w-7 h-7 rounded-lg border flex items-center justify-center ${accent}`}>
          {icon}
        </div>
        <ArrowUpRight className="w-3.5 h-3.5 text-slate-600 group-hover:text-slate-300 transition" />
      </div>
      <div className="flex items-baseline gap-1 tabular-nums">
        <span className="text-[22px] font-semibold tracking-tight text-white">
          {value}
        </span>
        {total && <span className="text-xs text-slate-500">{total}</span>}
      </div>
      <div className="text-[11.5px] text-slate-400 mt-0.5 truncate">{label}</div>
    </button>
  );
}

function InfoRow({
  label,
  value,
  mono,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="px-5 py-3 flex flex-col gap-0.5">
      <span className="text-[10.5px] uppercase tracking-wider text-slate-500 font-medium">
        {label}
      </span>
      <span
        className={`text-[12px] text-slate-200 truncate ${mono ? "font-mono" : ""}`}
        title={value}
      >
        {value}
      </span>
    </div>
  );
}
