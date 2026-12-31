import { useEffect, useMemo, useState } from "react";
import {
  ArrowRight,
  FolderOpen,
  ScanSearch,
  Search,
  X,
} from "lucide-react";
import { formatBytes } from "../api/tauri";
import {
  AppIcon,
  CheckMark,
  ConfidenceBadge,
  formatVersion,
} from "../components/Badge";
import { useI18n } from "../i18n";
import type { ConfigItem, ScanResult, SkillItem, SoftwareItem } from "../types";

type SubTab = "installed" | "portable" | "skills" | "configs" | "extensions";

interface ScanPageProps {
  scan: ScanResult | null;
  scanning: boolean;
  icons: Record<string, string>;
  onLoadIcons: (paths: string[]) => void;
  onScan: () => void;
  onUpdateSoftware: (items: SoftwareItem[]) => void;
  onUpdateSkills: (items: SkillItem[]) => void;
  onUpdateConfigs: (items: ConfigItem[]) => void;
  onUpdateExtensions: (exts: string[]) => void;
  onGoSettings: () => void;
  onGoResolve: () => void;
}

export function ScanPage({
  scan,
  scanning,
  icons,
  onLoadIcons,
  onScan,
  onUpdateSoftware,
  onUpdateSkills,
  onUpdateConfigs,
  onUpdateExtensions,
  onGoSettings,
  onGoResolve,
}: ScanPageProps) {
  const { t } = useI18n();
  const [tab, setTab] = useState<SubTab>("installed");
  const [query, setQuery] = useState("");
  const [onlySelected, setOnlySelected] = useState(false);

  const installed = useMemo(
    () => (scan?.software ?? []).filter((s) => s.kind === "installed"),
    [scan]
  );
  const portable = useMemo(
    () => (scan?.software ?? []).filter((s) => s.kind === "portable"),
    [scan]
  );

  const q = query.trim().toLowerCase();

  const visibleSoftware = useMemo(() => {
    const list = tab === "installed" ? installed : portable;
    return list.filter((item) => {
      if (onlySelected && !item.selected) return false;
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.publisher.toLowerCase().includes(q) ||
        item.exe_name.toLowerCase().includes(q)
      );
    });
  }, [tab, installed, portable, onlySelected, q]);

  useEffect(() => {
    if (tab !== "installed" && tab !== "portable") return;
    const pathsToLoad = visibleSoftware
      .map((s) => s.icon_path)
      .filter((p) => p && !(p in icons));
    if (pathsToLoad.length > 0) {
      onLoadIcons(pathsToLoad);
    }
  }, [tab, visibleSoftware, icons, onLoadIcons]);

  const toggleSoftware = (id: string) => {
    if (!scan) return;
    onUpdateSoftware(
      scan.software.map((s) =>
        s.id === id ? { ...s, selected: !s.selected } : s
      )
    );
  };

  const toggleSkill = (id: string) => {
    if (!scan) return;
    onUpdateSkills(
      scan.skills.map((s) =>
        s.id === id ? { ...s, selected: !s.selected } : s
      )
    );
  };

  const toggleConfig = (id: string) => {
    if (!scan) return;
    onUpdateConfigs(
      scan.configs.map((c) =>
        c.id === id ? { ...c, selected: !c.selected } : c
      )
    );
  };

  const removeExt = (ext: string) => {
    if (!scan) return;
    onUpdateExtensions(scan.vscode_extensions.filter((e) => e !== ext));
  };

  const allVisibleSoftwareSelected =
    visibleSoftware.length > 0 && visibleSoftware.every((s) => s.selected);
  const toggleAllVisibleSoftware = () => {
    if (!scan || visibleSoftware.length === 0) return;
    const ids = new Set(visibleSoftware.map((s) => s.id));
    const nextVal = !allVisibleSoftwareSelected;
    onUpdateSoftware(
      scan.software.map((s) => (ids.has(s.id) ? { ...s, selected: nextVal } : s))
    );
  };

  const allSkillsSelected =
    Boolean(scan) &&
    scan!.skills.length > 0 &&
    scan!.skills.every((s) => s.selected);
  const toggleAllSkills = () => {
    if (!scan || scan.skills.length === 0) return;
    const nextVal = !allSkillsSelected;
    onUpdateSkills(scan.skills.map((s) => ({ ...s, selected: nextVal })));
  };

  const allConfigsSelected =
    Boolean(scan) &&
    scan!.configs.length > 0 &&
    scan!.configs.every((c) => c.selected);
  const toggleAllConfigs = () => {
    if (!scan || scan.configs.length === 0) return;
    const nextVal = !allConfigsSelected;
    onUpdateConfigs(scan.configs.map((c) => ({ ...c, selected: nextVal })));
  };

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-white">
            {t.scan.title}
          </h1>
          <p className="text-[12.5px] text-slate-400 mt-0.5">{t.scan.subtitle}</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={onGoSettings}
            className="btn-secondary inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px]"
          >
            <FolderOpen className="w-3.5 h-3.5 text-slate-400" />
            {t.scan.configDirsBtn}
          </button>
          <button
            onClick={onScan}
            disabled={scanning}
            className="btn-primary inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-[12px] disabled:opacity-50"
          >
            <ScanSearch className={`w-3.5 h-3.5 ${scanning ? "animate-pulse" : ""}`} />
            {scanning ? t.scan.scanningBtn : t.scan.rescanBtn}
          </button>
        </div>
      </div>

      {/* Segmented Category Tabs */}
      <div className="inline-flex flex-wrap items-center gap-1 p-1 rounded-xl bg-black/30 border border-white/[0.06]">
        <TabButton
          active={tab === "installed"}
          label={t.scan.tabInstalled(
            installed.filter((x) => x.selected).length,
            installed.length
          )}
          onClick={() => setTab("installed")}
        />
        <TabButton
          active={tab === "portable"}
          label={t.scan.tabPortable(
            portable.filter((x) => x.selected).length,
            portable.length
          )}
          onClick={() => setTab("portable")}
        />
        <TabButton
          active={tab === "skills"}
          label={t.scan.tabSkills(
            scan ? scan.skills.filter((x) => x.selected).length : 0,
            scan ? scan.skills.length : 0
          )}
          onClick={() => setTab("skills")}
        />
        <TabButton
          active={tab === "configs"}
          label={t.scan.tabConfigs(
            scan ? scan.configs.filter((x) => x.selected).length : 0,
            scan ? scan.configs.length : 0
          )}
          onClick={() => setTab("configs")}
        />
        <TabButton
          active={tab === "extensions"}
          label={t.scan.tabExtensions(scan?.vscode_extensions.length ?? 0)}
          onClick={() => setTab("extensions")}
        />
      </div>

      {!scan ? (
        <div className="surface-card rounded-2xl p-14 text-center">
          <div className="w-12 h-12 rounded-2xl bg-sky-500/10 border border-sky-400/20 flex items-center justify-center mx-auto mb-3.5">
            <ScanSearch className="w-5 h-5 text-sky-400" />
          </div>
          <div className="text-[14px] font-medium text-white">
            {t.scan.emptyTitle}
          </div>
          <div className="text-[12.5px] text-slate-400 mt-1 mb-5 max-w-md mx-auto">
            {t.scan.emptyDesc}
          </div>
          <button
            onClick={onScan}
            disabled={scanning}
            className="btn-primary px-4 py-2 rounded-lg text-[12.5px]"
          >
            {t.scan.startScanBtn}
          </button>
        </div>
      ) : (
        <>
          {/* Hint Banner */}
          <div className="rounded-xl bg-sky-500/[0.06] border border-sky-400/18 px-3.5 py-2.5 flex flex-wrap items-center justify-between gap-2 text-[11.5px]">
            <span className="text-sky-200/85">
              {t.scan.resolveHint}
              {(scan.discovered_portable_dirs.length > 0 ||
                scan.discovered_skill_dirs.length > 0) && (
                <span className="text-sky-300/60 ml-1">
                  ·{" "}
                  {t.scan.autoDiscoveredHint(
                    scan.discovered_portable_dirs.length,
                    scan.discovered_skill_dirs.length
                  )}
                </span>
              )}
            </span>
            <button
              onClick={onGoResolve}
              className="inline-flex items-center gap-1 font-medium text-sky-300 hover:text-white shrink-0 transition"
            >
              {t.scan.goResolveBtn}
              <ArrowRight className="w-3.5 h-3.5" />
            </button>
          </div>

          {(tab === "installed" || tab === "portable") && (
            <div className="space-y-3">
              {/* Toolbar */}
              <div className="flex flex-wrap items-center gap-2.5">
                <div className="relative flex-1 min-w-[220px]">
                  <Search className="w-3.5 h-3.5 text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
                  <input
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder={t.scan.searchPlaceholder}
                    className="input-field w-full pl-9 pr-8 py-2 rounded-lg text-[12.5px]"
                  />
                  {query && (
                    <button
                      onClick={() => setQuery("")}
                      className="text-slate-500 hover:text-slate-300 absolute right-2.5 top-1/2 -translate-y-1/2"
                    >
                      <X className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>

                <button
                  onClick={() => setOnlySelected((v) => !v)}
                  className={`px-3 py-2 rounded-lg text-[12px] font-medium border transition ${
                    onlySelected
                      ? "bg-sky-500/15 text-sky-300 border-sky-400/30"
                      : "btn-secondary"
                  }`}
                >
                  {t.scan.onlySelected}
                </button>

                <button
                  onClick={toggleAllVisibleSoftware}
                  disabled={visibleSoftware.length === 0}
                  className="btn-secondary inline-flex items-center gap-2 px-3 py-2 rounded-lg text-[12px] font-medium disabled:opacity-40"
                >
                  <CheckMark checked={allVisibleSoftwareSelected} tone="sky" />
                  {allVisibleSoftwareSelected
                    ? t.scan.deselectAll
                    : t.scan.selectAll}
                </button>
              </div>

              {tab === "portable" && portable.length === 0 ? (
                <div className="surface-card rounded-2xl p-8 text-center text-xs text-slate-400">
                  {t.scan.noPortable}
                </div>
              ) : (
                <div className="surface-group rounded-2xl overflow-hidden divide-y divide-white/[0.045]">
                  {visibleSoftware.map((item) => (
                    <div
                      key={item.id}
                      onClick={() => toggleSoftware(item.id)}
                      className={`group flex items-center justify-between gap-4 px-4 py-2.5 cursor-pointer transition-colors duration-100 ${
                        item.selected
                          ? "bg-sky-500/[0.075] hover:bg-sky-500/[0.11]"
                          : "hover:bg-white/[0.032]"
                      }`}
                    >
                      <div className="flex items-center gap-3 min-w-0 flex-1">
                        <CheckMark checked={item.selected} tone="sky" />
                        <AppIcon
                          src={item.icon_path ? icons[item.icon_path] : undefined}
                          name={item.name}
                        />
                        <div className="min-w-0 flex-1">
                          <div className="flex items-center gap-2 min-w-0">
                            <span className="text-[13px] font-medium text-slate-100 truncate">
                              {item.name}
                            </span>
                            {item.exe_name && (
                              <span className="text-[10.5px] font-mono text-slate-500 shrink-0 hidden sm:inline">
                                {item.exe_name}
                              </span>
                            )}
                          </div>
                          <div className="text-[11.5px] text-slate-500 truncate mt-0.5">
                            {[
                              item.publisher,
                              item.zone_host_url
                                ? `${t.scan.sourceTracePrefix}${item.zone_host_url}`
                                : item.source_url,
                            ]
                              .filter(Boolean)
                              .join(" · ") || item.install_location}
                          </div>
                        </div>
                      </div>

                      <div className="flex items-center gap-2.5 shrink-0">
                        {item.version && (
                          <span className="text-[11px] font-mono text-slate-500 tabular-nums hidden md:inline">
                            {formatVersion(item.version)}
                          </span>
                        )}
                        <ConfidenceBadge value={item.confidence} />
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {tab === "skills" && (
            <div className="space-y-2.5">
              {scan.skills.length > 0 && (
                <div className="flex justify-end">
                  <button
                    onClick={toggleAllSkills}
                    className="btn-secondary inline-flex items-center gap-2 px-3 py-1.5 rounded-lg text-[12px]"
                  >
                    <CheckMark checked={allSkillsSelected} tone="indigo" />
                    {allSkillsSelected ? t.scan.deselectAll : t.scan.selectAll}
                  </button>
                </div>
              )}
              {scan.skills.length === 0 ? (
                <div className="surface-card rounded-2xl p-8 text-center text-xs text-slate-400">
                  {t.scan.noSkills}
                </div>
              ) : (
                <div className="surface-group rounded-2xl overflow-hidden divide-y divide-white/[0.045]">
                  {scan.skills.map((sk) => (
                    <div
                      key={sk.id}
                      onClick={() => toggleSkill(sk.id)}
                      className={`group flex items-center justify-between gap-4 px-4 py-3 cursor-pointer transition-colors ${
                        sk.selected
                          ? "bg-indigo-500/[0.075] hover:bg-indigo-500/[0.11]"
                          : "hover:bg-white/[0.032]"
                      }`}
                    >
                      <div className="flex items-center gap-3 min-w-0">
                        <CheckMark checked={sk.selected} tone="indigo" />
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-[13px] font-medium text-slate-100 truncate">
                              {sk.name}
                            </span>
                            <span
                              className={`text-[10.5px] px-1.5 py-0.5 rounded-full border font-medium ${
                                sk.source_type === "git"
                                  ? "bg-emerald-500/10 text-emerald-300 border-emerald-400/20"
                                  : "bg-white/[0.04] text-slate-400 border-white/[0.08]"
                              }`}
                            >
                              {sk.source_type === "git"
                                ? t.scan.gitRepoBadge
                                : t.scan.bundleBadge}
                            </span>
                          </div>
                          <div className="text-[11px] text-slate-500 mt-0.5 truncate font-mono">
                            {sk.source_type === "git" ? sk.git_url : sk.path}
                          </div>
                        </div>
                      </div>
                      <div className="text-[11px] text-slate-500 shrink-0 tabular-nums">
                        {t.scan.filesCount(sk.file_count)} ·{" "}
                        {formatBytes(sk.size_bytes)}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {tab === "configs" && (
            <div className="space-y-2.5">
              {scan.configs.length > 0 && (
                <div className="flex justify-end">
                  <button
                    onClick={toggleAllConfigs}
                    className="btn-secondary inline-flex items-center gap-2 px-3 py-1.5 rounded-lg text-[12px]"
                  >
                    <CheckMark checked={allConfigsSelected} tone="emerald" />
                    {allConfigsSelected ? t.scan.deselectAll : t.scan.selectAll}
                  </button>
                </div>
              )}
              {scan.configs.length === 0 ? (
                <div className="surface-card rounded-2xl p-8 text-center text-xs text-slate-400">
                  {t.scan.noConfigs}
                </div>
              ) : (
                <div className="surface-group rounded-2xl overflow-hidden divide-y divide-white/[0.045]">
                  {scan.configs.map((cfg) => (
                    <div
                      key={cfg.id}
                      onClick={() => toggleConfig(cfg.id)}
                      className={`group flex items-center justify-between gap-4 px-4 py-3 cursor-pointer transition-colors ${
                        cfg.selected
                          ? "bg-emerald-500/[0.07] hover:bg-emerald-500/[0.1]"
                          : "hover:bg-white/[0.032]"
                      }`}
                    >
                      <div className="flex items-center gap-3 min-w-0">
                        <CheckMark checked={cfg.selected} tone="emerald" />
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-[13px] font-medium text-slate-100">
                              {cfg.label}
                            </span>
                            <span className="text-[10.5px] px-1.5 py-0.5 rounded-full bg-white/[0.04] border border-white/[0.07] text-slate-400">
                              {cfg.category}
                            </span>
                          </div>
                          <div className="text-[11px] text-slate-500 mt-0.5 font-mono truncate">
                            {cfg.source_path}
                          </div>
                        </div>
                      </div>
                      <div className="text-[11px] text-slate-500 shrink-0 tabular-nums">
                        {formatBytes(cfg.size_bytes)}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}

          {tab === "extensions" && (
            <div>
              {scan.vscode_extensions.length === 0 ? (
                <div className="surface-card rounded-2xl p-8 text-center text-xs text-slate-400">
                  {t.scan.noExtensions}
                </div>
              ) : (
                <div className="surface-group rounded-2xl overflow-hidden divide-y divide-white/[0.045]">
                  {scan.vscode_extensions.map((ext) => (
                    <div
                      key={ext}
                      className="flex items-center justify-between px-4 py-2.5 text-[12px] hover:bg-white/[0.03]"
                    >
                      <span className="font-mono text-slate-200 truncate">
                        {ext}
                      </span>
                      <button
                        onClick={() => removeExt(ext)}
                        className="text-slate-500 hover:text-rose-400 ml-3 shrink-0 transition"
                      >
                        {t.scan.remove}
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </>
      )}
    </div>
  );
}

function TabButton({
  active,
  label,
  onClick,
}: {
  active: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      onClick={onClick}
      className={`px-3 py-1.5 rounded-lg text-[12px] font-medium tabular-nums transition-all ${
        active
          ? "bg-white/[0.1] text-white shadow-[inset_0_1px_0_rgba(255,255,255,0.08)]"
          : "text-slate-400 hover:text-slate-200"
      }`}
    >
      {label}
    </button>
  );
}
