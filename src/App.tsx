import { useCallback, useEffect, useRef, useState } from "react";
import {
  DownloadCloud,
  LayoutDashboard,
  ScanSearch,
  Settings,
  ShieldCheck,
  Sparkles,
  X,
} from "lucide-react";
import { api } from "./api/tauri";
import { BrandMark } from "./components/Badge";
import { I18nProvider, useI18n } from "./i18n";
import { Overview, type NavTab } from "./pages/Overview";
import { ResolvePage } from "./pages/ResolvePage";
import { RestorePage } from "./pages/RestorePage";
import { ScanPage } from "./pages/ScanPage";
import { SettingsPage } from "./pages/SettingsPage";
import { SyncPage } from "./pages/SyncPage";
import type {
  GitStatus,
  Language,
  LocalSettings,
  ScanResult,
  ToolsAvailable,
} from "./types";

function detectBrowserLanguage(): Language {
  const nav = navigator.language?.toLowerCase() ?? "zh";
  return nav.startsWith("zh") ? "zh" : "en";
}

export default function App() {
  const [lang, setLang] = useState<Language>(detectBrowserLanguage);
  const [settings, setSettings] = useState<LocalSettings | null>(null);

  const handleLanguageChange = useCallback(
    async (next: Language) => {
      setLang(next);
      if (settings) {
        const updated = { ...settings, language: next };
        setSettings(updated);
        try {
          await api.saveSettings(updated);
        } catch {
          // Non-fatal
        }
      }
    },
    [settings]
  );

  return (
    <I18nProvider lang={lang} setLang={handleLanguageChange}>
      <AppShell
        settings={settings}
        setSettings={setSettings}
        setLangState={setLang}
        onLanguageChange={handleLanguageChange}
      />
    </I18nProvider>
  );
}

function AppShell({
  settings,
  setSettings,
  setLangState,
  onLanguageChange,
}: {
  settings: LocalSettings | null;
  setSettings: (s: LocalSettings) => void;
  setLangState: (l: Language) => void;
  onLanguageChange: (l: Language) => void;
}) {
  const { lang, t } = useI18n();
  const [tab, setTab] = useState<NavTab>("overview");
  const [tools, setTools] = useState<ToolsAvailable | null>(null);
  const [gitStatus, setGitStatus] = useState<GitStatus | null>(null);
  const [scan, setScan] = useState<ScanResult | null>(null);
  const [icons, setIcons] = useState<Record<string, string>>({});
  const [scanning, setScanning] = useState(false);
  const [error, setError] = useState<string>("");
  const loadingIconPaths = useRef<Set<string>>(new Set());

  const selectedSwCount = scan ? scan.software.filter((s) => s.selected).length : 0;
  const totalSelectedCount = scan
    ? selectedSwCount +
      scan.skills.filter((s) => s.selected).length +
      scan.configs.filter((c) => c.selected).length
    : 0;

  const navItems: {
    id: NavTab;
    label: string;
    icon: React.ReactNode;
    badge?: number;
  }[] = [
    { id: "overview", label: t.nav.overview, icon: <LayoutDashboard className="w-4 h-4" /> },
    {
      id: "scan",
      label: t.nav.scan,
      icon: <ScanSearch className="w-4 h-4" />,
      badge: totalSelectedCount > 0 ? totalSelectedCount : undefined,
    },
    {
      id: "resolve",
      label: t.nav.resolve,
      icon: <Sparkles className="w-4 h-4" />,
      badge: selectedSwCount > 0 ? selectedSwCount : undefined,
    },
    { id: "sync", label: t.nav.sync, icon: <ShieldCheck className="w-4 h-4" /> },
    { id: "restore", label: t.nav.restore, icon: <DownloadCloud className="w-4 h-4" /> },
    { id: "settings", label: t.nav.settings, icon: <Settings className="w-4 h-4" /> },
  ];

  const refreshGit = useCallback(async () => {
    try {
      setGitStatus(await api.gitStatus());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    (async () => {
      try {
        const [s, tl, g, draft] = await Promise.all([
          api.getSettings(),
          api.detectTools(),
          api.gitStatus(),
          api.loadDraft(),
        ]);
        setSettings(s);
        if (s.language === "en" || s.language === "zh") {
          setLangState(s.language);
        }
        setTools(tl);
        setGitStatus(g);
        if (draft) {
          setScan(draft);
        }
      } catch (e) {
        setError(`${t.app.initError}${String(e)}`);
      }
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!scan) return;
    const timer = setTimeout(() => {
      api.saveDraft(scan).catch(() => {});
    }, 500);
    return () => clearTimeout(timer);
  }, [scan]);

  const loadIcons = useCallback(async (paths: string[]) => {
    const unique = Array.from(new Set(paths)).filter(
      (p) => p && !loadingIconPaths.current.has(p)
    );
    if (unique.length === 0) return;
    for (const p of unique) loadingIconPaths.current.add(p);

    for (let i = 0; i < unique.length; i += 40) {
      const chunk = unique.slice(i, i + 40);
      try {
        const map = await api.getAppIcons(chunk);
        setIcons((prev) => {
          const next = { ...prev };
          for (const p of chunk) {
            next[p] = map[p] ?? "";
          }
          return next;
        });
      } catch {
        // Ignore icon errors silently so list stays snappy
      }
    }
  }, []);

  const runScan = async () => {
    setScanning(true);
    setError("");
    try {
      const res = await api.scanEnvironment();
      setScan(res);
      setTools(res.tools_available);
    } catch (e) {
      setError(`${t.app.scanError}${String(e)}`);
    } finally {
      setScanning(false);
    }
  };

  return (
    <div className="h-screen w-screen flex app-canvas text-slate-100 overflow-hidden">
      {/* Sidebar */}
      <aside className="w-[232px] shrink-0 bg-[#0d1017]/95 border-r border-white/[0.06] flex flex-col">
        <div className="px-4 py-4 flex items-center gap-3">
          <BrandMark />
          <div className="min-w-0">
            <div className="text-[14px] font-semibold tracking-tight text-white leading-tight">
              {t.app.name}
            </div>
            <div className="text-[11px] text-slate-500 truncate mt-0.5">
              {t.app.tagline}
            </div>
          </div>
        </div>

        <nav className="flex-1 px-2.5 py-2 space-y-0.5">
          {navItems.map((item) => {
            const active = tab === item.id;
            return (
              <button
                key={item.id}
                onClick={() => setTab(item.id)}
                className={`relative w-full flex items-center justify-between gap-2 px-3 py-2 rounded-lg text-[13px] font-medium transition-all duration-150 ${
                  active
                    ? "bg-white/[0.07] text-white shadow-[inset_0_1px_0_rgba(255,255,255,0.06)]"
                    : "text-slate-400 hover:text-slate-100 hover:bg-white/[0.035]"
                }`}
              >
                {active && (
                  <span className="absolute left-0 top-1/2 -translate-y-1/2 w-[3px] h-4 rounded-r-full bg-sky-400 shadow-[0_0_8px_rgba(56,189,248,0.8)]" />
                )}
                <span className="flex items-center gap-2.5 truncate">
                  <span className={active ? "text-sky-400" : "text-slate-500"}>
                    {item.icon}
                  </span>
                  <span className="truncate">{item.label}</span>
                </span>
                {item.badge !== undefined && (
                  <span
                    className={`px-1.5 py-0.25 text-[10px] font-medium rounded-full tabular-nums ${
                      active
                        ? "bg-sky-500/20 text-sky-300"
                        : "bg-white/[0.06] text-slate-400"
                    }`}
                  >
                    {item.badge}
                  </span>
                )}
              </button>
            );
          })}
        </nav>

        <div className="p-3 border-t border-white/[0.06] space-y-2.5">
          {/* Segmented language toggle */}
          <div className="grid grid-cols-2 p-0.5 rounded-lg bg-black/35 border border-white/[0.07]">
            <button
              onClick={() => onLanguageChange("zh")}
              className={`py-1 rounded-md text-[11px] font-medium transition ${
                lang === "zh"
                  ? "bg-white/[0.11] text-white shadow-sm"
                  : "text-slate-500 hover:text-slate-300"
              }`}
            >
              中文
            </button>
            <button
              onClick={() => onLanguageChange("en")}
              className={`py-1 rounded-md text-[11px] font-medium transition ${
                lang === "en"
                  ? "bg-white/[0.11] text-white shadow-sm"
                  : "text-slate-500 hover:text-slate-300"
              }`}
            >
              EN
            </button>
          </div>
          <div className="text-[10px] text-slate-600 text-center font-mono">
            {t.app.version}
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto">
        <div className="max-w-[1040px] mx-auto px-7 py-6">
          {error && (
            <div className="mb-5 px-4 py-2.5 rounded-xl bg-rose-500/10 border border-rose-400/25 text-xs text-rose-200 flex items-center justify-between gap-3">
              <span className="truncate">{error}</span>
              <button
                onClick={() => setError("")}
                className="text-rose-300 hover:text-white shrink-0"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </div>
          )}

          {tab === "overview" && (
            <Overview
              tools={tools}
              gitStatus={gitStatus}
              scan={scan}
              scanning={scanning}
              onScan={runScan}
              onRefreshGit={refreshGit}
              onNavigate={setTab}
            />
          )}

          {tab === "scan" && (
            <ScanPage
              scan={scan}
              scanning={scanning}
              icons={icons}
              onLoadIcons={loadIcons}
              onScan={runScan}
              onUpdateSoftware={(software) =>
                scan && setScan({ ...scan, software })
              }
              onUpdateSkills={(skills) => scan && setScan({ ...scan, skills })}
              onUpdateConfigs={(configs) => scan && setScan({ ...scan, configs })}
              onUpdateExtensions={(vscode_extensions) =>
                scan && setScan({ ...scan, vscode_extensions })
              }
              onGoSettings={() => setTab("settings")}
              onGoResolve={() => setTab("resolve")}
            />
          )}

          {tab === "resolve" && (
            <ResolvePage
              software={scan?.software ?? []}
              settings={settings}
              icons={icons}
              onLoadIcons={loadIcons}
              onUpdateSoftware={(software) =>
                scan && setScan({ ...scan, software })
              }
            />
          )}

          {tab === "sync" && <SyncPage scan={scan} onRefreshGit={refreshGit} />}

          {tab === "restore" && <RestorePage />}

          {tab === "settings" && settings && (
            <SettingsPage
              settings={settings}
              onLanguageChange={onLanguageChange}
              onSaved={(s) => {
                setSettings(s);
                setLangState(s.language);
                refreshGit();
              }}
            />
          )}
        </div>
      </main>
    </div>
  );
}
