import type {
  AppearanceReport,
  DeployOptions,
  DeployReport,
  DependencyInfo,
  EngineInfo,
  EnvironmentInfo,
  FuzzySettings,
  Overview,
  ProgressEvent,
  RestartReport,
  Settings,
  SkinSettings,
  StatusInfo,
  SwitchReport,
  UninstallReport,
  ThemePreset,
} from "../types";

/**
 * Browser-only mock backend. Mirrors the Rust core's data shapes, constants and
 * staged progress events so the whole UI can be exercised with `npm run dev`
 * without a Tauri shell. Every constant here must stay in sync with Rust.
 */

export const MOCK_THEME_IDS = [
  "chenwu",
  "songyan",
  "zhehuang",
  "qingci",
  "yingxia",
  "mohui",
  "yuebai",
  "dailan",
  "jiangtan",
  "shuanghua",
  "xuanjin",
  "chabai",
];
export const MOCK_FUZZY_IDS = [
  "zhZ",
  "nL",
  "fH",
  "rL",
  "anAng",
  "enEng",
  "inIng",
  "ianIang",
  "uanUang",
] as const;

const STORAGE_SETTINGS = "niceime.mock.settings.v1";
const STORAGE_STATE = "niceime.mock.state.v1";

const MOCK_THEMES: ThemePreset[] = [
  {
    id: "chenwu",
    name: "晨雾",
    subtitle: "米白纸感 · 柿红点睛",
    isDark: false,
    tokens: {
      background: "#FFFDF8",
      surface: "#F6F0E6",
      text: "#26231E",
      muted: "#8A8175",
      accent: "#C15B3F",
      highlightBg: "#F6E2D7",
      highlightText: "#A8432B",
      border: "#E5DACB",
      preedit: "#B0533A",
      page: "#A39A8C",
      shadow: "rgba(41, 31, 20, 0.16)",
      ibusScheme: "azure",
    },
  },
  {
    id: "songyan",
    name: "松烟",
    subtitle: "深墨绿底 · 暖金高亮",
    isDark: true,
    tokens: {
      background: "#14211D",
      surface: "#1D2E29",
      text: "#F2EDE1",
      muted: "#96A79E",
      accent: "#E3B07A",
      highlightBg: "#2B463D",
      highlightText: "#F8D9A9",
      border: "#31483F",
      preedit: "#E3B07A",
      page: "#7F9389",
      shadow: "rgba(0, 0, 0, 0.38)",
      ibusScheme: "ink",
    },
  },
  {
    id: "zhehuang",
    name: "蔗黄",
    subtitle: "暖蔗糖色 · 琥珀高亮",
    isDark: false,
    tokens: {
      background: "#FFF7E5",
      surface: "#F9EBCD",
      text: "#3B2B16",
      muted: "#957A52",
      accent: "#B6731F",
      highlightBg: "#F2C76F",
      highlightText: "#4A2D0A",
      border: "#E8D2A3",
      preedit: "#9A5B12",
      page: "#B29A70",
      shadow: "rgba(73, 48, 10, 0.16)",
      ibusScheme: "luna",
    },
  },
  {
    id: "qingci",
    name: "青瓷",
    subtitle: "雨过天青 · 温润如玉",
    isDark: false,
    tokens: {
      background: "#F5FBF7",
      surface: "#E7F3ED",
      text: "#1F3A32",
      muted: "#6B877D",
      accent: "#2C7A65",
      highlightBg: "#D3ECE1",
      highlightText: "#185E4C",
      border: "#C8DFD6",
      preedit: "#236B58",
      page: "#7B978D",
      shadow: "rgba(21, 55, 44, 0.14)",
      ibusScheme: "aqua",
    },
  },
  {
    id: "yingxia",
    name: "樱霞",
    subtitle: "浅樱粉调 · 温柔酒红",
    isDark: false,
    tokens: {
      background: "#FFF9F8",
      surface: "#FBECEE",
      text: "#3D2A31",
      muted: "#957882",
      accent: "#B24A66",
      highlightBg: "#F6DADD",
      highlightText: "#9C3350",
      border: "#EED6DA",
      preedit: "#A03D58",
      page: "#B1949C",
      shadow: "rgba(80, 35, 48, 0.14)",
      ibusScheme: "luna",
    },
  },
  {
    id: "mohui",
    name: "墨灰",
    subtitle: "极简黑白 · 纸墨分明",
    isDark: true,
    tokens: {
      background: "#1E1E21",
      surface: "#2A2A2E",
      text: "#F2EFE8",
      muted: "#A19D95",
      accent: "#E7DFCF",
      highlightBg: "#EAE5DA",
      highlightText: "#1C1C1F",
      border: "#38383E",
      preedit: "#D8CFBE",
      page: "#858178",
      shadow: "rgba(0, 0, 0, 0.42)",
      ibusScheme: "ink",
    },
  },
  {
    id: "yuebai",
    name: "月白",
    subtitle: "macOS 通透风 · 晴空蓝高亮",
    isDark: false,
    tokens: {
      background: "#F5F5F7",
      surface: "#E8E8ED",
      text: "#1D1D1F",
      muted: "#86868B",
      accent: "#007AFF",
      highlightBg: "#007AFF",
      highlightText: "#FFFFFF",
      border: "#D2D2D7",
      preedit: "#0066CC",
      page: "#8E8E93",
      shadow: "rgba(20, 28, 42, 0.18)",
      ibusScheme: "azure",
    },
  },
  {
    id: "dailan",
    name: "黛蓝",
    subtitle: "深邃黛蓝 · 香槟金高亮",
    isDark: true,
    tokens: {
      background: "#0F1826",
      surface: "#172335",
      text: "#EEF3FA",
      muted: "#8CA0BC",
      accent: "#D9B36C",
      highlightBg: "#243B5C",
      highlightText: "#F5DDB2",
      border: "#263A57",
      preedit: "#E4C487",
      page: "#7F95B4",
      shadow: "rgba(0, 0, 0, 0.45)",
      ibusScheme: "ink",
    },
  },
  {
    id: "jiangtan",
    name: "绛檀",
    subtitle: "暗绛檀木 · 暖绯高亮",
    isDark: true,
    tokens: {
      background: "#211419",
      surface: "#2C1B22",
      text: "#F7ECE8",
      muted: "#B99AA1",
      accent: "#E0A08C",
      highlightBg: "#472B35",
      highlightText: "#FFD9CE",
      border: "#4A2E39",
      preedit: "#E8B4A4",
      page: "#A88790",
      shadow: "rgba(0, 0, 0, 0.42)",
      ibusScheme: "ink",
    },
  },
  {
    id: "shuanghua",
    name: "霜华",
    subtitle: "冷调霜紫 · 藤萝高亮",
    isDark: false,
    tokens: {
      background: "#F8F7FB",
      surface: "#EFECF6",
      text: "#24212B",
      muted: "#88819A",
      accent: "#6E5BC9",
      highlightBg: "#E6E1F7",
      highlightText: "#4E3BA6",
      border: "#DDD8EC",
      preedit: "#5C49B8",
      page: "#9891AA",
      shadow: "rgba(30, 24, 52, 0.14)",
      ibusScheme: "azure",
    },
  },
  {
    id: "xuanjin",
    name: "玄金",
    subtitle: "玄黑鎏金 · 沉静奢华",
    isDark: true,
    tokens: {
      background: "#15161A",
      surface: "#1E2026",
      text: "#F0EDE6",
      muted: "#9C988E",
      accent: "#C7A76C",
      highlightBg: "#2E2A22",
      highlightText: "#EAD3A7",
      border: "#34322D",
      preedit: "#D6B984",
      page: "#8A867D",
      shadow: "rgba(0, 0, 0, 0.5)",
      ibusScheme: "ink",
    },
  },
  {
    id: "chabai",
    name: "茶白",
    subtitle: "温润奶咖 · 焦糖点睛",
    isDark: false,
    tokens: {
      background: "#FAF7F2",
      surface: "#F1EAE0",
      text: "#2D2822",
      muted: "#918677",
      accent: "#A97142",
      highlightBg: "#EADBC8",
      highlightText: "#74471F",
      border: "#E2D6C4",
      preedit: "#996234",
      page: "#A19686",
      shadow: "rgba(50, 37, 22, 0.15)",
      ibusScheme: "luna",
    },
  },
];

const MOCK_DEPENDENCIES: DependencyInfo[] = [
  {
    id: "rime_deployer",
    name: "Rime 部署工具",
    description: "rime_deployer：编译方案与词库",
    installed: true,
    required: true,
    category: "core",
    packagesDebian: ["librime-bin"],
    packagesRhel: ["librime-tools"],
    detectedPath: "/usr/bin/rime_deployer",
  },
  {
    id: "rime_data",
    name: "Rime 基础数据",
    description: "default.yaml、朙月拼音词库与标点配置",
    installed: true,
    required: true,
    category: "data",
    packagesDebian: ["rime-prelude", "rime-data-luna-pinyin"],
    packagesRhel: ["librime"],
    detectedPath: "/usr/share/rime-data",
  },
  {
    id: "fcitx5",
    name: "Fcitx 5 框架",
    description: "现代化输入法框架，Wayland / X11 均适用",
    installed: true,
    required: true,
    category: "engine",
    packagesDebian: ["fcitx5"],
    packagesRhel: ["fcitx5"],
    detectedPath: "/usr/bin/fcitx5",
  },
  {
    id: "fcitx5_rime",
    name: "Fcitx 5 · Rime",
    description: "Fcitx 5 的中州韵引擎封装",
    installed: true,
    required: true,
    category: "engine",
    packagesDebian: ["fcitx5-rime"],
    packagesRhel: ["fcitx5-rime"],
    detectedPath: "/usr/lib/x86_64-linux-gnu/fcitx5/librime.so",
  },
  {
    id: "ibus",
    name: "IBus 框架",
    description: "GNOME 原生集成，兼容多数桌面环境",
    installed: true,
    required: true,
    category: "engine",
    packagesDebian: ["ibus"],
    packagesRhel: ["ibus"],
    detectedPath: "/usr/bin/ibus-daemon",
  },
  {
    id: "ibus_rime",
    name: "IBus · Rime",
    description: "IBus 的 Rime 输入法引擎",
    installed: true,
    required: true,
    category: "engine",
    packagesDebian: ["ibus-rime"],
    packagesRhel: ["ibus-rime"],
    detectedPath: "/usr/lib/ibus-rime/ibus-engine-rime",
  },
  {
    id: "lua",
    name: "librime-lua 插件",
    description: "为 Rime 提供 Lua 扩展，驱动联想输入",
    installed: true,
    required: true,
    category: "plugin",
    packagesDebian: ["librime-plugin-lua"],
    packagesRhel: ["librime-lua"],
    detectedPath: "/usr/lib/x86_64-linux-gnu/rime-plugins/librime-lua.so",
  },
  {
    id: "opencc",
    name: "OpenCC 简繁数据",
    description: "简体输出所需的 OpenCC 转换数据",
    installed: true,
    required: true,
    category: "data",
    packagesDebian: ["libopencc-data"],
    packagesRhel: ["opencc"],
    detectedPath: "/usr/share/opencc/t2s.json",
  },
];

const MOCK_ENV: EnvironmentInfo = {
  appVersion: "1.0.3",
  distro: {
    id: "ubuntu",
    name: "Ubuntu",
    versionId: "24.04",
    prettyName: "Ubuntu 24.04 LTS",
    family: "debian",
    familyLabel: "Debian 系",
    packageManager: "apt",
    idLike: "debian",
    isFedora: false,
  },
  desktop: "GNOME",
  sessionType: "wayland",
  home: "/home/nice",
  configDir: "/home/nice/.config/niceime",
  sharedRimeDir: "/usr/share/rime-data",
  sharedRimeReady: true,
  rimeDeployer: "/usr/bin/rime_deployer",
  luaAvailable: true,
  openccAvailable: true,
  imConfigAvailable: true,
  pkexecAvailable: true,
  isRoot: false,
  supported: true,
};

function defaultFuzzy(): FuzzySettings {
  return {
    zhZ: false,
    nL: false,
    fH: false,
    rL: false,
    anAng: false,
    enEng: false,
    inIng: false,
    ianIang: false,
    uanUang: false,
  };
}

function defaultSkin(): SkinSettings {
  return {
    preset: "chenwu",
    darkPreset: "songyan",
    followSystemDark: false,
    layout: "horizontal",
    fontFamily: "Noto Sans CJK SC",
    fontSize: 15,
    inlinePreedit: true,
    preeditStyle: "preview",
    cornerRadius: 8,
    shadow: true,
  };
}

function defaultSettings(): Settings {
  return {
    engine: "fcitx5",
    fuzzy: defaultFuzzy(),
    fuzzyPreset: "none",
    prediction: true,
    predictMax: 5,
    predictRounds: 1,
    predictLearn: true,
    sentence: true,
    wordCompletion: true,
    userDict: true,
    simplified: true,
    chinesePunct: true,
    pageSize: 7,
    skin: defaultSkin(),
  };
}

function fuzzyFromPreset(preset: string): FuzzySettings {
  const f = defaultFuzzy();
  if (preset === "lite") {
    f.zhZ = true;
    f.nL = true;
    f.enEng = true;
    f.inIng = true;
  } else if (preset === "common") {
    f.zhZ = true;
    f.nL = true;
    f.fH = true;
    f.rL = true;
    f.anAng = true;
    f.enEng = true;
    f.inIng = true;
  } else if (preset === "full") {
    for (const key of MOCK_FUZZY_IDS) f[key] = true;
  }
  return f;
}

function sameFuzzy(a: FuzzySettings, b: FuzzySettings): boolean {
  return MOCK_FUZZY_IDS.every((key) => a[key] === b[key]);
}

function matchingPreset(f: FuzzySettings): string {
  for (const preset of ["full", "common", "lite", "none"]) {
    if (sameFuzzy(f, fuzzyFromPreset(preset))) return preset;
  }
  return "custom";
}

function clamp(n: number, lo: number, hi: number): number {
  if (!Number.isFinite(n)) return lo;
  return Math.min(hi, Math.max(lo, Math.round(n)));
}

function normalize(input: Settings): Settings {
  const s: Settings = JSON.parse(JSON.stringify(input));
  if (!["fcitx5", "ibus", "fcitx"].includes(s.engine)) s.engine = "fcitx5";
  s.fuzzy = { ...defaultFuzzy(), ...s.fuzzy };
  s.predictMax = clamp(s.predictMax, 1, 9);
  s.predictRounds = clamp(s.predictRounds, 1, 4);
  s.pageSize = clamp(s.pageSize, 3, 9);
  s.fuzzyPreset = matchingPreset(s.fuzzy);
  s.skin = { ...defaultSkin(), ...s.skin };
  if (!MOCK_THEME_IDS.includes(s.skin.preset)) s.skin.preset = "chenwu";
  if (!MOCK_THEME_IDS.includes(s.skin.darkPreset)) s.skin.darkPreset = "songyan";
  if (s.skin.layout !== "vertical") s.skin.layout = "horizontal";
  if (s.skin.preeditStyle !== "composition") s.skin.preeditStyle = "preview";
  s.skin.fontFamily =
    (s.skin.fontFamily ?? "").replace(/["\r\n]/g, "").trim().slice(0, 80) || "Noto Sans CJK SC";
  s.skin.fontSize = clamp(s.skin.fontSize, 10, 28);
  s.skin.cornerRadius = clamp(s.skin.cornerRadius, 0, 8);
  s.skin.shadow = s.skin.shadow !== false;
  return s;
}

function fnv1a(text: string): string {
  let hash = 0x811c9dc5;
  for (let i = 0; i < text.length; i += 1) {
    hash ^= text.charCodeAt(i);
    hash = Math.imul(hash, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, "0");
}

function settingsHash(settings: Settings): string {
  const clone: Record<string, unknown> = { ...normalize(settings) };
  delete clone.engine;
  delete clone.skin;
  return fnv1a(JSON.stringify(clone));
}

interface MockState {
  activeEngine: string;
  deployedEngine: string | null;
  deployedHash: string | null;
  lastDeployAt: number | null;
  lastSwitchAt: number | null;
  builtEngines: string[];
  installedPackages: string[];
}

function nowSec(): number {
  return Math.floor(Date.now() / 1000);
}

function defaultState(settings: Settings): MockState {
  const now = nowSec();
  return {
    activeEngine: settings.engine,
    deployedEngine: settings.engine,
    deployedHash: settingsHash(settings),
    lastDeployAt: now - 3900,
    lastSwitchAt: now - 86400 * 2,
    builtEngines: [settings.engine],
    installedPackages: [],
  };
}

function safeRead(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function safeWrite(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    /* storage may be unavailable in private mode */
  }
}

function loadSettings(): Settings {
  const raw = safeRead(STORAGE_SETTINGS);
  if (raw) {
    try {
      return normalize(JSON.parse(raw) as Settings);
    } catch {
      /* fall through to default */
    }
  }
  return defaultSettings();
}

function saveSettingsToStorage(settings: Settings): void {
  safeWrite(STORAGE_SETTINGS, JSON.stringify(settings));
}

function loadState(settings: Settings): MockState {
  const raw = safeRead(STORAGE_STATE);
  if (raw) {
    try {
      const parsed = JSON.parse(raw) as Partial<MockState>;
      const fallback = defaultState(settings);
      return {
        activeEngine: parsed.activeEngine ?? fallback.activeEngine,
        deployedEngine: parsed.deployedEngine ?? null,
        deployedHash: parsed.deployedHash ?? null,
        lastDeployAt: parsed.lastDeployAt ?? null,
        lastSwitchAt: parsed.lastSwitchAt ?? null,
        builtEngines: Array.isArray(parsed.builtEngines) ? parsed.builtEngines : [],
        installedPackages: Array.isArray(parsed.installedPackages) ? parsed.installedPackages : [],
      };
    } catch {
      /* fall through */
    }
  }
  const state = defaultState(settings);
  saveStateToStorage(state);
  return state;
}

function saveStateToStorage(state: MockState): void {
  safeWrite(STORAGE_STATE, JSON.stringify(state));
}

function mockEngines(state: MockState): EngineInfo[] {
  const active = state.activeEngine;
  return [
    {
      id: "fcitx5",
      name: "Fcitx 5",
      tagline: "现代、轻量，Wayland 与 X11 首选",
      description:
        "活跃维护的现代输入法框架，对 Rime 与 Lua 插件支持最完整，推荐在 KDE Plasma、Xfce、Wayland 等桌面使用。",
      installed: true,
      running: active === "fcitx5",
      active: active === "fcitx5",
      version: "5.1.19",
      binaryPath: "/usr/bin/fcitx5",
      rimeDir: "/home/nice/.local/share/fcitx5/rime",
      rimeReady: state.builtEngines.includes("fcitx5"),
      recommended: true,
      notes: [],
    },
    {
      id: "ibus",
      name: "IBus",
      tagline: "GNOME 原生集成，兼容性广",
      description:
        "GNOME 默认输入法框架，与 GNOME Shell 集成度最高；候选窗口样式由 IBus 主题控制，能力较有限。",
      installed: true,
      running: active === "ibus",
      active: active === "ibus",
      version: "1.5.34",
      binaryPath: "/usr/bin/ibus-daemon",
      rimeDir: "/home/nice/.config/ibus/rime",
      rimeReady: state.builtEngines.includes("ibus"),
      recommended: false,
      notes: [
        "IBus 候选窗的字体与配色由 IBus 自带主题控制，皮肤设置在这里仅生效排列方式、内嵌预编辑与配色方案。",
        "GNOME 下切换后建议注销并重新登录，确保 IBus 成为当前输入法框架。",
      ],
    },
    {
      id: "fcitx",
      name: "Fcitx 4",
      tagline: "经典版本，仅适配旧桌面环境",
      description:
        "已停止维护的旧版框架，仅建议在仍使用 Fcitx 4 的旧系统上选择。NiceIME 只会检测已有安装，不会自动安装 Fcitx 4。",
      installed: false,
      running: false,
      active: false,
      version: null,
      binaryPath: null,
      rimeDir: "/home/nice/.config/fcitx/rime",
      rimeReady: false,
      recommended: false,
      notes: [
        "Fcitx 4 需要系统已安装 fcitx-rime，NiceIME 不会自动安装该框架。",
        "部分新发行版已移除 Fcitx 4 相关软件包。",
      ],
    },
  ];
}

function buildStatus(settings: Settings, state: MockState): StatusInfo {
  const currentHash = settingsHash(settings);
  const deployed = state.deployedHash !== null;
  const engineForReady = state.deployedEngine ?? state.activeEngine ?? settings.engine;
  const engine = mockEngines(state).find((e) => e.id === engineForReady);
  return {
    deployed,
    needsApply: state.deployedHash !== currentHash,
    deployedHash: state.deployedHash,
    currentHash,
    lastDeployAt: state.lastDeployAt,
    lastSwitchAt: state.lastSwitchAt,
    deployedEngine: state.deployedEngine,
    builtEngines: state.builtEngines,
    rimeReady: engine?.rimeReady ?? false,
    activeEngine: state.activeEngine,
  };
}

export async function mockGetOverview(): Promise<Overview> {
  await sleep(160);
  const settings = loadSettings();
  const state = loadState(settings);
  return {
    settings,
    themes: MOCK_THEMES,
    status: buildStatus(settings, state),
    engines: mockEngines(state),
    activeEngine: state.activeEngine,
    environment: MOCK_ENV,
    dependencies: {
      items: MOCK_DEPENDENCIES,
      allReady: MOCK_DEPENDENCIES.every((d) => d.installed),
      readyCount: MOCK_DEPENDENCIES.filter((d) => d.installed).length,
      total: MOCK_DEPENDENCIES.length,
    },
    installedPackages: state.installedPackages,
  };
}

export async function mockSaveSettings(settings: Settings): Promise<Settings> {
  await sleep(60);
  const normalized = normalize(settings);
  saveSettingsToStorage(normalized);
  return normalized;
}

export async function mockApplyAppearance(settings: Settings): Promise<AppearanceReport> {
  const started = Date.now();
  const normalized = normalize(settings);
  saveSettingsToStorage(normalized);
  await sleep(90);
  const preset = normalized.skin.followSystemDark ? normalized.skin.darkPreset : normalized.skin.preset;
  return {
    reloadAction: "reloaded",
    message: "已自动生效：Fcitx 5 已重新加载皮肤与候选字号",
    success: true,
    files: [
      `/home/nice/.local/share/fcitx5/themes/niceime-${preset}/theme.conf`,
      `/home/nice/.local/share/fcitx5/themes/niceime-${preset}/panel.png`,
      "/home/nice/.config/fcitx5/conf/classicui.conf",
      "/home/nice/.config/ibus/rime/ibus_rime.yaml",
    ],
    durationMs: Date.now() - started,
  };
}

export async function mockGetStatus(): Promise<StatusInfo> {
  await sleep(40);
  const settings = loadSettings();
  return buildStatus(settings, loadState(settings));
}

type Listener = (event: ProgressEvent) => void;
const listeners = new Set<Listener>();

export function mockOnProgress(listener: Listener): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function emit(event: Omit<ProgressEvent, "timestamp"> & { timestamp?: number }): void {
  const full: ProgressEvent = { ...event, timestamp: event.timestamp ?? nowSec() };
  for (const listener of [...listeners]) {
    try {
      listener(full);
    } catch (err) {
      console.error("[niceime mock] progress listener failed", err);
    }
  }
}

function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}

const THEME_NAMES: Record<string, string> = {
  chenwu: "晨雾",
  songyan: "松烟",
  zhehuang: "蔗黄",
  qingci: "青瓷",
  yingxia: "樱霞",
  mohui: "墨灰",
  yuebai: "月白",
  dailan: "黛蓝",
  jiangtan: "绛檀",
  shuanghua: "霜华",
  xuanjin: "玄金",
  chabai: "茶白",
};

interface StageScript {
  id: string;
  label: string;
  start: number;
  end: number;
  duration: number;
  logs: Array<{ at: number; level: string; text: string }>;
  runningMessage: string;
  doneMessage: string;
}

function pct(start: number, end: number, fraction: number): number {
  return Math.round(start + (end - start) * Math.min(1, Math.max(0, fraction)));
}

async function playStages(job: string, scripts: StageScript[]): Promise<void> {
  for (const stage of scripts) {
    emit({
      job,
      action: "stage",
      percent: stage.start,
      stage: stage.id,
      stageLabel: stage.label,
      status: "running",
      message: stage.runningMessage,
    });
    const steps = Math.max(
      2,
      ...stage.logs.map((l) => Math.round(l.at * 10)),
      Math.round(stage.duration / 90),
    );
    const stepMs = stage.duration / steps;
    const fired = new Set<number>();
    for (let i = 1; i <= steps; i += 1) {
      await sleep(stepMs);
      const t = i / steps;
      stage.logs.forEach((log, index) => {
        if (!fired.has(index) && t >= log.at) {
          fired.add(index);
          emit({
            job,
            action: "log",
            percent: Math.max(stage.start, pct(stage.start, stage.end, t) - 1),
            stage: stage.id,
            level: log.level,
            text: log.text,
          });
        }
      });
    }
    emit({
      job,
      action: "stage",
      percent: stage.end,
      stage: stage.id,
      stageLabel: stage.label,
      status: "done",
      message: stage.doneMessage,
    });
  }
}

async function runDeployLike(job: "deploy" | "apply", _options: DeployOptions): Promise<DeployReport> {
  const started = Date.now();
  const settings = loadSettings();
  const state = loadState(settings);
  const target = state.activeEngine;
  const targetName = target === "ibus" ? "IBus" : target === "fcitx" ? "Fcitx 4" : "Fcitx 5";
  const engineDir =
    target === "ibus"
      ? "/home/nice/.config/ibus/rime"
      : target === "fcitx"
        ? "/home/nice/.config/fcitx/rime"
        : "/home/nice/.local/share/fcitx5/rime";
  const preset = settings.skin.followSystemDark ? settings.skin.darkPreset : settings.skin.preset;
  const themeName = THEME_NAMES[preset] ?? preset;
  const isDeploy = job === "deploy";
  const scale = isDeploy ? 1 : 0.62;

  emit({
    job,
    action: "start",
    percent: 0,
    status: "running",
    message: "开始准备中文全拼输入法…",
  });
  await sleep(80);

  const scripts: StageScript[] = [
    {
      id: "detect",
      label: "环境检测",
      start: 0,
      end: 8,
      duration: 260 * scale,
      runningMessage: "正在检测系统环境与运行依赖…",
      doneMessage: "Ubuntu 24.04 LTS · Debian 系 · 依赖 8/8 项就绪",
      logs: [
        { at: 0.25, level: "info", text: "系统：Ubuntu 24.04 LTS（Debian 系，包管理器 apt）" },
        { at: 0.65, level: "info", text: "运行依赖检查：8/8 项就绪" },
      ],
    },
    {
      id: "packages",
      label: "安装依赖",
      start: 8,
      end: 38,
      duration: 520 * scale,
      runningMessage: isDeploy ? "正在检查并安装运行依赖…" : "正在检查运行依赖…",
      doneMessage: "依赖已全部就绪，无需安装",
      logs: isDeploy
        ? [
            { at: 0.2, level: "info", text: "执行：apt-get update（已是最新索引）" },
            { at: 0.5, level: "success", text: "所有运行依赖均已就绪，跳过软件包安装。" },
          ]
        : [{ at: 0.5, level: "success", text: "所有运行依赖均已就绪，跳过软件包安装。" }],
    },
    {
      id: "config",
      label: "写入 Rime 配置",
      start: 38,
      end: 52,
      duration: 320 * scale,
      runningMessage: "正在生成方案、词库与联想脚本…",
      doneMessage: "Rime 配置文件与联想脚本已写入",
      logs: [
        { at: 0.2, level: "info", text: `已写入 Fcitx 5 配置：${engineDir}（9 个文件）` },
        { at: 0.5, level: "info", text: "已写入 IBus 配置：/home/nice/.config/ibus/rime（9 个文件）" },
        {
          at: 0.8,
          level: "info",
          text: `模糊音规则：${settings.fuzzyPreset === "none" ? "未启用" : `${settings.fuzzyPreset} 预设`} · 联想：${settings.prediction ? "开启" : "关闭"}`,
        },
      ],
    },
    {
      id: "build",
      label: "编译方案与词库",
      start: 52,
      end: 82,
      duration: 720 * scale,
      runningMessage: `正在为 ${targetName} 编译方案与词库…`,
      doneMessage: `${targetName} 的方案已编译完成（1.4 秒）`,
      logs: [
        { at: 0.15, level: "info", text: "开始编译方案：niceime_pinyin" },
        { at: 0.35, level: "info", text: "loading dictionary: niceime.extra.dict.yaml" },
        { at: 0.55, level: "info", text: "loading lua: niceime_predict_core.lua / processor / translator" },
        { at: 0.78, level: "success", text: "✔ Rime 方案与词库编译完成" },
      ],
    },
    {
      id: "theme",
      label: "应用皮肤",
      start: 82,
      end: 92,
      duration: 260 * scale,
      runningMessage: "正在写入候选窗皮肤与配置…",
      doneMessage: `已应用「${themeName}」皮肤`,
      logs: [
        { at: 0.3, level: "info", text: `写入 Fcitx 5 主题：~/.local/share/fcitx5/themes/niceime-${preset}` },
        { at: 0.65, level: "info", text: `Classic UI：Theme=niceime-${preset} · 布局=${settings.skin.layout === "vertical" ? "纵向" : "横向"}` },
        { at: 0.85, level: "info", text: "写入 ibus_rime.yaml 样式提示" },
      ],
    },
    {
      id: "engine",
      label: "启用输入法",
      start: 92,
      end: 100,
      duration: 280 * scale,
      runningMessage: `正在启用 ${targetName} 并重新加载配置…`,
      doneMessage: `${targetName} 已就绪，默认输入法为 Rime`,
      logs: [
        { at: 0.3, level: "info", text: `更新 Fcitx 5 profile：DefaultIM=rime` },
        { at: 0.6, level: "success", text: `${targetName} 已重新加载配置` },
      ],
    },
  ];

  await playStages(job, scripts);

  state.deployedHash = settingsHash(settings);
  state.deployedEngine = target;
  state.lastDeployAt = nowSec();
  if (!state.builtEngines.includes(target)) state.builtEngines.push(target);
  saveStateToStorage(state);

  const durationMs = Date.now() - started;
  emit({
    job,
    action: "finish",
    percent: 100,
    status: "done",
    message: isDeploy
      ? `${targetName} 已就绪，共耗时 ${(durationMs / 1000).toFixed(1)} 秒`
      : `配置已应用到 ${targetName}，耗时 ${(durationMs / 1000).toFixed(1)} 秒`,
  });
  return {
    engine: target,
    engineName: targetName,
    skippedInstall: true,
    installedPackages: [],
    warnings: [],
    durationMs,
    luaAvailable: true,
  };
}

export async function mockDeploy(options: DeployOptions): Promise<DeployReport> {
  const report = await runDeployLike("deploy", options);
  if (!options.installDependencies) return report;
  const demoPackages = [
    "fcitx5",
    "fcitx5-rime",
    "fcitx5-frontend-gtk3",
    "fcitx5-frontend-qt5",
    "librime-plugin-lua",
    "rime-prelude",
    "libopencc-data",
    "ibus-rime",
  ];
  const settings = loadSettings();
  const state = loadState(settings);
  state.installedPackages = Array.from(new Set([...state.installedPackages, ...demoPackages]));
  saveStateToStorage(state);
  return { ...report, skippedInstall: false, installedPackages: demoPackages };
}

export async function mockApplySettings(settings: Settings): Promise<DeployReport> {
  saveSettingsToStorage(normalize(settings));
  return runDeployLike("apply", { installDependencies: false });
}

export async function mockSwitchEngine(engine: string): Promise<SwitchReport> {
  const started = Date.now();
  const settings = loadSettings();
  const state = loadState(settings);
  if (!["fcitx5", "ibus", "fcitx"].includes(engine)) {
    throw new Error(`未知的输入法引擎：${engine}`);
  }
  if (engine === "fcitx") {
    throw new Error("未检测到 Fcitx 4 及其 Rime 组件（fcitx-rime），请先安装后再切换。");
  }
  const previous = state.activeEngine;
  const name = engine === "ibus" ? "IBus" : "Fcitx 5";
  const targetDir =
    engine === "ibus" ? "/home/nice/.config/ibus/rime" : "/home/nice/.local/share/fcitx5/rime";
  const job = "switch";
  const themeName = THEME_NAMES[settings.skin.preset] ?? settings.skin.preset;

  emit({ job, action: "start", percent: 0, status: "running", message: `准备将输入法引擎切换为 ${name}…` });
  await sleep(80);

  const scripts: StageScript[] = [
    {
      id: "check",
      label: "检测目标引擎",
      start: 0,
      end: 10,
      duration: 220,
      runningMessage: `正在检查 ${name}…`,
      doneMessage: `${name} 5.1.19 已安装`,
      logs: [{ at: 0.5, level: "info", text: `${name} 已安装，Rime 组件就绪` }],
    },
    {
      id: "config",
      label: "写入 Rime 配置",
      start: 10,
      end: 28,
      duration: 340,
      runningMessage: "正在写入 Rime 方案、词库与联想脚本…",
      doneMessage: "Rime 配置文件已更新",
      logs: [
        { at: 0.3, level: "info", text: "已写入 Fcitx 5 配置：/home/nice/.local/share/fcitx5/rime（9 个文件）" },
        { at: 0.6, level: "info", text: "已写入 IBus 配置：/home/nice/.config/ibus/rime（9 个文件）" },
        { at: 0.75, level: "info", text: `写入「${themeName}」皮肤配置` },
      ],
    },
    {
      id: "build",
      label: "编译方案与词库",
      start: 28,
      end: 72,
      duration: 680,
      runningMessage: `正在为 ${name} 编译方案与词库…`,
      doneMessage: `${name} 的方案已编译完成（1.3 秒）`,
      logs: [
        { at: 0.2, level: "info", text: `rime_deployer --build ${targetDir}` },
        { at: 0.45, level: "info", text: "编译 niceime_pinyin.schema.yaml" },
        { at: 0.7, level: "success", text: "✔ 编译完成" },
      ],
    },
    {
      id: "select",
      label: "设置默认输入法",
      start: 72,
      end: 86,
      duration: 360,
      runningMessage: "正在设置默认输入法框架…",
      doneMessage: `默认输入法框架已设为 ${name}`,
      logs: [
        { at: 0.25, level: "info", text: `执行：im-config -n ${engine}` },
        { at: 0.55, level: "info", text: "已写入环境变量：~/.config/environment.d/80-niceime.conf" },
        { at: 0.8, level: "info", text: `已写入自启动项：~/.config/autostart/niceime-ime-${engine}.desktop` },
      ],
    },
    {
      id: "restart",
      label: "重启输入法引擎",
      start: 86,
      end: 100,
      duration: 420,
      runningMessage: `正在重启 ${name}…`,
      doneMessage:
        previous !== engine || engine === "ibus"
          ? `已切换到 ${name}；请注销并重新登录使所有应用生效`
          : `已切换到 ${name} 并重新加载配置`,
      logs:
        engine === "ibus"
          ? [
              { at: 0.3, level: "info", text: "执行：ibus restart" },
              { at: 0.55, level: "success", text: "IBus 已重新加载配置" },
              { at: 0.75, level: "info", text: "执行：ibus engine rime" },
            ]
          : [
              { at: 0.3, level: "info", text: "执行：fcitx5-remote -r" },
              { at: 0.6, level: "success", text: "Fcitx 5 已重新加载配置" },
            ],
    },
  ];

  await playStages(job, scripts);

  state.activeEngine = engine;
  state.deployedEngine = engine;
  state.deployedHash = settingsHash(settings);
  state.lastSwitchAt = nowSec();
  if (!state.builtEngines.includes(engine)) state.builtEngines.push(engine);
  saveStateToStorage(state);
  settings.engine = engine;
  saveSettingsToStorage(settings);

  const logoutRecommended = previous !== engine || engine === "ibus";
  const durationMs = Date.now() - started;
  const finalMessage = logoutRecommended
    ? `已切换到 ${name}，注销并重新登录后生效`
    : `已切换到 ${name} 并重新加载配置`;
  emit({ job, action: "finish", percent: 100, status: "done", message: finalMessage });
  return {
    engine,
    engineName: name,
    method: "im-config",
    restartAction: "restarted",
    restartMessage: `${name} 已重新加载配置`,
    logoutRecommended,
    warnings: [],
    durationMs,
  };
}

export async function mockRestartEngine(engine: string): Promise<RestartReport> {
  if (!["fcitx5", "ibus", "fcitx"].includes(engine)) {
    throw new Error(`未知的输入法引擎：${engine}`);
  }
  if (engine === "fcitx") {
    throw new Error("未检测到 Fcitx 4 及其 Rime 组件（fcitx-rime）。");
  }
  const name = engine === "ibus" ? "IBus" : "Fcitx 5";
  const job = "switch";
  emit({ job, action: "start", percent: 0, status: "running", message: `正在重启 ${name}…` });
  await sleep(90);
  emit({
    job,
    action: "stage",
    percent: 40,
    stage: "restart",
    stageLabel: "重启输入法引擎",
    status: "running",
    message: `正在重启 ${name}…`,
  });
  await sleep(420);
  emit({
    job,
    action: "log",
    percent: 85,
    stage: "restart",
    level: "success",
    text: `${name} 已重新加载配置`,
  });
  await sleep(120);
  emit({
    job,
    action: "stage",
    percent: 100,
    stage: "restart",
    stageLabel: "重启输入法引擎",
    status: "done",
    message: `${name} 已重新加载配置`,
  });
  emit({
    job,
    action: "finish",
    percent: 100,
    status: "done",
    message: `${name} 已重新加载配置`,
  });
  return { action: "restarted", message: `${name} 已重新加载配置`, success: true };
}

export function resetMockStorage(): void {
  try {
    window.localStorage.removeItem(STORAGE_SETTINGS);
    window.localStorage.removeItem(STORAGE_STATE);
    window.localStorage.removeItem("niceime.mock.trayicon.v1");
  } catch {
    /* ignore */
  }
}

export async function mockGetTrayIconMode(): Promise<string> {
  await sleep(30);
  try {
    return window.localStorage.getItem("niceime.mock.trayicon.v1") ?? "default";
  } catch {
    return "default";
  }
}

export async function mockSetTrayIconMode(mode: string): Promise<string> {
  await sleep(600);
  try {
    window.localStorage.setItem("niceime.mock.trayicon.v1", mode);
  } catch {
    /* ignore */
  }
  return "（演示模式）已模拟更新 Fcitx 5 托盘图标";
}

export async function mockUninstall(removePackages: boolean): Promise<UninstallReport> {
  await sleep(900);
  const settings = loadSettings();
  const state = loadState(settings);
  const removedPackages = removePackages
    ? state.installedPackages.map((p) => `（演示模式）${p}`)
    : [];
  resetMockStorage();
  return {
    removed: [
      "（演示模式）~/.config/niceime",
      "（演示模式）Rime niceime_* 方案与词库",
      "（演示模式）Fcitx 5 niceime-* 主题目录",
    ],
    restored: ["（演示模式）classicui.conf / profile / ~/.xinputrc"],
    removedPackages,
    warnings: [],
  };
}

export async function mockLogoutSession(): Promise<void> {
  await sleep(300);
  /* 演示模式不执行真实注销 */
}
