export type EngineId = "fcitx5" | "ibus" | "fcitx";

export interface FuzzySettings {
  zhZ: boolean;
  nL: boolean;
  fH: boolean;
  rL: boolean;
  anAng: boolean;
  enEng: boolean;
  inIng: boolean;
  ianIang: boolean;
  uanUang: boolean;
}

export type FuzzyKey = keyof FuzzySettings;

export interface SkinSettings {
  preset: string;
  darkPreset: string;
  followSystemDark: boolean;
  layout: "horizontal" | "vertical" | string;
  fontFamily: string;
  fontSize: number;
  inlinePreedit: boolean;
  preeditStyle: "preview" | "composition" | string;
  cornerRadius: number;
  shadow: boolean;
}

export type AppearanceSyncState = "idle" | "pending" | "applying" | "applied" | "error";

export interface Settings {
  engine: string;
  fuzzy: FuzzySettings;
  fuzzyPreset: string;
  prediction: boolean;
  predictMax: number;
  predictRounds: number;
  predictLearn: boolean;
  sentence: boolean;
  wordCompletion: boolean;
  userDict: boolean;
  simplified: boolean;
  chinesePunct: boolean;
  pageSize: number;
  skin: SkinSettings;
}

export interface ThemeTokens {
  background: string;
  surface: string;
  text: string;
  muted: string;
  accent: string;
  highlightBg: string;
  highlightText: string;
  border: string;
  preedit: string;
  page: string;
  shadow: string;
  ibusScheme: string;
}

export interface ThemePreset {
  id: string;
  name: string;
  subtitle: string;
  isDark: boolean;
  tokens: ThemeTokens;
}

export interface DistroInfo {
  id: string;
  name: string;
  versionId: string;
  prettyName: string;
  family: string;
  familyLabel: string;
  packageManager: string;
  idLike: string;
  isFedora: boolean;
}

export interface DependencyInfo {
  id: string;
  name: string;
  description: string;
  installed: boolean;
  required: boolean;
  category: string;
  packagesDebian: string[];
  packagesRhel: string[];
  detectedPath: string | null;
}

export interface DependencyReport {
  items: DependencyInfo[];
  allReady: boolean;
  readyCount: number;
  total: number;
}

export interface EngineInfo {
  id: string;
  name: string;
  tagline: string;
  description: string;
  installed: boolean;
  running: boolean;
  active: boolean;
  version: string | null;
  binaryPath: string | null;
  rimeDir: string;
  rimeReady: boolean;
  recommended: boolean;
  notes: string[];
}

export interface EnvironmentInfo {
  appVersion: string;
  distro: DistroInfo;
  desktop: string;
  sessionType: string;
  home: string;
  configDir: string;
  sharedRimeDir: string;
  sharedRimeReady: boolean;
  rimeDeployer: string | null;
  luaAvailable: boolean;
  openccAvailable: boolean;
  imConfigAvailable: boolean;
  pkexecAvailable: boolean;
  isRoot: boolean;
  supported: boolean;
}

export interface StatusInfo {
  deployed: boolean;
  needsApply: boolean;
  deployedHash: string | null;
  currentHash: string;
  lastDeployAt: number | null;
  lastSwitchAt: number | null;
  deployedEngine: string | null;
  builtEngines: string[];
  rimeReady: boolean;
  activeEngine: string | null;
}

export interface Overview {
  settings: Settings;
  themes: ThemePreset[];
  status: StatusInfo;
  engines: EngineInfo[];
  activeEngine: string | null;
  environment: EnvironmentInfo;
  dependencies: DependencyReport;
  installedPackages: string[];
}

export interface DeployOptions {
  installDependencies: boolean;
}

export interface DeployReport {
  engine: string;
  engineName: string;
  skippedInstall: boolean;
  installedPackages: string[];
  warnings: string[];
  durationMs: number;
  luaAvailable: boolean;
}

export interface SwitchReport {
  engine: string;
  engineName: string;
  method: string;
  restartAction: string;
  restartMessage: string;
  logoutRecommended: boolean;
  warnings: string[];
  durationMs: number;
}

export interface RestartReport {
  action: string;
  message: string;
  success: boolean;
}

export interface AppearanceReport {
  reloadAction: string;
  message: string;
  success: boolean;
  files: string[];
  durationMs: number;
}

export type ProgressAction = "start" | "stage" | "log" | "finish";

export interface ProgressEvent {
  job: string;
  action: ProgressAction;
  percent: number;
  stage?: string;
  stageLabel?: string;
  status?: string;
  message?: string;
  level?: string;
  text?: string;
  timestamp: number;
}

export interface UninstallReport {
  removed: string[];
  restored: string[];
  removedPackages: string[];
  warnings: string[];
}
