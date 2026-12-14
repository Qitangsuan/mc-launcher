// 启动器逻辑层：状态、数据与操作（从 App.vue 迁出）
// 2026-12-12 重构：UI 按设计稿「封面启动」重写，逻辑集中在这里
import { ref, computed } from "vue";

/* ── 类型 ── */
export interface VersionInfo { id: string; gameVersion: string; loader: string; javaMajor: number | null; }
export interface RemoteVersion { id: string; type: string; releaseTime: string; }
export interface DownloadProgress { stage: string; done: number; total: number; }
export interface Account { username: string; uuid: string; accessToken: string; userType: string; kind: string; authServer?: string; }
export interface AccountStore { accounts: Account[]; current: number; }
export interface LoaderVersions { latest: string | null; recommended: string | null; all: string[]; }
export interface LauncherConfig {
  microsoftClientId: string;
  isolateVersions: boolean;
  maxMemoryMb: number | null;
  minMemoryMb: number | null;
  jvmArgs: string;
  gameArgs: string;
  downloadSource: string;
  downloadConcurrency: number;
  authlibServer: string;
  gameDir: string;
}
export interface ResourcePackInfo { fileName: string; displayName: string; sizeBytes: number; path: string; }
export interface GameDirInfo {
  resolvedPath: string;
  isDefault: boolean;
  exists: boolean;
  readable: boolean;
  writable: boolean;
  versionCount: number;
  warnings: string[];
  canSwitch: boolean;
  directoryRevision: number;
}
export interface WorldInfo { dirName: string; displayName: string; sizeBytes: number; lastPlayed: number; path: string; }
export interface ModInfo {
  fileName: string;
  name: string;
  modId: string;
  version: string;
  enabled: boolean;
  sizeBytes: number;
  loader: string | null;
  description: string;
  authors: string[];
  depends: string[];
}
export interface ModUpdate { fileName: string; name: string; currentVersion: string; latestVersion: string; downloadUrl: string; newFileName: string; }
export interface ModrinthHit { projectId: string; title: string; description: string; downloads: number; iconUrl: string | null; }

/* ── 游戏数据迁移 ── */
export interface MigrationSelection { logs: boolean; runtime: boolean; unknown: boolean; }
export interface MigrationPlanCategory {
  key: string;
  label: string;
  mode: string;
  required: boolean;
  files: number;
  bytes: number;
  estimatedBytes: number;
  examples: string[];
}
export interface MigrationUnknownEntry { relative: string; kind: string; files: number; bytes: number; }
export interface MigrationPlan {
  planId: string;
  sourceDir: string;
  targetDir: string;
  sourceRevision: number;
  canProceed: boolean;
  blockers: string[];
  warnings: string[];
  categories: MigrationPlanCategory[];
  unknown: MigrationUnknownEntry[];
  unknownSummary: { entries: number; files: number; bytes: number };
  cacheExcluded: { files: number; bytes: number };
  totals: {
    includeFiles: number;
    includeBytes: number;
    includeEstimatedBytes: number;
    logsFiles: number;
    logsBytes: number;
    runtimeFiles: number;
    runtimeBytes: number;
    unknownFiles: number;
    unknownBytes: number;
    optionalExtraBytes: number;
    requiredBytes: number;
  };
  target: { path: string; exists: boolean; empty: boolean; writable: boolean; freeBytes: number };
}
export type MigrationPhase = "copying" | "verifying" | "ready" | "completed" | "copied" | "cancelled" | "failed";
export interface MigrationTask {
  id: string;
  phase: MigrationPhase;
  sourceDir: string;
  targetDir: string;
  stagingDir: string;
  totalFiles: number;
  doneFiles: number;
  totalBytes: number;
  doneBytes: number;
  percent: number;
  current: string;
  message: string;
  error: string | null;
  canResume: boolean;
  autoSwitch: boolean;
}

/* ── 环境 ── */
export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/* ── 页面路由（不引 vue-router） ── */
export type PageKey = "home" | "library" | "resourcepacks" | "install" | "mods" | "settings";
export type SettingsTab = "account" | "dir" | "launch" | "download" | "appearance" | "about";
/** 调试用：?page=library 可直接落到某一屏，不影响正常运行 */
function initialPage(): PageKey {
  try {
    const q = new URLSearchParams(location.search).get("page");
    const ok: PageKey[] = ["home", "library", "resourcepacks", "install", "mods", "settings"];
    if (q && (ok as string[]).includes(q)) return q as PageKey;
  } catch {
    /* 取不到就用默认 */
  }
  return "home";
}

export const page = ref<PageKey>(initialPage());
export const settingsTab = ref<SettingsTab>("account");
export const railCollapsed = ref(false);

/* ── 核心状态 ── */
export const versions = ref<VersionInfo[]>([]);
export const selectedId = ref("");
export const loading = ref(true);
export const launching = ref(false);
export const status = ref("就绪");
export const running = ref(false);
export const gameDir = ref("");
export const gameDirIsDefault = ref(true);
export const directoryRevision = ref(0);
export const logs = ref<string[]>([]);
export const remoteVersions = ref<RemoteVersion[]>([]);
export const remoteLoading = ref(false);
export const installingId = ref("");
// 加载器也复用 installingId，只有原版下载任务可发送取消请求。
export const cancellableVersion = ref("");
export const cancelling = ref(false);
export const installPct = ref(0);
export const progress = ref<DownloadProgress | null>(null);
export const installSearch = ref("");
export const installFilter = ref<"all" | "release" | "snapshot">("all");
export const installPick = ref<RemoteVersion | null>(null);
export const installPickLoader = ref<"vanilla" | "fabric" | "forge" | "neoforge" | "quilt">("vanilla");
export const showLogs = ref(false);
export const autoLogs = ref(true);
export const toast = ref("");
export const accountStore = ref<AccountStore>({ accounts: [], current: 0 });
export const nameInput = ref("");
export const config = ref<LauncherConfig>({
  microsoftClientId: "",
  isolateVersions: true,
  maxMemoryMb: null,
  minMemoryMb: null,
  jvmArgs: "",
  gameArgs: "",
  downloadSource: "mirror",
  downloadConcurrency: 8,
  authlibServer: "",
  gameDir: "",
});
export const configSaved = ref<LauncherConfig>({ ...config.value });
export const gameRunning = ref(false);
export const contentTab = ref<"mods" | "resourcepacks" | "worlds">("resourcepacks");
export const resourcePacks = ref<ResourcePackInfo[]>([]);
export const worlds = ref<WorldInfo[]>([]);
export const contentLoading = ref(false);
export const mods = ref<ModInfo[]>([]);
export const modrinthHits = ref<ModrinthHit[]>([]);
export const modrinthQuery = ref("");
export const modrinthBusy = ref(false);
export const installingModId = ref("");
export const modUpdates = ref<ModUpdate[]>([]);
export const updateChecking = ref(false);
export const modsQuery = ref("");
export type ModsFilter = "all" | "enabled" | "disabled" | "updatable";
export const modsFilter = ref<ModsFilter>("all");
export const detailMod = ref<ModInfo | null>(null);
export const migrationTask = ref<MigrationTask | null>(null);
export const migrationPlan = ref<MigrationPlan | null>(null);
export const migrationSelection = ref<MigrationSelection>({ logs: false, runtime: false, unknown: false });
export const migrationAutoSwitch = ref(false);
export const migrationBusy = ref(false);
export const migrationShowPlan = ref(false);
export const migrationDiscardConfirm = ref(false);

/* ── 计算 ── */
export const selected = computed(() => versions.value.find((v) => v.id === selectedId.value) ?? null);
export const account = computed(() => accountStore.value.accounts[accountStore.value.current] ?? null);
export const pct = computed(() => {
  const p = progress.value;
  if (!p || p.total <= 0) return 0;
  return Math.min(100, Math.round((p.done / p.total) * 100));
});
export const groupedRemote = computed(() => {
  const q = installSearch.value.trim().toLowerCase();
  const list = remoteVersions.value.filter((v) => {
    if (installFilter.value !== "all" && v.type !== installFilter.value) return false;
    if (q && !v.id.toLowerCase().includes(q)) return false;
    return true;
  });
  const releases = list.filter((v) => v.type === "release");
  const snaps = list.filter((v) => v.type !== "release");
  const groups: { label: string; items: RemoteVersion[] }[] = [];
  if (releases.length) groups.push({ label: "正式版 · " + releases.length, items: releases });
  if (snaps.length) groups.push({ label: "快照与旧版 · " + snaps.length, items: snaps });
  return groups;
});
export const installedGames = computed(() => new Set(versions.value.map((v) => v.gameVersion)));
export const configDirty = computed(() => {
  return (
    config.value.isolateVersions !== configSaved.value.isolateVersions ||
    config.value.maxMemoryMb !== configSaved.value.maxMemoryMb ||
    config.value.minMemoryMb !== configSaved.value.minMemoryMb ||
    config.value.jvmArgs !== configSaved.value.jvmArgs ||
    config.value.gameArgs !== configSaved.value.gameArgs ||
    config.value.downloadSource !== configSaved.value.downloadSource ||
    config.value.downloadConcurrency !== configSaved.value.downloadConcurrency
  );
});
export const filteredMods = computed(() => {
  const q = modsQuery.value.trim().toLowerCase();
  return mods.value.filter((m) => {
    if (q && !m.name.toLowerCase().includes(q) && !m.modId.toLowerCase().includes(q)) return false;
    if (modsFilter.value === "enabled" && !m.enabled) return false;
    if (modsFilter.value === "disabled" && m.enabled) return false;
    if (modsFilter.value === "updatable" && !modUpdates.value.some((u) => u.fileName === m.fileName)) return false;
    return true;
  });
});
export const enabledModCount = computed(() => mods.value.filter((m) => m.enabled).length);

/* ── 工具 ── */
let toastTimer: ReturnType<typeof setTimeout> | null = null;
export function toggleLogs() {
  showLogs.value = !showLogs.value;
}

export function showToast(msg: string) {
  toast.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (toast.value = ""), 1800);
}
export function pushLog(msg: string) {
  const t = new Date().toLocaleTimeString("zh-CN", { hour12: false });
  logs.value.push("[" + t + "] " + msg);
  if (logs.value.length > 400) logs.value.shift();
}
export function humanSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(0) + " KB";
  if (bytes < 1024 * 1024 * 1024) return (bytes / 1024 / 1024).toFixed(1) + " MB";
  return (bytes / 1024 / 1024 / 1024).toFixed(2) + " GB";
}
export function humanTime(unix: number): string {
  if (!unix) return "未知";
  const d = new Date(unix * 1000);
  const diff = Date.now() - unix * 1000;
  if (diff < 86400000) return "今天";
  if (diff < 172800000) return "昨天";
  if (diff < 604800000) return Math.floor(diff / 86400000) + " 天前";
  return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");
}

/* ── 视觉辅助 ── */
export function cubeColors(loader: string) {
  if (loader === "fabric") return { top: "#d9cba0", left: "#b3a67f", right: "#8f8462" };
  if (loader === "forge") return { top: "#7fa8e0", left: "#6386b4", right: "#4a678d" };
  if (loader === "neoforge") return { top: "#e0955f", left: "#b97a4c", right: "#8f5d39" };
  return { top: "#5fa84e", left: "#9c6b3f", right: "#7a5130" };
}
export function loaderLabel(loader: string | null) {
  if (loader === "fabric") return "Fabric";
  if (loader === "forge") return "Forge";
  if (loader === "neoforge") return "NeoForge";
  if (loader === "quilt") return "Quilt";
  return "原版";
}
export function loaderColor(loader: string) {
  if (loader === "fabric") return "var(--fabric)";
  if (loader === "forge") return "var(--forge)";
  if (loader === "neoforge") return "var(--neo)";
  return "var(--muted)";
}
export function chipStyle(loader: string) {
  if (loader === "fabric") return "color: var(--fabric); background: rgba(217,203,160,.12)";
  if (loader === "forge") return "color: var(--forge); background: rgba(127,168,224,.12)";
  if (loader === "neoforge") return "color: var(--neo); background: rgba(224,149,95,.12)";
  return "color: var(--text-2); background: var(--panel-3)";
}

/* ── 页面切换 ── */
export function go(p: PageKey) {
  page.value = p;
  if (p === "install") loadRemote();
  if (p === "mods") loadMods();
}
export function openSettings(tab: SettingsTab) {
  settingsTab.value = tab;
  page.value = "settings";
  // 自动切换迁移改的是配置文件，进游戏目录页时重读一次，避免界面停在旧路径
  if (tab === "dir") {
    void loadConfig();
    void loadVersions();
  }
}
export function toggleRail() {
  railCollapsed.value = !railCollapsed.value;
  try { localStorage.setItem("mc-launcher:rail", railCollapsed.value ? "1" : "0"); } catch {}
}
export function viewMod(m: ModInfo) {
  detailMod.value = m;
}
export function closeModDetail() {
  detailMod.value = null;
}

/* ── MOCK（浏览器预览用） ── */
const MOCK: VersionInfo[] = [
  { id: "1.20.4", gameVersion: "1.20.4", loader: "fabric", javaMajor: 17 },
  { id: "1.21.4", gameVersion: "1.21.4", loader: "vanilla", javaMajor: 21 },
  { id: "1.20.1-forge-47.2.0", gameVersion: "1.20.1", loader: "forge", javaMajor: 17 },
  { id: "1.12.2", gameVersion: "1.12.2", loader: "vanilla", javaMajor: 8 },
];
const MOCK_REMOTE: RemoteVersion[] = [
  { id: "1.21.4", type: "release", releaseTime: "2026-12-09" },
  { id: "1.21.3", type: "release", releaseTime: "2026-11-20" },
  { id: "1.20.6", type: "release", releaseTime: "2026-09-04" },
  { id: "1.20.4", type: "release", releaseTime: "2026-06-13" },
  { id: "1.20.1", type: "release", releaseTime: "2025-12-10" },
  { id: "1.19.4", type: "release", releaseTime: "2025-08-08" },
  { id: "1.12.2", type: "release", releaseTime: "2023-09-18" },
  { id: "25w03a", type: "snapshot", releaseTime: "2025-07-02" },
  { id: "24w46a", type: "snapshot", releaseTime: "2024-11-08" },
];

const MOCK_WORLDS: WorldInfo[] = [
  { dirName: "valley", displayName: "山谷小屋", sizeBytes: 1288490188, lastPlayed: Math.floor(Date.now() / 1000) - 4 * 3600, path: "" },
  { dirName: "factory", displayName: "红石工厂", sizeBytes: 901775360, lastPlayed: Math.floor(Date.now() / 1000) - 86400, path: "" },
  { dirName: "island", displayName: "海岛基地", sizeBytes: 671088640, lastPlayed: Math.floor(Date.now() / 1000) - 7 * 86400, path: "" },
];
const MOCK_RPS: ResourcePackInfo[] = [
  { fileName: "fresh.zip", displayName: "清新材质", sizeBytes: 12000000, path: "" },
  { fileName: "faithful.zip", displayName: "Faithful 32x", sizeBytes: 45000000, path: "" },
];
const MOCK_MODS: ModInfo[] = [
  { fileName: "sodium.jar", name: "Sodium", modId: "sodium", version: "0.6.13", enabled: true, sizeBytes: 1200000, loader: "fabric", description: "渲染优化，帧率提升 40% 以上", authors: ["CaffeineMC"], depends: ["fabric-api"] },
  { fileName: "fabric-api.jar", name: "Fabric API", modId: "fabric-api", version: "0.108.0", enabled: true, sizeBytes: 2100000, loader: "fabric", description: "Fabric 运行库，几乎所有模组都依赖它", authors: ["FabricMC"], depends: [] },
  { fileName: "iris.jar", name: "Iris", modId: "iris", version: "1.9.4", enabled: true, sizeBytes: 1500000, loader: "fabric", description: "光影支持，可加载 shaderpack", authors: ["IrisShaders"], depends: ["fabric-api"] },
  { fileName: "lithium.jar", name: "Lithium", modId: "lithium", version: "0.15.2", enabled: true, sizeBytes: 900000, loader: "fabric", description: "服务端逻辑优化，减少卡顿", authors: ["CaffeineMC"], depends: ["fabric-api"] },
  { fileName: "modmenu.jar", name: "Mod Menu", modId: "modmenu", version: "13.0.0", enabled: true, sizeBytes: 400000, loader: "fabric", description: "游戏内模组菜单，管理启停和配置", authors: ["Prospector"], depends: ["fabric-api"] },
  { fileName: "xaero-minimap.jar", name: "Xaero's Minimap", modId: "xaeros-minimap", version: "26.1.1", enabled: true, sizeBytes: 1100000, loader: "fabric", description: "小地图，标记、路径点、传送", authors: ["Xaero96"], depends: [] },
];


/* ── 账号 ── */
export async function loadAccounts() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    accountStore.value = await invoke<AccountStore>("get_accounts");
  } catch (e) {
    pushLog("读取账号失败: " + String(e));
  }
}

/// 粘贴来的地址可能协议/主机大写，规范化成小写（路径保持原样，皮肤站的路径区分大小写）
export function normalizeAuthlibServer(raw: string): string {
  const value = raw.trim();
  try {
    const url = new URL(value);
    return url.origin + url.pathname.replace(/\/+$/, "");
  } catch {
    return value;
  }
}

export async function loginAuthlib(
  server: string,
  username: string,
  password: string,
): Promise<{ ok: boolean; message: string }> {
  if (!isTauri) return { ok: false, message: "只能在桌面应用里登录皮肤站" };
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const normalized = normalizeAuthlibServer(server);
    const acc = await invoke<Account>("login_authlib", { server: normalized, username, password });
    await loadAccounts();
    await loadConfig();
    pushLog("皮肤站登录成功：" + acc.username);
    return { ok: true, message: "已登录：" + acc.username };
  } catch (e) {
    const message = String(e).replace(/^Error:\s*/, "");
    pushLog("皮肤站登录失败: " + message);
    return { ok: false, message };
  }
}

/* ── 微软正版登录（Device Code Flow） ── */
export interface DeviceCodeInfo {
  deviceCode: string;
  userCode: string;
  verificationUri: string;
  expiresIn: number;
  interval: number;
}

/// 微软登录的界面状态：等待授权时把 user_code 和地址显示出来
export const msLogin = ref({
  busy: false,
  userCode: "",
  verificationUri: "",
  message: "",
});

export async function saveMicrosoftClientId(id: string): Promise<{ ok: boolean; message: string }> {
  if (!isTauri) return { ok: false, message: "只能在桌面应用里保存" };
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("set_client_id", { clientId: id.trim() });
    config.value.microsoftClientId = id.trim();
    configSaved.value.microsoftClientId = id.trim();
    pushLog("已保存微软 client_id");
    return { ok: true, message: "已保存" };
  } catch (e) {
    const message = String(e).replace(/^Error:\s*/, "");
    pushLog("保存 client_id 失败: " + message);
    return { ok: false, message };
  }
}

/// 完整登录：请求设备码 → 打开浏览器 → 轮询直到用户在浏览器里完成授权
export async function loginMicrosoft(): Promise<void> {
  if (!isTauri) {
    showToast("只能在桌面应用里登录微软账号");
    return;
  }
  if (!config.value.microsoftClientId.trim()) {
    showToast("先填 Azure client_id");
    return;
  }
  const { invoke } = await import("@tauri-apps/api/core");
  msLogin.value = { busy: true, userCode: "", verificationUri: "", message: "" };
  try {
    const info = await invoke<DeviceCodeInfo>("ms_request_code");
    msLogin.value.userCode = info.userCode;
    msLogin.value.verificationUri = info.verificationUri;
    msLogin.value.message = "在浏览器里输入代码完成授权";
    pushLog("微软登录：在 " + info.verificationUri + " 输入 " + info.userCode);
    try {
      await invoke("open_url", { url: info.verificationUri });
    } catch {
      /* 打不开浏览器也不影响轮询，界面里有代码可手动输 */
    }
    const acc = await invoke<Account>("ms_complete_login", {
      deviceCode: info.deviceCode,
      interval: info.interval,
      expiresIn: info.expiresIn,
    });
    await loadAccounts();
    msLogin.value.message = "已登录：" + acc.username;
    pushLog("微软登录成功：" + acc.username);
    showToast("已登录 " + acc.username);
  } catch (e) {
    const message = String(e).replace(/^Error:\s*/, "");
    msLogin.value.message = message;
    pushLog("微软登录失败: " + message);
  } finally {
    msLogin.value.busy = false;
  }
}

/// 启动前续期：微软 token 有效期短，过期就必须重新登录
export async function refreshMicrosoftToken(): Promise<boolean> {
  if (!isTauri) return false;
  const current = account.value;
  if (!current || current.kind !== "microsoft") return false;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke<Account>("ms_refresh");
    await loadAccounts();
    pushLog("已刷新微软登录令牌");
    return true;
  } catch (e) {
    pushLog("刷新微软令牌失败（可能已过期，重新登录一次）: " + String(e));
    return false;
  }
}

export async function doLoginOffline() {
  const name = nameInput.value.trim();
  if (!isTauri) {
    pushLog("浏览器预览模式不能登录");
    return;
  }
  if (!name) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const acc = await invoke<Account>("login_offline", { username: name });
    await loadAccounts();
    nameInput.value = "";
    pushLog("离线登录：" + acc.username);
    showToast("已登录 " + acc.username);
  } catch (e) {
    pushLog("登录失败: " + String(e));
  }
}

export async function switchAccount(index: number) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("switch_account", { index });
    await loadAccounts();
  } catch (e) {
    pushLog("切换账号失败: " + String(e));
  }
}

export async function removeAccount(index: number) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("remove_account", { index });
    await loadAccounts();
  } catch (e) {
    pushLog("删除账号失败: " + String(e));
  }
}

/* ── 配置 ── */
export async function loadConfig() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const loaded = await invoke<LauncherConfig>("get_config");
    config.value = { ...loaded };
    configSaved.value = { ...loaded };
  } catch (e) {
    pushLog("读取配置失败: " + String(e));
  }
}

export async function saveConfig() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const payload = {
      ...config.value,
      maxMemoryMb: config.value.maxMemoryMb === null || Number.isNaN(config.value.maxMemoryMb) ? null : config.value.maxMemoryMb,
      minMemoryMb: config.value.minMemoryMb === null || Number.isNaN(config.value.minMemoryMb) ? null : config.value.minMemoryMb,
    };
    await invoke("set_config", { config: payload });
    configSaved.value = { ...config.value };
    showToast("设置已保存");
    pushLog("设置已保存（隔离 " + (payload.isolateVersions ? "开" : "关") + "）");
    refreshVersionContent();
  } catch (e) {
    pushLog("保存设置失败: " + String(e));
    showToast("保存失败，看日志");
  }
}

/* ── 版本上下文 ── */
/** 每次切换版本或影响内容路径的配置变更时递增；旧批次的异步结果直接丢弃 */
export const versionBatch = ref(0);

function isStaleVersion(batch: number, versionId: string): boolean {
  return batch !== versionBatch.value || versionId !== selectedId.value;
}

/** 统一版本切换入口：清空旧版本内容，再按新版本并行加载 */
export function selectVersion(id: string) {
  if (id === selectedId.value) return;
  selectedId.value = id;
  versionBatch.value += 1;
  const batch = versionBatch.value;
  mods.value = [];
  worlds.value = [];
  resourcePacks.value = [];
  modUpdates.value = [];
  modrinthHits.value = [];
  detailMod.value = null;
  if (!isTauri) {
    // 浏览器预览：清空后要立刻补回演示数据，否则切版本就是一片空白
    mods.value = MOCK_MODS;
    worlds.value = MOCK_WORLDS;
    resourcePacks.value = MOCK_RPS;
    return;
  }
  void loadMods(batch);
  void loadWorlds(batch);
  void loadResourcePacks(batch);
}

/** 隔离设置、游戏目录等影响内容路径的配置变更后，重读当前版本内容 */
export function refreshVersionContent() {
  versionBatch.value += 1;
  const batch = versionBatch.value;
  mods.value = [];
  worlds.value = [];
  resourcePacks.value = [];
  modUpdates.value = [];
  modrinthHits.value = [];
  detailMod.value = null;
  if (!isTauri) {
    // 浏览器预览：清空后要立刻补回演示数据，否则切版本就是一片空白
    mods.value = MOCK_MODS;
    worlds.value = MOCK_WORLDS;
    resourcePacks.value = MOCK_RPS;
    return;
  }
  void loadMods(batch);
  void loadWorlds(batch);
  void loadResourcePacks(batch);
}

/* ── 版本 ── */
export async function loadVersions() {
  loading.value = true;
  try {
    if (isTauri) {
      const { invoke } = await import("@tauri-apps/api/core");
      const res = await invoke<{
        gameDir: string;
        isDefault: boolean;
        directoryRevision: number;
        versions: VersionInfo[];
      }>("scan_versions");
      versions.value = res.versions;
      gameDir.value = res.gameDir;
      gameDirIsDefault.value = res.isDefault;
      directoryRevision.value = res.directoryRevision;
      status.value = "已找到 " + res.versions.length + " 个版本";
    } else {
      versions.value = MOCK;
      gameDir.value = "%APPDATA%\\.minecraft";
      status.value = "浏览器预览模式";
    }
    if (versions.value.length && !selectedId.value) {
      selectVersion(versions.value[0].id);
    }
  } catch (e) {
    status.value = "扫描失败";
    pushLog("扫描失败: " + String(e));
  } finally {
    loading.value = false;
  }
}

/* ── 游戏目录 ── */
export async function inspectGameDir(path: string | null): Promise<GameDirInfo | null> {
  if (!isTauri) return null;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke<GameDirInfo>("inspect_game_dir", { path });
  } catch (e) {
    pushLog("预检游戏目录失败: " + String(e));
    showToast("预检失败，看日志");
    return null;
  }
}

export async function switchGameDir(path: string | null): Promise<GameDirInfo | null> {
  if (!isTauri) return null;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const info = await invoke<GameDirInfo>("switch_game_dir", { path });
    pushLog("游戏目录已切换：" + info.resolvedPath);
    showToast("游戏目录已切换");
    await loadVersions();
    if (!versions.value.some((v) => v.id === selectedId.value)) {
      if (versions.value.length) selectVersion(versions.value[0].id);
      else selectedId.value = "";
    }
    refreshVersionContent();
    return info;
  } catch (e) {
    pushLog("切换游戏目录失败: " + String(e));
    showToast("切换失败，看日志");
    return null;
  }
}

export async function openGameDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const dir = await invoke<string>("open_game_dir");
    pushLog("已打开游戏目录：" + dir);
  } catch (e) {
    pushLog("打开游戏目录失败: " + String(e));
  }
}

export async function loadRemote() {
  if (!isTauri) {
    remoteVersions.value = MOCK_REMOTE;
    return;
  }
  if (remoteVersions.value.length) return;
  remoteLoading.value = true;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    remoteVersions.value = await invoke<RemoteVersion[]>("list_remote_versions");
    pushLog("版本清单已加载：" + remoteVersions.value.length + " 个");
  } catch (e) {
    pushLog("获取版本清单失败: " + String(e));
  } finally {
    remoteLoading.value = false;
  }
}

export async function cancelInstall() {
  const versionId = cancellableVersion.value;
  if (!isTauri || !versionId || cancelling.value) return;
  cancelling.value = true;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("cancel_install", { versionId });
    // 等原 install_version 确认中止后再释放安装锁，不能仅在页面上清空进度。
  } catch (e) {
    if (cancellableVersion.value !== versionId) return;
    cancelling.value = false;
    pushLog("取消下载失败：" + String(e));
    showToast("未能取消，请重试");
  }
}

export async function install(id: string): Promise<boolean> {
  if (!isTauri || installingId.value) return false;
  installingId.value = id;
  installPct.value = 0;
  status.value = "正在安装 " + id;
  pushLog("开始安装 " + id);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    cancellableVersion.value = id;
    const count = await invoke<number>("install_version", { versionId: id });
    cancellableVersion.value = "";
    pushLog("安装完成：" + id + "（下载 " + count + " 个文件）");
    status.value = "已安装 " + id;
    await loadVersions();
    selectVersion(id);
    showToast(id + " 安装完成");
    page.value = "home";
    return true;
  } catch (e) {
    const cancelled = String(e) === "安装已取消";
    status.value = cancelled ? "已取消下载 " + id : "安装失败";
    pushLog(cancelled ? status.value + "，已下载的文件可复用" : "安装失败: " + String(e));
    showToast(status.value);
    return false;
  } finally {
    cancellableVersion.value = "";
    cancelling.value = false;
    installingId.value = "";
    installPct.value = 0;
    progress.value = null;
  }
}

/** 装版本 + 顺手装加载器（安装页用） */
export async function installVersionWithLoader(
  versionId: string,
  loader: "vanilla" | "fabric" | "forge" | "neoforge" | "quilt"
) {
  if (!isTauri || installingId.value) return;
  installPickLoader.value = loader;
  const installed = await install(versionId);
  if (!installed || loader === "vanilla") return;
  const exists = versions.value.some((v) => v.id === versionId);
  if (!exists) {
    showToast("原版没装上，加载器跳过");
    return;
  }
  selectedId.value = versionId;
  if (loader === "fabric") await installFabric();
  else if (loader === "quilt") await installQuilt();
  else await installLoader(loader);
}

export async function installFabric() {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;
  installingId.value = v.id;
  status.value = "正在装 Fabric";
  pushLog("给 " + v.gameVersion + " 装 Fabric");
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_fabric", { gameVersion: v.gameVersion });
    pushLog("Fabric 安装完成：" + newId);
    await loadVersions();
    selectedId.value = newId;
    showToast("Fabric 安装完成");
  } catch (e) {
    pushLog("Fabric 安装失败: " + String(e));
  } finally {
    installingId.value = "";
    progress.value = null;
  }
}

export async function installQuilt() {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;
  installingId.value = v.id;
  status.value = "正在装 Quilt";
  pushLog("给 " + v.gameVersion + " 装 Quilt");
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_quilt", { gameVersion: v.gameVersion });
    pushLog("Quilt 安装完成：" + newId);
    await loadVersions();
    selectedId.value = newId;
    showToast("Quilt 安装完成");
  } catch (e) {
    pushLog("Quilt 安装失败: " + String(e));
    showToast("Quilt 安装失败，看日志");
  } finally {
    installingId.value = "";
    progress.value = null;
  }
}

export async function installLoader(kind: "forge" | "neoforge") {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;
  const label = kind === "neoforge" ? "NeoForge" : "Forge";
  const listCmd = kind === "neoforge" ? "list_neoforge_versions" : "list_forge_versions";
  installingId.value = v.id;
  status.value = "正在装 " + label;
  pushLog("查询 " + v.gameVersion + " 的 " + label + " 版本");
  let data: LoaderVersions;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    data = await invoke<LoaderVersions>(listCmd, { gameVersion: v.gameVersion });
  } catch (e) {
    const msg = String(e).replace(/^Error:\s*/, "");
    pushLog(label + " 不可用：" + msg);
    showToast(msg.length > 46 ? label + " 不可用，看日志" : msg);
    installingId.value = "";
    return;
  }
  const target = data.recommended ?? data.latest ?? data.all[data.all.length - 1];
  if (!target) {
    pushLog(label + " 没有可用版本");
    showToast("没有可用的 " + label + " 版本");
    installingId.value = "";
    return;
  }
  pushLog("准备安装 " + label + " " + target);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_forge", {
      gameVersion: v.gameVersion,
      loaderVersion: target,
      neoforge: kind === "neoforge",
    });
    pushLog("安装完成：" + newId);
    await loadVersions();
    selectedId.value = newId;
    showToast(label + " 安装完成");
  } catch (e) {
    pushLog(label + " 安装失败: " + String(e));
    showToast(label + " 安装失败");
  } finally {
    installingId.value = "";
    progress.value = null;
  }
}

export async function confirmDeleteVersion(id: string) {
  if (!isTauri) return;
  try {
    const { ask } = await import("@tauri-apps/plugin-dialog");
    const ok = await ask(
      "删除版本「" + id + "」？\n\n隔离模式下这个版本目录里的 mods、存档、配置会一起删掉，\n删完不能恢复。",
      { title: "删除版本", kind: "warning", okLabel: "删除", cancelLabel: "取消" }
    );
    if (!ok) return;
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_version", { versionId: id });
    pushLog("已删除版本 " + id);
    if (selectedId.value === id) selectedId.value = "";
    await loadVersions();
    showToast("已删除");
  } catch (e) {
    pushLog("删除版本失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

/* ── 启动 ── */
export async function refreshRunning() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const pid = await invoke<number | null>("running_game_pid");
    gameRunning.value = typeof pid === "number";
  } catch {}
}

export async function stopGame() {
  if (!isTauri) return;
  status.value = "正在停止游戏…";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("stop_game");
    pushLog("已发送停止指令");
    gameRunning.value = false;
    status.value = "游戏已停止";
  } catch (e) {
    pushLog("停止游戏失败: " + String(e));
    showToast("停止失败，看日志");
  }
}

export async function launch(server?: string) {
  const v = selected.value;
  if (!v || launching.value) return;
  launching.value = true;
  if (autoLogs.value) showLogs.value = true;
  status.value = "正在启动 " + v.id;
  running.value = true;
  pushLog("准备启动 " + v.id + "（账号 " + (account.value?.username ?? "Player") + "）" + (server ? " · 直连 " + server : ""));
  try {
    if (isTauri) {
      const { invoke } = await import("@tauri-apps/api/core");
      // 微软 token 有效期短，启动前续一次；失效不阻断，游戏会用旧 token 被踢
      if (account.value?.kind === "microsoft") await refreshMicrosoftToken();
      const report = await invoke<{
        javaPath: string;
        javaMajor: number;
        downloaded: number;
        skipped: number;
        nativesExtracted: number;
      }>("launch_game", { versionId: v.id, server: server ?? null });
      pushLog("Java " + report.javaMajor + "：" + report.javaPath);
      pushLog("下载 " + report.downloaded + " · 跳过 " + report.skipped + " · natives " + report.nativesExtracted);
    } else {
      await new Promise((r) => setTimeout(r, 800));
    }
    pushLog("游戏进程已拉起");
    status.value = "游戏已启动";
    await refreshRunning();
  } catch (e) {
    pushLog("启动失败: " + String(e));
    status.value = "启动失败";
    gameRunning.value = false;
  } finally {
    launching.value = false;
    running.value = false;
    progress.value = null;
  }
}

/* ── 模组 ── */
export async function loadMods(batch?: number) {
  if (!isTauri) { mods.value = MOCK_MODS; return; }
  const versionId = selectedId.value;
  if (!versionId) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const list = await invoke<ModInfo[]>("scan_mods", { versionId });
    if (batch !== undefined && isStaleVersion(batch, versionId)) return;
    mods.value = list;
  } catch (e) {
    pushLog("读取模组失败: " + String(e));
  }
}

export async function toggleMod(m: ModInfo) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newName = await invoke<string>("set_mod_enabled", {
      versionId,
      fileName: m.fileName,
      enabled: !m.enabled,
    });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的模组操作：" + newName);
      return;
    }
    pushLog((m.enabled ? "禁用" : "启用") + "模组：" + newName);
    await loadMods(batch);
  } catch (e) {
    pushLog("切换模组状态失败: " + String(e));
  }
}

export async function deleteMod(m: ModInfo) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_mod", { versionId, fileName: m.fileName });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的删除结果");
      return;
    }
    pushLog("已删除模组：" + m.name);
    if (detailMod.value?.fileName === m.fileName) detailMod.value = null;
    await loadMods(batch);
    showToast("已删除");
  } catch (e) {
    pushLog("删除模组失败: " + String(e));
  }
}

export async function searchModrinth() {
  const q = modrinthQuery.value.trim();
  if (!q || !isTauri) return;
  modrinthBusy.value = true;
  try {
    const inst = selected.value;
    const loader = inst ? (inst.loader === "vanilla" ? "" : inst.loader) : "";
    const gameVersion = inst?.gameVersion ?? "";
    const { invoke } = await import("@tauri-apps/api/core");
    const res = await invoke<{ hits: ModrinthHit[]; totalHits: number }>("search_modrinth", {
      query: q,
      gameVersion: gameVersion || null,
      loader: loader || null,
      offset: 0,
      limit: 20,
    });
    modrinthHits.value = res.hits;
    pushLog("Modrinth 搜索「" + q + "」：共 " + res.totalHits + " 条，取前 " + res.hits.length + " 条");
  } catch (e) {
    pushLog("Modrinth 搜索失败: " + String(e));
    showToast("搜索失败，看日志");
  } finally {
    modrinthBusy.value = false;
  }
}

export async function installFromModrinth(hit: ModrinthHit) {
  if (!isTauri || installingModId.value) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  installingModId.value = hit.projectId;
  pushLog("开始安装 " + hit.title + "…");
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const info = await invoke<ModInfo>("install_modrinth_mod", {
      versionId,
      projectId: hit.projectId,
    });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的模组安装：" + info.name);
      return;
    }
    pushLog("已安装 " + info.name + " " + info.version + " → " + info.fileName);
    showToast(info.name + " 安装完成");
    await loadMods(batch);
  } catch (e) {
    pushLog("安装模组失败: " + String(e));
    showToast("安装失败，看日志");
  } finally {
    installingModId.value = "";
  }
}

export async function checkModUpdates() {
  if (!isTauri || updateChecking.value) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  updateChecking.value = true;
  status.value = "正在检查模组更新…";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const updates = await invoke<ModUpdate[]>("check_mod_updates", { versionId });
    if (versionId !== selectedId.value) return;
    modUpdates.value = updates;
    pushLog(updates.length ? "发现 " + updates.length + " 个可更新模组" : "所有模组都是最新版");
    showToast(updates.length ? updates.length + " 个可更新" : "已是最新");
  } catch (e) {
    pushLog("检查更新失败: " + String(e));
    showToast("检查失败，看日志");
  } finally {
    updateChecking.value = false;
    if (versionId === selectedId.value) status.value = "就绪";
  }
}

export async function applyUpdate(u: ModUpdate) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("apply_mod_update", { versionId, update: u });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的更新结果");
      return;
    }
    pushLog(u.name + " 已更新到 " + u.latestVersion);
    modUpdates.value = modUpdates.value.filter((x) => x.fileName !== u.fileName);
    await loadMods(batch);
    showToast("更新完成");
  } catch (e) {
    pushLog("应用更新失败: " + String(e));
    showToast("更新失败，看日志");
  }
}

export async function openModsDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const p = await invoke<string>("open_mods_dir", { versionId: selectedId.value });
    pushLog("已打开 mods：" + p);
  } catch (e) {
    pushLog("打开 mods 失败: " + String(e));
  }
}

/* ── 资源包 / 存档 ── */
export async function loadResourcePacks(batch?: number) {
  if (!isTauri) { resourcePacks.value = MOCK_RPS; return; }
  const versionId = selectedId.value;
  if (!versionId) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const list = await invoke<ResourcePackInfo[]>("scan_resourcepacks", { versionId });
    if (batch !== undefined && isStaleVersion(batch, versionId)) return;
    resourcePacks.value = list;
  } catch (e) {
    pushLog("读取资源包失败: " + String(e));
  }
}

export async function loadWorlds(batch?: number) {
  if (!isTauri) { worlds.value = MOCK_WORLDS; return; }
  const versionId = selectedId.value;
  if (!versionId) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const list = await invoke<WorldInfo[]>("scan_worlds", { versionId });
    if (batch !== undefined && isStaleVersion(batch, versionId)) return;
    worlds.value = list;
  } catch (e) {
    pushLog("读取存档失败: " + String(e));
  }
}

export async function deleteResourcePack(fileName: string) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_resourcepack", { versionId, fileName });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的删除结果");
      return;
    }
    pushLog("已删除资源包：" + fileName);
    await loadResourcePacks(batch);
    showToast("已删除");
  } catch (e) {
    pushLog("删除失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

export async function openResourcePacksDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const dir = await invoke<string>("open_resourcepacks_dir", { versionId: selectedId.value });
    pushLog("已打开资源包目录：" + dir);
  } catch (e) {
    pushLog("打开目录失败: " + String(e));
  }
}

/** 选 ZIP 并导入到当前版本；同名拒绝，不覆盖已有文件 */
export async function importResourcePack() {
  if (!isTauri || !selectedId.value) return;
  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const picked = await open({
      multiple: false,
      title: "选择资源包 ZIP",
      filters: [{ name: "资源包", extensions: ["zip"] }],
    });
    if (!picked || Array.isArray(picked)) {
      pushLog("导入资源包：未选择文件");
      return;
    }
    const { invoke } = await import("@tauri-apps/api/core");
    const path = await invoke<string>("import_resourcepack", { versionId: selectedId.value, sourcePath: picked });
    pushLog("已导入资源包：" + path);
    showToast("导入完成");
    await loadResourcePacks(versionBatch.value);
  } catch (e) {
    pushLog("导入资源包失败: " + String(e));
    showToast("导入失败，看日志");
  }
}

export async function backupWorld(dirName: string) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const path = await invoke<string>("backup_world", { versionId, dirName });
    pushLog("已备份存档：" + path);
    showToast("备份完成");
  } catch (e) {
    pushLog("备份失败: " + String(e));
    showToast("备份失败，看日志");
  }
}

/* ── 存档复制（跨版本 / 共享目录） ── */
export const sharedWorlds = ref<WorldInfo[]>([]);

export async function loadSharedWorlds() {
  if (!isTauri) { sharedWorlds.value = []; return; }
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    sharedWorlds.value = await invoke<WorldInfo[]>("scan_shared_worlds");
  } catch (e) {
    pushLog("读取共享存档失败: " + String(e));
  }
}

/** 把当前版本的世界复制到另一个版本（targetVersionId 为空串表示共享目录） */
export async function copyWorld(dirName: string, targetVersionId: string) {
  if (!isTauri) return null;
  const versionId = selectedId.value;
  if (!versionId) return null;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const path = await invoke<string>("copy_world", { sourceVersionId: versionId, dirName, targetVersionId });
    pushLog("已复制存档到：" + path);
    showToast("复制完成");
    await loadWorlds(versionBatch.value);
    await loadSharedWorlds();
    return path;
  } catch (e) {
    pushLog("复制存档失败: " + String(e));
    showToast("复制失败，看日志");
    return null;
  }
}

/** 把共享目录的世界复制到当前版本 */
export async function copySharedWorld(dirName: string) {
  if (!isTauri) return null;
  const versionId = selectedId.value;
  if (!versionId) return null;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const path = await invoke<string>("copy_world", { sourceVersionId: "", dirName, targetVersionId: versionId });
    pushLog("已从共享目录复制存档：" + path);
    showToast("已复制到当前版本");
    await loadWorlds(versionBatch.value);
    return path;
  } catch (e) {
    pushLog("复制共享存档失败: " + String(e));
    showToast("复制失败，看日志");
    return null;
  }
}

export async function deleteWorld(dirName: string) {
  if (!isTauri) return;
  const versionId = selectedId.value;
  if (!versionId) return;
  const batch = versionBatch.value;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_world", { versionId, dirName });
    if (isStaleVersion(batch, versionId)) {
      pushLog("版本已切换，忽略旧版本的删除结果");
      return;
    }
    pushLog("已删除存档：" + dirName);
    await loadWorlds(batch);
    showToast("已删除");
  } catch (e) {
    pushLog("删除存档失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

export async function openSavesDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const dir = await invoke<string>("open_saves_dir", { versionId: selectedId.value });
    pushLog("已打开存档目录：" + dir);
  } catch (e) {
    pushLog("打开目录失败: " + String(e));
  }
}

export async function importWorld() {
  if (!isTauri) return;
  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const picked = await open({ multiple: false, filters: [{ name: "世界存档", extensions: ["zip"] }] });
    if (!picked || typeof picked !== "string") return;
    const { invoke } = await import("@tauri-apps/api/core");
    const dest = await invoke<string>("import_world", { versionId: selectedId.value, sourcePath: picked });
    pushLog("已导入世界：" + dest);
    await loadWorlds();
    showToast("导入完成");
  } catch (e) {
    pushLog("导入世界失败: " + String(e));
    showToast("导入失败，看日志");
  }
}

/* ── 游戏数据迁移 ── */

export function migrationPhaseText(task: MigrationTask): string {
  switch (task.phase) {
    case "copying": return "复制中";
    case "verifying": return "校验中";
    case "ready": return "副本已就绪";
    case "completed": return "迁移完成";
    case "copied": return "复制完成";
    case "cancelled": return "已停止，可继续";
    case "failed": return "迁移失败";
    default: return task.message || "未知状态";
  }
}

/// 迁移完成后重读配置与版本列表：自动切换改的是 config.json，界面状态不会自己更新
export async function refreshAfterMigration() {
  try {
    await loadConfig();
    await loadVersions();
    await refreshVersionContent();
    showToast("迁移完成，已切换到新目录");
    pushLog("迁移完成，游戏目录已更新：" + (config.value.gameDir || "%APPDATA%\\.minecraft"));
  } catch (e) {
    pushLog("迁移后刷新失败: " + String(e));
  }
}

export async function refreshMigrationStatus() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationTask.value = (await invoke<MigrationTask | null>("get_game_migration_status")) ?? null;
  } catch (e) {
    pushLog("读取迁移状态失败: " + String(e));
  }
}

export async function pickMigrationTarget() {
  if (!isTauri) return;
  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const picked = await open({ directory: true, multiple: false, title: "选择新的游戏目录（空目录或尚不存在）" });
    // 对话框偶尔会返回 null（取消）或数组，写条日志，别让「点了没反应」变成玄学
    if (!picked || typeof picked !== "string") {
      pushLog("选择迁移目标：没有拿到路径（返回值 " + JSON.stringify(picked) + "）");
      return;
    }
    pushLog("已选择迁移目标：" + picked);
    await planMigration(picked);
  } catch (e) {
    pushLog("选择目录失败: " + String(e));
  }
}

export async function planMigration(target: string) {
  if (!isTauri) return;
  migrationBusy.value = true;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationPlan.value = await invoke<MigrationPlan>("plan_game_migration", { target });
    migrationShowPlan.value = true;
    pushLog("迁移计划已生成：可以开始=" + migrationPlan.value.canProceed + "，目标 " + migrationPlan.value.targetDir);
  } catch (e) {
    pushLog("生成迁移计划失败: " + String(e));
    showToast("生成迁移计划失败，看日志");
  } finally {
    migrationBusy.value = false;
  }
}

export async function startMigration() {
  const plan = migrationPlan.value;
  if (!plan) return;
  migrationBusy.value = true;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationTask.value = await invoke<MigrationTask>("start_game_migration", {
      target: plan.targetDir,
      selection: migrationSelection.value,
      autoSwitch: migrationAutoSwitch.value,
    });
    migrationShowPlan.value = false;
    showToast("开始复制游戏数据");
  } catch (e) {
    pushLog("开始迁移失败: " + String(e));
    showToast("开始迁移失败，看日志");
  } finally {
    migrationBusy.value = false;
  }
}

export async function cancelMigration() {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationTask.value = await invoke<MigrationTask>("cancel_game_migration");
    showToast("已请求停止");
  } catch (e) {
    pushLog("停止迁移失败: " + String(e));
  }
}

export async function resumeMigration() {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationTask.value = await invoke<MigrationTask>("resume_game_migration");
    showToast("继续复制");
  } catch (e) {
    pushLog("继续迁移失败: " + String(e));
    showToast("无法继续，看日志");
  }
}

export async function applyMigration() {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    migrationTask.value = await invoke<MigrationTask>("apply_game_migration");
    await loadVersions();
    await loadConfig();
    await refreshVersionContent();
    showToast("已切换到新目录");
  } catch (e) {
    pushLog("切换目录失败: " + String(e));
    showToast("切换失败，看日志");
  }
}

export async function discardMigration() {
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("discard_game_migration");
    migrationDiscardConfirm.value = false;
    migrationTask.value = null;
    showToast("已清理未完成副本");
  } catch (e) {
    pushLog("清理失败: " + String(e));
    showToast("清理失败，看日志");
  }
}

/* ── 初始化 ── */
export async function initLauncher() {
  try {
    if (localStorage.getItem("mc-launcher:rail") === "1") railCollapsed.value = true;
  } catch {}
  await loadVersions();
  await loadAccounts();
  await loadConfig();
  await refreshRunning();
  await refreshMigrationStatus();
  if (isTauri) {
    try {
      const { listen } = await import("@tauri-apps/api/event");
      await listen<MigrationTask>("migration-progress", (e) => {
        migrationTask.value = e.payload;
        // 勾了自动切换时，后端切完目录只改配置文件，前端得自己重读，否则界面还显示旧路径
        if (e.payload.phase === "completed") void refreshAfterMigration();
      });
      await listen<DownloadProgress>("download-progress", (e) => {
        progress.value = e.payload;
        if (installingId.value && e.payload.total > 0) {
          installPct.value = Math.round((e.payload.done / e.payload.total) * 100);
        }
      });
      await listen<{ message: string }>("launcher-log", (e) => {
        pushLog(e.payload.message);
      });
      await listen<{ line: string }>("game-log", (e) => {
        pushLog(e.payload.line);
      });
      await listen<{ version: string; code: number }>("game-exit", (e) => {
        const { version, code } = e.payload;
        pushLog("游戏已退出（" + version + "，退出码 " + code + "）");
        status.value = code === 0 ? "游戏已退出" : "游戏退出，代码 " + code;
        running.value = false;
        gameRunning.value = false;
      });
    } catch (e) {
      pushLog("事件监听失败: " + String(e));
    }
  }
}
