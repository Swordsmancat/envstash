import { useState } from "react";
import {
  AlertTriangle,
  FileCode2,
  GitCommitHorizontal,
  ShieldCheck,
  Upload,
} from "lucide-react";
import { api } from "../api/tauri";
import { CheckMark } from "../components/Badge";
import { useI18n } from "../i18n";
import type { ExportSummary, ScanResult, SecretFinding } from "../types";

interface SyncPageProps {
  scan: ScanResult | null;
  onRefreshGit: () => void;
}

export function SyncPage({ scan, onRefreshGit }: SyncPageProps) {
  const { t } = useI18n();
  const [findings, setFindings] = useState<SecretFinding[] | null>(null);
  const [skipFiles, setSkipFiles] = useState<Record<string, boolean>>({});
  const [preview, setPreview] = useState<string>("");
  const [commitMsg, setCommitMsg] = useState(t.sync.defaultCommitMsg);
  const [statusMsg, setStatusMsg] = useState<string>("");
  const [exportSummary, setExportSummary] = useState<ExportSummary | null>(null);
  const [busy, setBusy] = useState(false);

  const runSecretScan = async () => {
    if (!scan) return;
    setBusy(true);
    try {
      const res = await api.scanSecrets(scan.skills, scan.configs);
      setFindings(res);
      const defaults: Record<string, boolean> = {};
      for (const f of res) {
        defaults[f.file_path] = true;
      }
      setSkipFiles(defaults);
      const toml = await api.previewManifest(
        scan.software.filter((s) => s.selected),
        scan.skills.filter((s) => s.selected),
        scan.vscode_extensions,
        scan.configs.filter((c) => c.selected)
      );
      setPreview(toml);
      setStatusMsg(
        res.length === 0
          ? t.sync.checkPassedMsg
          : t.sync.checkWarningMsg(res.length)
      );
    } catch (e) {
      setStatusMsg(`${t.sync.checkFailPrefix}${String(e)}`);
    } finally {
      setBusy(false);
    }
  };

  const doExport = async (withPush: boolean) => {
    if (!scan) return;
    setBusy(true);
    setStatusMsg("");
    try {
      // Clone/init first so an existing remote README or initial commit is pulled cleanly
      if (withPush) {
        await api.gitInitOrClone();
      }
      const skipped = Object.entries(skipFiles)
        .filter(([, skip]) => skip)
        .map(([path]) => path);
      const summary = await api.exportToRepo(
        scan.software,
        scan.skills,
        scan.vscode_extensions,
        scan.configs,
        skipped
      );
      setExportSummary(summary);
      if (withPush) {
        const gitOut = await api.gitCommitPush(commitMsg, true);
        setStatusMsg(t.sync.exportPushSuccess(gitOut));
      } else {
        setStatusMsg(t.sync.exportSuccess(summary.manifest_path));
      }
      onRefreshGit();
    } catch (e) {
      setStatusMsg(`${t.sync.actionFailPrefix}${String(e)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-end justify-between gap-3">
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-white">
            {t.sync.title}
          </h1>
          <p className="text-[12.5px] text-slate-400 mt-0.5">{t.sync.subtitle}</p>
        </div>
        <button
          onClick={runSecretScan}
          disabled={!scan || busy}
          className="btn-secondary inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg text-[12px] font-medium disabled:opacity-50"
        >
          <ShieldCheck className="w-4 h-4 text-emerald-400" />
          {t.sync.checkBtn}
        </button>
      </div>

      {!scan ? (
        <div className="surface-card rounded-2xl p-12 text-center">
          <div className="w-11 h-11 rounded-2xl bg-emerald-500/10 border border-emerald-400/20 flex items-center justify-center mx-auto mb-3">
            <ShieldCheck className="w-5 h-5 text-emerald-400" />
          </div>
          <div className="text-[13px] text-slate-400">{t.sync.emptyState}</div>
        </div>
      ) : (
        <>
          {findings !== null && (
            <div
              className={`rounded-2xl border overflow-hidden ${
                findings.length === 0
                  ? "bg-emerald-500/[0.07] border-emerald-400/20"
                  : "bg-amber-500/[0.07] border-amber-400/25"
              }`}
            >
              <div className="px-4 py-3 flex items-center gap-2 text-[13px] font-medium">
                {findings.length === 0 ? (
                  <>
                    <ShieldCheck className="w-4 h-4 text-emerald-400" />
                    <span className="text-emerald-200">{t.sync.noSecrets}</span>
                  </>
                ) : (
                  <>
                    <AlertTriangle className="w-4 h-4 text-amber-400" />
                    <span className="text-amber-200">
                      {t.sync.secretsFound(findings.length)}
                    </span>
                  </>
                )}
              </div>
              {findings.length > 0 && (
                <div className="divide-y divide-white/[0.05] border-t border-white/[0.06]">
                  {findings.map((f) => {
                    const checked = Boolean(skipFiles[f.file_path]);
                    return (
                      <div
                        key={f.id}
                        onClick={() =>
                          setSkipFiles((prev) => ({
                            ...prev,
                            [f.file_path]: !checked,
                          }))
                        }
                        className="group flex items-center justify-between gap-3 px-4 py-2.5 text-[12px] cursor-pointer hover:bg-black/20"
                      >
                        <div className="min-w-0">
                          <div className="text-amber-200 font-medium">
                            [{f.severity.toUpperCase()}] {f.rule} · {f.item_label}
                          </div>
                          <div className="text-slate-400 font-mono text-[11px] truncate mt-0.5">
                            {f.file_path}
                            {f.line > 0 ? `:${f.line}` : ""} ({f.snippet})
                          </div>
                        </div>
                        <span className="inline-flex items-center gap-2 text-slate-300 shrink-0">
                          <CheckMark checked={checked} tone="sky" />
                          {t.sync.skip}
                        </span>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          )}

          {preview && (
            <div className="surface-card rounded-2xl overflow-hidden">
              <div className="px-4 py-2.5 border-b border-white/[0.06] flex items-center gap-2 text-[12px] font-medium text-slate-200">
                <FileCode2 className="w-4 h-4 text-sky-400" />
                {t.sync.manifestPreview}
              </div>
              <pre className="max-h-72 overflow-auto text-[11px] font-mono text-slate-300 bg-black/35 p-4 whitespace-pre-wrap leading-relaxed">
                {preview}
              </pre>
            </div>
          )}

          <div className="surface-card rounded-2xl p-5 space-y-4">
            <label className="block text-[12px]">
              <span className="text-slate-400 block mb-1.5 font-medium">
                {t.sync.commitMsgLabel}
              </span>
              <input
                value={commitMsg}
                onChange={(e) => setCommitMsg(e.target.value)}
                className="input-field w-full px-3 py-2 rounded-lg text-[12.5px] font-mono"
              />
            </label>
            <div className="flex flex-wrap gap-2.5">
              <button
                onClick={() => doExport(false)}
                disabled={busy}
                className="btn-secondary inline-flex items-center gap-1.5 px-4 py-2 rounded-lg text-[12px] font-medium disabled:opacity-50"
              >
                <GitCommitHorizontal className="w-4 h-4" />
                {t.sync.exportOnlyBtn}
              </button>
              <button
                onClick={() => doExport(true)}
                disabled={busy}
                className="btn-primary inline-flex items-center gap-1.5 px-4 py-2 rounded-lg text-[12px] disabled:opacity-50"
              >
                <Upload className="w-4 h-4" />
                {t.sync.exportPushBtn}
              </button>
            </div>

            {exportSummary && (
              <div className="text-[12px] text-slate-300 bg-black/30 border border-white/[0.07] rounded-xl px-4 py-2.5 tabular-nums">
                {t.sync.exportSummary(
                  exportSummary.software_count,
                  exportSummary.skill_count,
                  exportSummary.extension_count,
                  exportSummary.config_count,
                  exportSummary.skipped_secret_files
                )}
              </div>
            )}

            {statusMsg && (
              <pre className="text-[11.5px] font-mono text-emerald-300 bg-black/40 border border-white/[0.07] rounded-xl p-3.5 whitespace-pre-wrap">
                {statusMsg}
              </pre>
            )}
          </div>
        </>
      )}
    </div>
  );
}
