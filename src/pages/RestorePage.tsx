import { useEffect, useState } from "react";
import {
  AlertTriangle,
  Download,
  ExternalLink,
  FolderOpen,
  GitPullRequest,
  Play,
} from "lucide-react";
import { api } from "../api/tauri";
import { CheckMark } from "../components/Badge";
import { useI18n } from "../i18n";
import type { RestorePlanItem, RestoreProgressEvent } from "../types";

export function RestorePage() {
  const { t } = useI18n();
  const [plan, setPlan] = useState<RestorePlanItem[]>([]);
  const [progress, setProgress] = useState<Record<string, RestoreProgressEvent>>({});
  const [statusMsg, setStatusMsg] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    api.onRestoreProgress((evt) => {
      setProgress((prev) => ({ ...prev, [evt.id]: evt }));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      unlisten?.();
    };
  }, []);

  const pullLatest = async () => {
    setBusy(true);
    setStatusMsg("");
    try {
      await api.gitInitOrClone();
      const out = await api.gitPull();
      setStatusMsg(t.restore.pullSuccess(out));
    } catch (e) {
      setStatusMsg(t.restore.pullFail(String(e)));
    } finally {
      setBusy(false);
    }
  };

  const loadPlan = async () => {
    setBusy(true);
    setStatusMsg("");
    try {
      const items = await api.getRestorePlan();
      setPlan(items);
      setStatusMsg(t.restore.planReady(items.length));
    } catch (e) {
      setStatusMsg(t.restore.planFail(String(e)));
    } finally {
      setBusy(false);
    }
  };

  const toggleItem = (id: string) => {
    setPlan((prev) =>
      prev.map((p) => (p.id === id ? { ...p, selected: !p.selected } : p))
    );
  };

  const execute = async () => {
    const selectedItems = plan.filter((p) => p.selected);
    const ids = selectedItems.map((p) => p.id);
    if (ids.length === 0) return;
    const warnedCount = selectedItems.filter((p) => Boolean(p.warning)).length;
    if (
      warnedCount > 0 &&
      !window.confirm(t.restore.confirmWarnings(warnedCount))
    ) {
      return;
    }
    setBusy(true);
    setProgress({});
    setStatusMsg(t.restore.executing);
    try {
      const summary = await api.runRestore(ids);
      setStatusMsg(summary);
    } catch (e) {
      setStatusMsg(t.restore.executeFail(String(e)));
    } finally {
      setBusy(false);
    }
  };

  const selectedCount = plan.filter((p) => p.selected).length;
  const allSelected = plan.length > 0 && selectedCount === plan.length;

  const toggleAll = () => {
    const next = !allSelected;
    setPlan((prev) => prev.map((p) => ({ ...p, selected: next })));
  };

  const selectActionableOnly = () => {
    setPlan((prev) =>
      prev.map((p) => ({
        ...p,
        selected: p.action !== "skip" && p.action !== "manual" && !p.warning,
      }))
    );
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-white">
            {t.restore.title}
          </h1>
          <p className="text-[12.5px] text-slate-400 mt-0.5">
            {t.restore.subtitle}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <button
            onClick={() => api.openDownloadsDir().catch((e) => setStatusMsg(String(e)))}
            className="btn-secondary inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] font-medium"
          >
            <FolderOpen className="w-3.5 h-3.5 text-slate-400" />
            {t.restore.openDownloadsBtn}
          </button>
          <button
            onClick={pullLatest}
            disabled={busy}
            className="btn-secondary inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] font-medium disabled:opacity-50"
          >
            <GitPullRequest className="w-3.5 h-3.5" />
            {t.restore.pullBtn}
          </button>
          <button
            onClick={loadPlan}
            disabled={busy}
            className="btn-primary inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] disabled:opacity-50"
          >
            <Download className="w-3.5 h-3.5" />
            {t.restore.planBtn}
          </button>
          <button
            onClick={execute}
            disabled={busy || selectedCount === 0}
            className="btn-emerald inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg text-[12px] disabled:opacity-50"
          >
            <Play className="w-3.5 h-3.5" />
            {t.restore.executeBtn(selectedCount)}
          </button>
        </div>
      </div>

      {statusMsg && (
        <div className="text-[12px] text-sky-200 surface-card rounded-xl px-4 py-2.5">
          {statusMsg}
        </div>
      )}

      {plan.length === 0 ? (
        <div className="surface-card rounded-2xl p-14 text-center">
          <div className="w-12 h-12 rounded-2xl bg-emerald-500/10 border border-emerald-400/20 flex items-center justify-center mx-auto mb-3.5">
            <Download className="w-5 h-5 text-emerald-400" />
          </div>
          <div className="text-[13px] text-slate-400 max-w-md mx-auto">
            {t.restore.emptyState}
          </div>
        </div>
      ) : (
        <div className="space-y-2.5">
          <div className="flex flex-wrap items-center justify-end gap-2">
            <button
              onClick={selectActionableOnly}
              className="btn-secondary px-3 py-1.5 rounded-lg text-[11.5px] font-medium"
            >
              {t.restore.selectActionable}
            </button>
            <button
              onClick={toggleAll}
              className="btn-secondary inline-flex items-center gap-2 px-3 py-1.5 rounded-lg text-[11.5px] font-medium"
            >
              <CheckMark checked={allSelected} tone="emerald" />
              {allSelected ? t.restore.deselectAll : t.restore.selectAll}
            </button>
          </div>
          <div className="surface-group rounded-2xl overflow-hidden divide-y divide-white/[0.045]">
          {plan.map((item) => {
            const prog = progress[item.id];
            return (
              <div
                key={item.id}
                onClick={() => toggleItem(item.id)}
                className={`group px-4 py-3 cursor-pointer transition-colors space-y-2 ${
                  item.selected
                    ? "bg-emerald-500/[0.065] hover:bg-emerald-500/[0.095]"
                    : "hover:bg-white/[0.03]"
                }`}
              >
                <div className="flex items-start justify-between gap-3">
                  <div className="flex items-start gap-3 min-w-0 flex-1">
                    <div className="mt-0.5">
                      <CheckMark checked={item.selected} tone="emerald" />
                    </div>
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2 flex-wrap">
                        <span className="text-[13px] font-medium text-slate-100">
                          {item.name}
                        </span>
                        <span className="text-[10.5px] px-1.5 py-0.5 rounded-full bg-white/[0.05] border border-white/[0.08] text-slate-300 font-mono">
                          {item.action}
                        </span>
                        <span className="text-[11px] text-slate-500">
                          {item.current_state}
                        </span>
                      </div>
                      <div className="text-[11px] text-slate-500 mt-0.5 font-mono truncate">
                        {item.detail}
                      </div>
                      {item.warning && (
                        <div className="inline-flex items-center gap-1.5 mt-1.5 text-[11px] text-amber-300 bg-amber-500/10 border border-amber-400/20 rounded-md px-2 py-0.5">
                          <AlertTriangle className="w-3 h-3 shrink-0" />
                          <span>{item.warning}</span>
                        </div>
                      )}
                    </div>
                  </div>
                  <div className="flex items-center gap-1.5 shrink-0">
                    {prog?.file_path && (
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          api.revealFile(prog.file_path!).catch(() => {});
                        }}
                        className="btn-secondary inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11px]"
                      >
                        <FolderOpen className="w-3 h-3" />
                        {t.restore.showFileBtn}
                      </button>
                    )}
                    {item.url && (
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          api.openUrl(item.url!).catch(() => {});
                        }}
                        className="btn-secondary inline-flex items-center gap-1 px-2 py-1 rounded-md text-[11px]"
                      >
                        <ExternalLink className="w-3 h-3" />
                        {t.restore.openLinkBtn}
                      </button>
                    )}
                  </div>
                </div>

                {prog && (
                  <div className="space-y-1 pl-7">
                    <div className="w-full h-1.5 bg-white/[0.06] rounded-full overflow-hidden">
                      <div
                        className={`h-full rounded-full transition-all duration-200 ${
                          prog.error
                            ? "bg-rose-500"
                            : "bg-gradient-to-r from-emerald-500 to-teal-300"
                        }`}
                        style={{ width: `${prog.percent}%` }}
                      />
                    </div>
                    <div
                      className={`text-[11px] ${
                        prog.error ? "text-rose-300" : "text-slate-300"
                      }`}
                    >
                      {prog.message}
                    </div>
                  </div>
                )}
              </div>
            );
          })}
          </div>
        </div>
      )}
    </div>
  );
}
