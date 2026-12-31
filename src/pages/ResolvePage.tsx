import { useEffect, useState } from "react";
import {
  CheckCircle2,
  ExternalLink,
  Loader2,
  Sparkles,
  Wand2,
  XCircle,
} from "lucide-react";
import { api } from "../api/tauri";
import { AppIcon, ConfidenceBadge, ToggleSwitch } from "../components/Badge";
import { useI18n } from "../i18n";
import type { InstallType, LocalSettings, SoftwareItem } from "../types";

interface ResolvePageProps {
  software: SoftwareItem[];
  settings: LocalSettings | null;
  icons: Record<string, string>;
  onLoadIcons: (paths: string[]) => void;
  onUpdateSoftware: (items: SoftwareItem[]) => void;
}

export function ResolvePage({
  software,
  settings,
  icons,
  onLoadIcons,
  onUpdateSoftware,
}: ResolvePageProps) {
  const { t } = useI18n();
  const selected = software.filter((s) => s.selected);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [batchBusy, setBatchBusy] = useState(false);
  const [allowAi, setAllowAi] = useState(true);
  const [logs, setLogs] = useState<Record<string, string[]>>({});

  useEffect(() => {
    const missing = selected
      .map((s) => s.icon_path)
      .filter((p) => p && !(p in icons));
    if (missing.length > 0) {
      onLoadIcons(missing);
    }
  }, [selected, icons, onLoadIcons]);

  const updateOne = (updated: SoftwareItem) => {
    onUpdateSoftware(
      software.map((s) => (s.id === updated.id ? updated : s))
    );
  };

  const resolveOne = async (item: SoftwareItem) => {
    setBusyId(item.id);
    try {
      const resp = await api.resolveSoftwareItem(item, allowAi);
      updateOne(resp.item);
      setLogs((prev) => ({ ...prev, [item.id]: resp.logs }));
    } catch (e) {
      setLogs((prev) => ({
        ...prev,
        [item.id]: [`${t.resolve.errorPrefix}${String(e)}`],
      }));
    } finally {
      setBusyId(null);
    }
  };

  const resolveAllUnresolved = async () => {
    setBatchBusy(true);
    let current = [...software];
    for (const item of selected) {
      if (
        item.confidence === "verified_pkg" ||
        item.confidence === "github_api"
      ) {
        continue;
      }
      setBusyId(item.id);
      try {
        const resp = await api.resolveSoftwareItem(item, allowAi);
        current = current.map((s) => (s.id === resp.item.id ? resp.item : s));
        onUpdateSoftware([...current]);
        setLogs((prev) => ({ ...prev, [item.id]: resp.logs }));
      } catch (e) {
        setLogs((prev) => ({
          ...prev,
          [item.id]: [`${t.resolve.errorPrefix}${String(e)}`],
        }));
      }
    }
    setBusyId(null);
    setBatchBusy(false);
  };

  const verifyOne = async (item: SoftwareItem) => {
    const url = item.download_url || item.source_url;
    if (!url) return;
    setBusyId(item.id);
    try {
      const res = await api.verifyUrl(url);
      updateOne({
        ...item,
        url_verified: res.reachable,
        url_status: res.status,
      });
      setLogs((prev) => ({ ...prev, [item.id]: [res.message] }));
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-white">
            {t.resolve.title}
          </h1>
          <p className="text-[12.5px] text-slate-400 mt-0.5">
            {t.resolve.subtitle}
          </p>
        </div>
        <div className="flex items-center gap-3.5">
          <div className="flex items-center gap-1.5">
            <ToggleSwitch
              checked={allowAi}
              onChange={setAllowAi}
              label={t.resolve.allowAi}
            />
            {!settings?.ai.enabled && (
              <span className="text-[11px] text-amber-400/90">
                {t.resolve.aiDisabledHint}
              </span>
            )}
          </div>
          <button
            onClick={resolveAllUnresolved}
            disabled={batchBusy || selected.length === 0}
            className="btn-indigo inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg text-[12px] disabled:opacity-50"
          >
            {batchBusy ? (
              <Loader2 className="w-3.5 h-3.5 animate-spin" />
            ) : (
              <Sparkles className="w-3.5 h-3.5" />
            )}
            {t.resolve.batchBtn}
          </button>
        </div>
      </div>

      {selected.length === 0 ? (
        <div className="surface-card rounded-2xl p-12 text-center">
          <div className="w-11 h-11 rounded-2xl bg-indigo-500/10 border border-indigo-400/20 flex items-center justify-center mx-auto mb-3">
            <Sparkles className="w-5 h-5 text-indigo-400" />
          </div>
          <div className="text-[13px] text-slate-400">{t.resolve.emptyState}</div>
        </div>
      ) : (
        <div className="space-y-3">
          {selected.map((item) => (
            <div
              key={item.id}
              className="surface-card rounded-2xl p-4 space-y-3"
            >
              <div className="flex flex-wrap items-center justify-between gap-2.5">
                <div className="flex items-center gap-2.5 flex-wrap">
                  <AppIcon
                    src={item.icon_path ? icons[item.icon_path] : undefined}
                    name={item.name}
                  />
                  <span className="text-[14px] font-semibold text-white">
                    {item.name}
                  </span>
                  <span className="text-[10.5px] px-2 py-0.5 rounded-full bg-white/[0.04] border border-white/[0.07] text-slate-400">
                    {item.kind === "portable"
                      ? t.resolve.kindPortable
                      : t.resolve.kindInstalled}
                  </span>
                  <ConfidenceBadge value={item.confidence} />
                  {item.url_verified === true && (
                    <span className="inline-flex items-center gap-1 text-[11px] text-emerald-300">
                      <CheckCircle2 className="w-3.5 h-3.5" />
                      {t.resolve.reachable} {item.url_status ?? ""}
                    </span>
                  )}
                  {item.url_verified === false && (
                    <span className="inline-flex items-center gap-1 text-[11px] text-rose-300">
                      <XCircle className="w-3.5 h-3.5" />
                      {t.resolve.unreachable} {item.url_status ?? ""}
                    </span>
                  )}
                </div>

                <div className="flex items-center gap-1.5">
                  {(item.download_url || item.source_url) && (
                    <button
                      onClick={() =>
                        api.openUrl(item.download_url || item.source_url)
                      }
                      className="btn-secondary inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[11.5px]"
                    >
                      <ExternalLink className="w-3 h-3" />
                      {t.resolve.openBtn}
                    </button>
                  )}
                  <button
                    onClick={() => verifyOne(item)}
                    disabled={
                      busyId === item.id ||
                      (!item.download_url && !item.source_url)
                    }
                    className="btn-secondary px-2.5 py-1.5 rounded-lg text-[11.5px] disabled:opacity-40"
                  >
                    {t.resolve.verifyBtn}
                  </button>
                  <button
                    onClick={() => resolveOne(item)}
                    disabled={busyId === item.id}
                    className="btn-primary inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg text-[11.5px] disabled:opacity-50"
                  >
                    {busyId === item.id ? (
                      <Loader2 className="w-3 h-3 animate-spin" />
                    ) : (
                      <Wand2 className="w-3 h-3" />
                    )}
                    {t.resolve.resolveBtn}
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-3 gap-2.5 text-[12px]">
                <label className="block">
                  <span className="text-[11px] text-slate-500 block mb-1">
                    {t.resolve.installType}
                  </span>
                  <select
                    value={item.install_type}
                    onChange={(e) =>
                      updateOne({
                        ...item,
                        install_type: e.target.value as InstallType,
                      })
                    }
                    className="input-field w-full px-2.5 py-1.5 rounded-lg"
                  >
                    <option value="winget">{t.resolve.optWinget}</option>
                    <option value="scoop">{t.resolve.optScoop}</option>
                    <option value="github">{t.resolve.optGithub}</option>
                    <option value="direct_url">{t.resolve.optDirectUrl}</option>
                    <option value="manual">{t.resolve.optManual}</option>
                  </select>
                </label>

                <label className="block">
                  <span className="text-[11px] text-slate-500 block mb-1">
                    {t.resolve.idOrRepo}
                  </span>
                  <input
                    value={
                      item.install_type === "winget"
                        ? item.winget_id
                        : item.github_repo
                    }
                    onChange={(e) =>
                      item.install_type === "winget"
                        ? updateOne({ ...item, winget_id: e.target.value })
                        : updateOne({ ...item, github_repo: e.target.value })
                    }
                    placeholder={
                      item.install_type === "winget"
                        ? t.resolve.idPlaceholderWinget
                        : t.resolve.idPlaceholderRepo
                    }
                    className="input-field w-full px-2.5 py-1.5 rounded-lg font-mono text-[11.5px]"
                  />
                </label>

                <label className="block">
                  <span className="text-[11px] text-slate-500 block mb-1">
                    {t.resolve.homepage}
                  </span>
                  <input
                    value={item.source_url}
                    onChange={(e) =>
                      updateOne({ ...item, source_url: e.target.value })
                    }
                    placeholder="https://..."
                    className="input-field w-full px-2.5 py-1.5 rounded-lg font-mono text-[11.5px]"
                  />
                </label>
              </div>

              <label className="block text-[12px]">
                <span className="text-[11px] text-slate-500 block mb-1">
                  {t.resolve.directUrl}
                </span>
                <input
                  value={item.download_url}
                  onChange={(e) =>
                    updateOne({ ...item, download_url: e.target.value })
                  }
                  placeholder={t.resolve.directUrlPlaceholder}
                  className="input-field w-full px-2.5 py-1.5 rounded-lg font-mono text-[11.5px]"
                />
              </label>

              {item.ai_reason && (
                <div className="text-[11.5px] text-amber-200/90 bg-amber-500/[0.08] border border-amber-400/20 rounded-lg px-3 py-2">
                  {t.resolve.aiNotePrefix}
                  {item.ai_reason}
                </div>
              )}

              {logs[item.id] && logs[item.id].length > 0 && (
                <div className="text-[11px] font-mono text-slate-400 bg-black/35 border border-white/[0.06] rounded-lg px-3 py-2 space-y-0.5">
                  {logs[item.id].map((line, i) => (
                    <div key={i}>› {line}</div>
                  ))}
                </div>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
