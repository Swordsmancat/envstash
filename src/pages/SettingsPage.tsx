import { useEffect, useState } from "react";
import { FolderOpen, Loader2, Plus, RefreshCw, Save, Sparkles, Trash2 } from "lucide-react";
import { api } from "../api/tauri";
import { ToggleSwitch } from "../components/Badge";
import { useI18n } from "../i18n";
import type { Language, LocalSettings } from "../types";

interface SettingsPageProps {
  settings: LocalSettings;
  onSaved: (s: LocalSettings) => void;
  onLanguageChange: (lang: Language) => void;
}

export function SettingsPage({
  settings,
  onSaved,
  onLanguageChange,
}: SettingsPageProps) {
  const { t } = useI18n();
  const [form, setForm] = useState<LocalSettings>(settings);
  const [msg, setMsg] = useState("");
  const [saving, setSaving] = useState(false);
  const [detecting, setDetecting] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [fetchingModels, setFetchingModels] = useState(false);
  const [modelsMsg, setModelsMsg] = useState<{ ok: boolean; text: string } | null>(null);
  const [testingGit, setTestingGit] = useState(false);
  const [gitMsg, setGitMsg] = useState<{ ok: boolean; text: string } | null>(null);

  const runGitTestAndInit = async () => {
    setTestingGit(true);
    setGitMsg(null);
    try {
      const checkOut = await api.gitTestRemote(form.repo_url);
      await api.saveSettings(form);
      onSaved(form);
      const initOut = await api.gitInitOrClone();
      setGitMsg({ ok: true, text: `${checkOut} · ${initOut}` });
    } catch (e) {
      setGitMsg({ ok: false, text: `${t.settings.gitTestFailPrefix}${String(e)}` });
    } finally {
      setTestingGit(false);
    }
  };

  const runFetchModels = async () => {
    setFetchingModels(true);
    setModelsMsg(null);
    try {
      const list = await api.fetchAiModels(form.ai.base_url, form.ai.api_key);
      setModels(list);
      if (list.length === 0) {
        setModelsMsg({ ok: false, text: t.settings.modelsEmpty });
      } else {
        setModelsMsg({ ok: true, text: t.settings.modelsFound(list.length) });
        if (!form.ai.model.trim() || !list.includes(form.ai.model.trim())) {
          setForm((prev) => ({ ...prev, ai: { ...prev.ai, model: list[0] } }));
        }
      }
    } catch (e) {
      setModelsMsg({ ok: false, text: `${t.settings.modelsFailPrefix}${String(e)}` });
    } finally {
      setFetchingModels(false);
    }
  };

  const runAutoDetect = async () => {
    setDetecting(true);
    setMsg("");
    try {
      const found = await api.autoDiscoverDirs();
      setForm((prev) => ({
        ...prev,
        downloads_dir: prev.downloads_dir || found.downloads_dir,
        portable_dirs: found.portable_dirs,
        skill_dirs: found.skill_dirs,
      }));
      setMsg(
        t.settings.autoDetectDone(
          found.portable_dirs.length,
          found.skill_dirs.length
        )
      );
    } catch (e) {
      setMsg(String(e));
    } finally {
      setDetecting(false);
    }
  };

  useEffect(() => {
    setForm((prev) => ({ ...prev, language: settings.language }));
  }, [settings.language]);

  const save = async () => {
    setSaving(true);
    setMsg("");
    try {
      await api.saveSettings(form);
      onSaved(form);
      setMsg(t.settings.savedMsg);
    } catch (e) {
      setMsg(`${t.settings.saveFailPrefix}${String(e)}`);
    } finally {
      setSaving(false);
    }
  };

  const addPortableDir = async () => {
    const dir = await api.pickDirectory(t.settings.pickPortableTitle);
    if (dir && !form.portable_dirs.includes(dir)) {
      setForm({ ...form, portable_dirs: [...form.portable_dirs, dir] });
    }
  };

  const addSkillDir = async () => {
    const dir = await api.pickDirectory(t.settings.pickSkillTitle);
    if (dir && !form.skill_dirs.includes(dir)) {
      setForm({ ...form, skill_dirs: [...form.skill_dirs, dir] });
    }
  };

  return (
    <div className="space-y-5 max-w-3xl">
      <div className="flex items-end justify-between gap-3">
        <div>
          <h1 className="text-[20px] font-semibold tracking-tight text-white">
            {t.settings.title}
          </h1>
          <p className="text-[12.5px] text-slate-400 mt-0.5">
            {t.settings.subtitle}
          </p>
        </div>
        <button
          onClick={save}
          disabled={saving}
          className="btn-primary inline-flex items-center gap-1.5 px-4 py-2 rounded-lg text-[12px] disabled:opacity-50 shrink-0"
        >
          <Save className="w-3.5 h-3.5" />
          {t.settings.saveBtn}
        </button>
      </div>

      {msg && (
        <div className="text-[12px] text-emerald-300 bg-emerald-500/[0.08] border border-emerald-400/25 rounded-xl px-4 py-2.5">
          {msg}
        </div>
      )}

      {/* Language */}
      <section className="surface-card rounded-2xl p-5 flex items-center justify-between gap-4">
        <div>
          <h2 className="text-[13.5px] font-semibold text-white">
            {t.settings.languageSection}
          </h2>
          <p className="text-[11.5px] text-slate-500 mt-0.5">
            {t.settings.languageLabel}
          </p>
        </div>
        <select
          value={form.language}
          onChange={(e) => {
            const lang = e.target.value as Language;
            setForm({ ...form, language: lang });
            onLanguageChange(lang);
          }}
          className="input-field px-3 py-2 rounded-lg text-[12.5px] min-w-[180px]"
        >
          <option value="zh">简体中文 (zh-CN)</option>
          <option value="en">English (en-US)</option>
        </select>
      </section>

      {/* Git Repo */}
      <section className="surface-card rounded-2xl p-5 space-y-3.5">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <h2 className="text-[13.5px] font-semibold text-white">
            {t.settings.gitSection}
          </h2>
          <button
            type="button"
            onClick={runGitTestAndInit}
            disabled={testingGit || !form.repo_url.trim()}
            className="btn-secondary inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[11.5px] font-medium disabled:opacity-40"
          >
            {testingGit ? (
              <Loader2 className="w-3 h-3 animate-spin" />
            ) : (
              <RefreshCw className="w-3 h-3 text-sky-400" />
            )}
            {testingGit ? t.settings.testingGitBtn : t.settings.testGitBtn}
          </button>
        </div>
        {gitMsg && (
          <div
            className={`text-[11.5px] rounded-lg px-3 py-2 border ${
              gitMsg.ok
                ? "bg-emerald-500/[0.08] border-emerald-400/20 text-emerald-300"
                : "bg-rose-500/[0.08] border-rose-400/20 text-rose-300"
            }`}
          >
            {gitMsg.text}
          </div>
        )}
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-[12px]">
          <label className="block md:col-span-2">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.repoUrlLabel}
            </span>
            <input
              value={form.repo_url}
              onChange={(e) => setForm({ ...form, repo_url: e.target.value })}
              placeholder="https://github.com/your-name/envstash-sync.git"
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
          <label className="block">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.repoPathLabel}
            </span>
            <div className="flex gap-2">
              <input
                value={form.repo_path}
                onChange={(e) => setForm({ ...form, repo_path: e.target.value })}
                className="input-field flex-1 px-3 py-2 rounded-lg font-mono text-[12px]"
              />
              <button
                onClick={async () => {
                  const dir = await api.pickDirectory(t.settings.pickRepoTitle);
                  if (dir) setForm({ ...form, repo_path: dir });
                }}
                className="btn-secondary px-2.5 rounded-lg"
              >
                <FolderOpen className="w-4 h-4 text-slate-300" />
              </button>
            </div>
          </label>
          <label className="block">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.branchLabel}
            </span>
            <input
              value={form.git_branch}
              onChange={(e) => setForm({ ...form, git_branch: e.target.value })}
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
        </div>
      </section>

      {/* Scan dirs */}
      <section className="surface-card rounded-2xl p-5 space-y-4">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 className="text-[13.5px] font-semibold text-white">
              {t.settings.scanDirsSection}
            </h2>
            <p className="text-[11.5px] text-slate-500 mt-0.5 max-w-lg leading-relaxed">
              {t.settings.scanDirsHint}
            </p>
          </div>
          <button
            onClick={runAutoDetect}
            disabled={detecting}
            className="btn-indigo inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg text-[12px] shrink-0 disabled:opacity-50"
          >
            <Sparkles className={`w-3.5 h-3.5 ${detecting ? "animate-pulse" : ""}`} />
            {detecting ? t.settings.autoDetectingBtn : t.settings.autoDetectBtn}
          </button>
        </div>

        <label className="block text-[12px]">
          <span className="text-[11.5px] text-slate-400 block mb-1.5">
            {t.settings.downloadsLabel}
          </span>
          <div className="flex gap-2">
            <input
              value={form.downloads_dir}
              onChange={(e) => setForm({ ...form, downloads_dir: e.target.value })}
              className="input-field flex-1 px-3 py-2 rounded-lg font-mono text-[12px]"
            />
            <button
              onClick={async () => {
                const dir = await api.pickDirectory(t.settings.pickDownloadsTitle);
                if (dir) setForm({ ...form, downloads_dir: dir });
              }}
              className="btn-secondary px-2.5 rounded-lg"
            >
              <FolderOpen className="w-4 h-4 text-slate-300" />
            </button>
          </div>
        </label>

        <DirList
          label={t.settings.portableDirsLabel}
          addLabel={t.settings.addDir}
          dirs={form.portable_dirs}
          onAdd={addPortableDir}
          onRemove={(d) =>
            setForm({
              ...form,
              portable_dirs: form.portable_dirs.filter((x) => x !== d),
            })
          }
        />

        <DirList
          label={t.settings.skillDirsLabel}
          addLabel={t.settings.addDir}
          dirs={form.skill_dirs}
          onAdd={addSkillDir}
          onRemove={(d) =>
            setForm({
              ...form,
              skill_dirs: form.skill_dirs.filter((x) => x !== d),
            })
          }
        />
      </section>

      {/* OpenAI-compatible AI */}
      <section className="surface-card rounded-2xl p-5 space-y-4">
        <div className="flex items-center justify-between">
          <h2 className="text-[13.5px] font-semibold text-white">
            {t.settings.aiSection}
          </h2>
          <ToggleSwitch
            checked={form.ai.enabled}
            onChange={(enabled) =>
              setForm({ ...form, ai: { ...form.ai, enabled } })
            }
            label={t.settings.enableAi}
          />
        </div>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-[12px]">
          <label className="block md:col-span-2">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.baseUrlLabel}
            </span>
            <input
              value={form.ai.base_url}
              onChange={(e) =>
                setForm({
                  ...form,
                  ai: { ...form.ai, base_url: e.target.value },
                })
              }
              placeholder="https://api.openai.com/v1"
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
          <label className="block">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.apiKeyLabel}
            </span>
            <input
              type="password"
              value={form.ai.api_key}
              onChange={(e) =>
                setForm({
                  ...form,
                  ai: { ...form.ai, api_key: e.target.value },
                })
              }
              placeholder="sk-..."
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
          <label className="block md:col-span-2">
            <div className="flex items-center justify-between mb-1.5">
              <span className="text-[11.5px] text-slate-400">
                {t.settings.modelLabel}
              </span>
              <button
                type="button"
                onClick={runFetchModels}
                disabled={fetchingModels || !form.ai.base_url.trim()}
                className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md bg-white/[0.06] hover:bg-white/[0.11] border border-white/[0.09] text-[11px] font-medium text-sky-300 disabled:opacity-40 transition"
              >
                {fetchingModels ? (
                  <Loader2 className="w-3 h-3 animate-spin" />
                ) : (
                  <RefreshCw className="w-3 h-3" />
                )}
                {fetchingModels
                  ? t.settings.fetchingModelsBtn
                  : t.settings.fetchModelsBtn}
              </button>
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
              {models.length > 0 && (
                <select
                  value={models.includes(form.ai.model) ? form.ai.model : ""}
                  onChange={(e) => {
                    if (e.target.value) {
                      setForm({
                        ...form,
                        ai: { ...form.ai, model: e.target.value },
                      });
                    }
                  }}
                  className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
                >
                  <option value="">{t.settings.selectModelPlaceholder}</option>
                  {models.map((m) => (
                    <option key={m} value={m}>
                      {m}
                    </option>
                  ))}
                </select>
              )}
              <input
                value={form.ai.model}
                onChange={(e) =>
                  setForm({
                    ...form,
                    ai: { ...form.ai, model: e.target.value },
                  })
                }
                placeholder="gpt-4o-mini / deepseek-chat"
                className={`input-field w-full px-3 py-2 rounded-lg font-mono text-[12px] ${
                  models.length === 0 ? "md:col-span-2" : ""
                }`}
              />
            </div>
            {modelsMsg && (
              <div
                className={`text-[11px] mt-1.5 ${
                  modelsMsg.ok ? "text-emerald-300" : "text-rose-300"
                }`}
              >
                {modelsMsg.text}
              </div>
            )}
          </label>
        </div>
      </section>

      {/* Network & GitHub */}
      <section className="surface-card rounded-2xl p-5 space-y-3.5">
        <h2 className="text-[13.5px] font-semibold text-white">
          {t.settings.networkSection}
        </h2>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-[12px]">
          <label className="block">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.githubTokenLabel}
            </span>
            <input
              type="password"
              value={form.github_token}
              onChange={(e) =>
                setForm({ ...form, github_token: e.target.value })
              }
              placeholder="ghp_..."
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
          <label className="block">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.githubMirrorLabel}
            </span>
            <input
              value={form.github_mirror}
              onChange={(e) =>
                setForm({ ...form, github_mirror: e.target.value })
              }
              placeholder={t.settings.githubMirrorPlaceholder}
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
          <label className="block md:col-span-2">
            <span className="text-[11.5px] text-slate-400 block mb-1.5">
              {t.settings.httpProxyLabel}
            </span>
            <input
              value={form.http_proxy}
              onChange={(e) =>
                setForm({ ...form, http_proxy: e.target.value })
              }
              placeholder="http://127.0.0.1:7890"
              className="input-field w-full px-3 py-2 rounded-lg font-mono text-[12px]"
            />
          </label>
        </div>
      </section>
    </div>
  );
}

function DirList({
  label,
  addLabel,
  dirs,
  onAdd,
  onRemove,
}: {
  label: string;
  addLabel: string;
  dirs: string[];
  onAdd: () => void;
  onRemove: (dir: string) => void;
}) {
  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between text-[11.5px]">
        <span className="text-slate-400">{label}</span>
        <button
          onClick={onAdd}
          className="inline-flex items-center gap-1 text-sky-400 hover:text-sky-300 font-medium transition"
        >
          <Plus className="w-3.5 h-3.5" /> {addLabel}
        </button>
      </div>
      {dirs.length > 0 && (
        <div className="surface-group rounded-xl overflow-hidden divide-y divide-white/[0.045]">
          {dirs.map((d) => (
            <div
              key={d}
              className="flex items-center justify-between gap-3 px-3.5 py-2 text-[12px]"
            >
              <span className="font-mono text-slate-200 truncate">{d}</span>
              <button
                onClick={() => onRemove(d)}
                className="text-slate-500 hover:text-rose-400 shrink-0 transition"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
