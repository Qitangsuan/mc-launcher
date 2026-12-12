<script setup lang="ts">
import { ref, computed, onMounted, nextTick, watch } from "vue";

interface VersionInfo {
  id: string;
  gameVersion: string;
  loader: string;
  javaMajor: number | null;
}

interface RemoteVersion {
  id: string;
  type: string;
  releaseTime: string;
}

interface DownloadProgress {
  stage: string;
  done: number;
  total: number;
}

interface Account {
  username: string;
  uuid: string;
  accessToken: string;
  userType: string;
  kind: string;
}

interface AccountStore {
  accounts: Account[];
  current: number;
}

interface LoaderVersions {
  latest: string | null;
  recommended: string | null;
  all: string[];
}

type Sheet = "install" | "settings" | "content" | null;

const versions = ref<VersionInfo[]>([]);
const selectedId = ref("");
const loading = ref(true);
const launching = ref(false);
const status = ref("就绪");
const running = ref(false);
const gameDir = ref("");
const logs = ref<string[]>([]);

const remoteVersions = ref<RemoteVersion[]>([]);
const remoteLoading = ref(false);
const installingId = ref("");
const installPct = ref(0);
const progress = ref<DownloadProgress | null>(null);

const sheet = ref<Sheet>(null);
const installSearch = ref("");
const installFilter = ref<"all" | "release" | "snapshot">("all");
const showLogs = ref(false);
const autoLogs = ref(true);
const toast = ref("");
let toastTimer: ReturnType<typeof setTimeout> | null = null;

const accountStore = ref<AccountStore>({ accounts: [], current: 0 });
const account = computed(
  () => accountStore.value.accounts[accountStore.value.current] ?? null
);
const nameInput = ref("");

/** 启动器配置（与 Rust 端 LauncherConfig 同构） */
interface LauncherConfig {
  microsoftClientId: string;
  isolateVersions: boolean;
  maxMemoryMb: number | null;
  minMemoryMb: number | null;
  jvmArgs: string;
  gameArgs: string;
  downloadSource: string;
  authlibServer: string;
}

const config = ref<LauncherConfig>({
  microsoftClientId: "",
  isolateVersions: true,
  maxMemoryMb: null,
  minMemoryMb: null,
  jvmArgs: "",
  gameArgs: "",
  downloadSource: "mirror",
  authlibServer: "",
});

const configSaved = ref<LauncherConfig>({ ...config.value });

/** 游戏是否在跑（决定启动按钮显示"启动"还是"停止"） */
const gameRunning = ref(false);

/** 微软登录默认隐藏（缺 Azure client_id；后端 core/microsoft.rs 实现完整） */
const MS_LOGIN_ENABLED = false;

/** 设置是否改过（决定「保存」按钮的强调程度） */
const configDirty = computed(() => {
  return (
    config.value.isolateVersions !== configSaved.value.isolateVersions ||
    config.value.maxMemoryMb !== configSaved.value.maxMemoryMb ||
    config.value.minMemoryMb !== configSaved.value.minMemoryMb ||
    config.value.jvmArgs !== configSaved.value.jvmArgs ||
    config.value.gameArgs !== configSaved.value.gameArgs ||
    config.value.downloadSource !== configSaved.value.downloadSource
  );
});

/** 当前内容抽屉的标签页 */
type ContentTab = "mods" | "resourcepacks" | "worlds";
const contentTab = ref<ContentTab>("resourcepacks");

interface ResourcePackInfo {
  fileName: string;
  displayName: string;
  sizeBytes: number;
  path: string;
}

interface WorldInfo {
  dirName: string;
  displayName: string;
  sizeBytes: number;
  lastPlayed: number;
  path: string;
}

interface ModInfo {
  fileName: string;
  name: string;
  modId: string;
  version: string;
  enabled: boolean;
  sizeBytes: number;
  loader: string;
}

interface ModUpdate {
  fileName: string;
  name: string;
  currentVersion: string;
  latestVersion: string;
  downloadUrl: string;
  newFileName: string;
}

const modUpdates = ref<ModUpdate[]>([]);
const updateChecking = ref(false);

/** 检查所有本地模组的更新 */
async function checkModUpdates() {
  if (!isTauri || updateChecking.value) return;
  updateChecking.value = true;
  status.value = "正在检查模组更新…";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const updates = await invoke<ModUpdate[]>("check_mod_updates", {
      versionId: selectedId.value,
    });
    modUpdates.value = updates;
    pushLog(
      updates.length
        ? `发现 ${updates.length} 个可更新模组`
        : "所有模组都是最新版"
    );
    showToast(updates.length ? `${updates.length} 个可更新` : "已是最新");
  } catch (e) {
    pushLog("检查更新失败: " + String(e));
    showToast("检查失败，看日志");
  } finally {
    updateChecking.value = false;
    status.value = "就绪";
  }
}

/** 应用一条更新 */
async function applyUpdate(u: ModUpdate) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("apply_mod_update", { versionId: selectedId.value, update: u });
    pushLog(`${u.name} 已更新到 ${u.latestVersion}`);
    modUpdates.value = modUpdates.value.filter((x) => x.fileName !== u.fileName);
    await loadMods();
    showToast("更新完成");
  } catch (e) {
    pushLog("应用更新失败: " + String(e));
    showToast("更新失败，看日志");
  }
}

interface ModrinthHit {
  projectId: string;
  title: string;
  description: string;
  downloads: number;
  iconUrl: string | null;
}

const mods = ref<ModInfo[]>([]);
const modrinthHits = ref<ModrinthHit[]>([]);
const modrinthQuery = ref("");
const modrinthBusy = ref(false);
const installingModId = ref("");

async function loadMods() {
  if (!isTauri || !selectedId.value) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    mods.value = await invoke<ModInfo[]>("scan_mods", {
      versionId: selectedId.value,
    });
  } catch (e) {
    pushLog("读取模组失败: " + String(e));
  }
}

async function toggleMod(m: ModInfo) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newName = await invoke<string>("set_mod_enabled", {
      versionId: selectedId.value,
      fileName: m.fileName,
      enabled: !m.enabled,
    });
    pushLog(`${m.enabled ? "禁用" : "启用"}模组：${newName}`);
    await loadMods();
  } catch (e) {
    pushLog("切换模组状态失败: " + String(e));
  }
}

async function deleteMod(m: ModInfo) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_mod", {
      versionId: selectedId.value,
      fileName: m.fileName,
    });
    pushLog(`已删除模组：${m.name}`);
    await loadMods();
    showToast("已删除");
  } catch (e) {
    pushLog("删除模组失败: " + String(e));
  }
}

async function searchModrinth() {
  const q = modrinthQuery.value.trim();
  if (!q || !isTauri) return;
  modrinthBusy.value = true;
  try {
    // 用当前实例的 loader / 游戏版本过滤；拿不到就不传，让后端不过滤
    const inst = selected.value;
    const loader = inst
      ? inst.loader === "vanilla"
        ? ""
        : inst.loader
      : "";
    const gameVersion = inst?.gameVersion ?? "";
    const { invoke } = await import("@tauri-apps/api/core");
    const res = await invoke<{ hits: ModrinthHit[]; totalHits: number }>(
      "search_modrinth",
      {
        query: q,
        gameVersion: gameVersion || null,
        loader: loader || null,
        offset: 0,
        limit: 20,
      }
    );
    modrinthHits.value = res.hits;
    pushLog(`Modrinth 搜索「${q}」：共 ${res.totalHits} 条，取前 ${res.hits.length} 条`);
  } catch (e) {
    pushLog("Modrinth 搜索失败: " + String(e));
    showToast("搜索失败，看日志");
  } finally {
    modrinthBusy.value = false;
  }
}

async function installFromModrinth(hit: ModrinthHit) {
  if (!isTauri || installingModId.value) return;
  installingModId.value = hit.projectId;
  pushLog(`开始安装 ${hit.title}…`);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const info = await invoke<ModInfo>("install_modrinth_mod", {
      versionId: selectedId.value,
      projectId: hit.projectId,
    });
    pushLog(`已安装 ${info.name} ${info.version} → ${info.fileName}`);
    showToast(`${info.name} 安装完成`);
    await loadMods();
  } catch (e) {
    pushLog("安装模组失败: " + String(e));
    showToast("安装失败，看日志");
  } finally {
    installingModId.value = "";
  }
}


const resourcePacks = ref<ResourcePackInfo[]>([]);
const worlds = ref<WorldInfo[]>([]);
const contentLoading = ref(false);

async function loadResourcePacks() {
  if (!isTauri || !selectedId.value) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    resourcePacks.value = await invoke<ResourcePackInfo[]>(
      "scan_resourcepacks",
      { versionId: selectedId.value }
    );
  } catch (e) {
    pushLog("读取资源包失败: " + String(e));
  }
}

async function loadWorlds() {
  if (!isTauri || !selectedId.value) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    worlds.value = await invoke<WorldInfo[]>("scan_worlds", {
      versionId: selectedId.value,
    });
  } catch (e) {
    pushLog("读取存档失败: " + String(e));
  }
}

async function openContent(tab: ContentTab) {
  contentTab.value = tab;
  openSheet("content");
  contentLoading.value = true;
  try {
    if (tab === "resourcepacks") await loadResourcePacks();
    else if (tab === "worlds") await loadWorlds();
    else if (tab === "mods") await loadMods();
  } finally {
    contentLoading.value = false;
  }
}

async function deleteResourcePack(fileName: string) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_resourcepack", {
      versionId: selectedId.value,
      fileName,
    });
    pushLog(`已删除资源包：${fileName}`);
    await loadResourcePacks();
    showToast("已删除");
  } catch (e) {
    pushLog("删除失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

async function openResourcePacksDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const dir = await invoke<string>("open_resourcepacks_dir", {
      versionId: selectedId.value,
    });
    pushLog("已打开资源包目录：" + dir);
  } catch (e) {
    pushLog("打开目录失败: " + String(e));
  }
}

async function backupWorld(dirName: string) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const path = await invoke<string>("backup_world", {
      versionId: selectedId.value,
      dirName,
    });
    pushLog("已备份存档：" + path);
    showToast("备份完成");
  } catch (e) {
    pushLog("备份失败: " + String(e));
    showToast("备份失败，看日志");
  }
}

async function deleteWorld(dirName: string) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_world", {
      versionId: selectedId.value,
      dirName,
    });
    pushLog(`已删除存档：${dirName}`);
    await loadWorlds();
    showToast("已删除");
  } catch (e) {
    pushLog("删除存档失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

async function openSavesDir() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const dir = await invoke<string>("open_saves_dir", {
      versionId: selectedId.value,
    });
    pushLog("已打开存档目录：" + dir);
  } catch (e) {
    pushLog("打开目录失败: " + String(e));
  }
}

/** 从 zip 导入世界（弹系统文件选择框） */
async function importWorld() {
  if (!isTauri) return;
  try {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const picked = await open({
      multiple: false,
      filters: [{ name: "世界存档", extensions: ["zip"] }],
    });
    if (!picked || typeof picked !== "string") return;
    const { invoke } = await import("@tauri-apps/api/core");
    const dest = await invoke<string>("import_world", {
      versionId: selectedId.value,
      sourcePath: picked,
    });
    pushLog("已导入世界：" + dest);
    await loadWorlds();
    showToast("导入完成");
  } catch (e) {
    pushLog("导入世界失败: " + String(e));
    showToast("导入失败，看日志");
  }
}

/** 字节数转可读 */
function humanSize(bytes: number): string {
  if (bytes < 1024) return bytes + " B";
  if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(0) + " KB";
  if (bytes < 1024 * 1024 * 1024) return (bytes / 1024 / 1024).toFixed(1) + " MB";
  return (bytes / 1024 / 1024 / 1024).toFixed(2) + " GB";
}

function humanTime(unix: number): string {
  if (!unix) return "未知";
  const d = new Date(unix * 1000);
  const now = Date.now();
  const diff = now - unix * 1000;
  if (diff < 86400000) return "今天";
  if (diff < 172800000) return "昨天";
  if (diff < 604800000) return Math.floor(diff / 86400000) + " 天前";
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(
    d.getDate()
  ).padStart(2, "0")}`;
}


async function loadConfig() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const loaded = await invoke<LauncherConfig>("get_config");
    // 后端可能返回 null（None），统一成 undefined 便于 v-model.number 处理
    config.value = { ...loaded };
    configSaved.value = { ...loaded };
  } catch (e) {
    pushLog("读取配置失败: " + String(e));
  }
}

async function saveConfig() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    // 空字符串转 null，避免 Rust 端收到 "" 解析失败
    const payload = {
      ...config.value,
      maxMemoryMb:
        config.value.maxMemoryMb === null ||
        Number.isNaN(config.value.maxMemoryMb)
          ? null
          : config.value.maxMemoryMb,
      minMemoryMb:
        config.value.minMemoryMb === null ||
        Number.isNaN(config.value.minMemoryMb)
          ? null
          : config.value.minMemoryMb,
    };
    await invoke("set_config", { config: payload });
    configSaved.value = { ...config.value };
    showToast("设置已保存");
    pushLog(
      `设置已保存（隔离 ${payload.isolateVersions ? "开" : "关"}，` +
        `内存 ${payload.minMemoryMb ?? "默认"}–${payload.maxMemoryMb ?? "默认"} MB）`
    );
  } catch (e) {
    pushLog("保存设置失败: " + String(e));
    showToast("保存失败，看日志");
  }
}

const isTauri =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const selected = computed(
  () => versions.value.find((v) => v.id === selectedId.value) ?? null
);

const pct = computed(() => {
  const p = progress.value;
  if (!p || p.total <= 0) return 0;
  return Math.min(100, Math.round((p.done / p.total) * 100));
});

const groupedRemote = computed(() => {
  const q = installSearch.value.trim().toLowerCase();
  const list = remoteVersions.value.filter((v) => {
    if (installFilter.value !== "all" && v.type !== installFilter.value) return false;
    if (q && !v.id.toLowerCase().includes(q)) return false;
    return true;
  });
  const releases = list.filter((v) => v.type === "release");
  const snaps = list.filter((v) => v.type !== "release");
  const groups: { label: string; items: RemoteVersion[] }[] = [];
  if (releases.length) groups.push({ label: `正式版 · ${releases.length}`, items: releases });
  if (snaps.length) groups.push({ label: `快照与旧版 · ${snaps.length}`, items: snaps });
  return groups;
});

const installedGames = computed(() => new Set(versions.value.map((v) => v.gameVersion)));

/** 设计稿的草方块配色 */
function cubeColors(loader: string) {
  switch (loader) {
    case "fabric":
      return { top: "#d9cba0", left: "#b3a67f", right: "#8f8462" };
    case "forge":
      return { top: "#7fa8e0", left: "#6386b4", right: "#4a678d" };
    case "neoforge":
      return { top: "#e0955f", left: "#b97a4c", right: "#8f5d39" };
    default:
      return { top: "#5fa84e", left: "#9c6b3f", right: "#7a5130" };
  }
}

function loaderLabel(loader: string) {
  if (loader === "fabric") return "Fabric";
  if (loader === "forge") return "Forge";
  if (loader === "neoforge") return "NeoForge";
  return "原版";
}

function loaderColor(loader: string) {
  if (loader === "fabric") return "var(--fabric)";
  if (loader === "forge") return "var(--forge)";
  if (loader === "neoforge") return "var(--neo)";
  return "var(--text3)";
}

function chipStyle(loader: string) {
  if (loader === "fabric") return "color: var(--fabric); background: rgba(217,203,160,.12)";
  if (loader === "forge") return "color: var(--forge); background: rgba(127,168,224,.12)";
  if (loader === "neoforge") return "color: var(--neo); background: rgba(224,149,95,.12)";
  return "color: var(--text2); background: var(--bg3)";
}

const logEl = ref<HTMLElement | null>(null);

watch(
  () => logs.value.length,
  async () => {
    await nextTick();
    if (logEl.value) logEl.value.scrollTop = logEl.value.scrollHeight;
  }
);

function showToast(msg: string) {
  toast.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (toast.value = ""), 1800);
}

function pushLog(msg: string) {
  const t = new Date().toLocaleTimeString("zh-CN", { hour12: false });
  logs.value.push(`[${t}] ${msg}`);
  if (logs.value.length > 400) logs.value.shift();
}

const MOCK: VersionInfo[] = [
  { id: "1.20.4", gameVersion: "1.20.4", loader: "fabric", javaMajor: 17 },
  { id: "1.21.4", gameVersion: "1.21.4", loader: "vanilla", javaMajor: 21 },
  { id: "1.20.1-forge-47.2.0", gameVersion: "1.20.1", loader: "forge", javaMajor: 17 },
  { id: "1.12.2", gameVersion: "1.12.2", loader: "vanilla", javaMajor: 8 },
];

const MOCK_REMOTE: RemoteVersion[] = [
  { id: "1.21.4", type: "release", releaseTime: "" },
  { id: "1.21.3", type: "release", releaseTime: "" },
  { id: "1.20.6", type: "release", releaseTime: "" },
  { id: "1.20.4", type: "release", releaseTime: "" },
  { id: "1.20.1", type: "release", releaseTime: "" },
  { id: "1.19.4", type: "release", releaseTime: "" },
  { id: "1.12.2", type: "release", releaseTime: "" },
  { id: "25w03a", type: "snapshot", releaseTime: "" },
  { id: "24w46a", type: "snapshot", releaseTime: "" },
];

async function loadVersions() {
  loading.value = true;
  try {
    if (isTauri) {
      const { invoke } = await import("@tauri-apps/api/core");
      const res = await invoke<{ gameDir: string; versions: VersionInfo[] }>(
        "scan_versions"
      );
      versions.value = res.versions;
      gameDir.value = res.gameDir;
      status.value = `已找到 ${res.versions.length} 个版本`;
    } else {
      versions.value = MOCK;
      gameDir.value = "%APPDATA%\\.minecraft";
      status.value = "浏览器预览模式";
    }
    if (versions.value.length && !selectedId.value) {
      selectedId.value = versions.value[0].id;
    }
  } catch (e) {
    status.value = "扫描失败";
    pushLog("扫描失败: " + String(e));
  } finally {
    loading.value = false;
  }
}

async function loadAccounts() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    accountStore.value = await invoke<AccountStore>("get_accounts");
  } catch (e) {
    pushLog("读取账号失败: " + String(e));
  }
}

function openSheet(name: Sheet) {
  sheet.value = name;
  if (name === "install") loadRemote();
}

function closeSheets() {
  sheet.value = null;
}

function toggleLogs(force?: boolean) {
  showLogs.value = force ?? !showLogs.value;
}

function clearLogs() {
  logs.value = [];
}

async function loadRemote() {
  if (!isTauri) {
    remoteVersions.value = MOCK_REMOTE;
    return;
  }
  if (remoteVersions.value.length) return;
  remoteLoading.value = true;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    remoteVersions.value = await invoke<RemoteVersion[]>("list_remote_versions");
    pushLog(`版本清单已加载：${remoteVersions.value.length} 个`);
  } catch (e) {
    pushLog("获取版本清单失败: " + String(e));
  } finally {
    remoteLoading.value = false;
  }
}

async function install(id: string) {
  if (!isTauri || installingId.value) return;
  installingId.value = id;
  installPct.value = 0;
  status.value = `正在安装 ${id}`;
  pushLog(`开始安装 ${id}`);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const count = await invoke<number>("install_version", { versionId: id });
    pushLog(`安装完成：${id}（下载 ${count} 个文件）`);
    status.value = `已安装 ${id}`;
    await loadVersions();
    selectedId.value = id;
    showToast(`${id} 安装完成`);
    closeSheets();
  } catch (e) {
    pushLog("安装失败: " + String(e));
    status.value = "安装失败";
    showToast("安装失败");
  } finally {
    installingId.value = "";
    installPct.value = 0;
    progress.value = null;
  }
}

async function doLoginOffline() {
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
    pushLog(`离线登录：${acc.username}`);
    showToast(`已登录 ${acc.username}`);
  } catch (e) {
    pushLog("登录失败: " + String(e));
  }
}

async function switchAccount(index: number) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("switch_account", { index });
    await loadAccounts();
  } catch (e) {
    pushLog("切换账号失败: " + String(e));
  }
}

async function removeAccount(index: number) {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("remove_account", { index });
    await loadAccounts();
  } catch (e) {
    pushLog("删除账号失败: " + String(e));
  }
}

async function openMods() {
  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const p = await invoke<string>("open_mods_dir");
    pushLog("已打开 mods：" + p);
  } catch (e) {
    pushLog("打开 mods 失败: " + String(e));
  }
}

async function installFabric() {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;
  installingId.value = v.id;
  status.value = "正在装 Fabric";
  pushLog(`给 ${v.gameVersion} 装 Fabric`);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_fabric", { gameVersion: v.gameVersion });
    pushLog(`Fabric 安装完成：${newId}`);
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

async function installQuilt() {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;
  installingId.value = v.id;
  status.value = "正在装 Quilt";
  pushLog(`给 ${v.gameVersion} 装 Quilt`);
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_quilt", {
      gameVersion: v.gameVersion,
    });
    pushLog(`Quilt 安装完成：${newId}`);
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

async function installLoader(kind: "forge" | "neoforge") {
  const v = selected.value;
  if (!v || installingId.value || !isTauri) return;

  const label = kind === "neoforge" ? "NeoForge" : "Forge";
  const listCmd = kind === "neoforge" ? "list_neoforge_versions" : "list_forge_versions";

  installingId.value = v.id;
  status.value = `正在装 ${label}`;
  pushLog(`查询 ${v.gameVersion} 的 ${label} 版本`);

  let data: LoaderVersions;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    data = await invoke<LoaderVersions>(listCmd, { gameVersion: v.gameVersion });
  } catch (e) {
    // 后端的错误通常已经说清楚了（比如 1.20.1 的 NeoForge 国内下不了），直接透给用户
    const msg = String(e).replace(/^Error:\s*/, "");
    pushLog(`${label} 不可用：${msg}`);
    showToast(msg.length > 46 ? `${label} 不可用，看日志` : msg);
    installingId.value = "";
    return;
  }

  const target = data.recommended ?? data.latest ?? data.all[data.all.length - 1];
  if (!target) {
    pushLog(`${label} 没有可用版本`);
    showToast(`没有可用的 ${label} 版本`);
    installingId.value = "";
    return;
  }

  pushLog(`准备安装 ${label} ${target}`);

  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const newId = await invoke<string>("install_forge", {
      gameVersion: v.gameVersion,
      loaderVersion: target,
      neoforge: kind === "neoforge",
    });
    pushLog(`安装完成：${newId}`);
    await loadVersions();
    selectedId.value = newId;
    showToast(`${label} 安装完成`);
  } catch (e) {
    pushLog(`${label} 安装失败: ` + String(e));
    showToast(`${label} 安装失败`);
  } finally {
    installingId.value = "";
    progress.value = null;
  }
}

/** 删除版本：先弹系统确认框说清楚会连带删什么 */
async function confirmDeleteVersion(id: string) {
  if (!isTauri) return;
  try {
    const { ask } = await import("@tauri-apps/plugin-dialog");
    const ok = await ask(
      `删除版本「${id}」？\n\n` +
        `隔离模式下这个版本目录里的 mods、存档、配置会一起删掉，\n` +
        `删完不能恢复。`,
      {
        title: "删除版本",
        kind: "warning",
        okLabel: "删除",
        cancelLabel: "取消",
      }
    );
    if (!ok) return;

    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("delete_version", { versionId: id });
    pushLog(`已删除版本 ${id}`);
    if (selectedId.value === id) selectedId.value = "";
    await loadVersions();
    showToast("已删除");
  } catch (e) {
    pushLog("删除版本失败: " + String(e));
    showToast("删除失败，看日志");
  }
}

/** 从后端问一次当前有没有游戏在跑 */
async function refreshRunning() {  if (!isTauri) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    const pid = await invoke<number | null>("running_game_pid");
    gameRunning.value = typeof pid === "number";
  } catch {
    // 拿不到就保持现状，别误判成"没在跑"让按钮闪
  }
}

async function stopGame() {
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

async function launch() {
  const v = selected.value;
  if (!v || launching.value) return;
  launching.value = true;
  if (autoLogs.value) showLogs.value = true;
  status.value = `正在启动 ${v.id}`;
  running.value = true;
  pushLog(`准备启动 ${v.id}（账号 ${account.value?.username ?? "Player"}）`);
  try {
    if (isTauri) {
      const { invoke } = await import("@tauri-apps/api/core");
      const report = await invoke<{
        javaPath: string;
        javaMajor: number;
        downloaded: number;
        skipped: number;
        nativesExtracted: number;
      }>("launch_game", { versionId: v.id });
      pushLog(`Java ${report.javaMajor}：${report.javaPath}`);
      pushLog(
        `下载 ${report.downloaded} · 跳过 ${report.skipped} · natives ${report.nativesExtracted}`
      );
    } else {
      await new Promise((r) => setTimeout(r, 800));
    }
    pushLog("游戏进程已拉起");
    status.value = "游戏已启动";
    // 注意：这里不能把 gameRunning 置 true——launch_game 返回只代表 spawn 成功。
    // 统一由下面 refreshRunning 拿后端真实 PID 判断，避免前后端状态打架。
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

onMounted(async () => {
  await loadVersions();
  await loadAccounts();
  await loadConfig();
  // 启动时问一次后端：上次会不会留了个还在跑的游戏
  await refreshRunning();

  if (isTauri) {
    try {
      const { listen } = await import("@tauri-apps/api/event");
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
        pushLog(`游戏已退出（${version}，退出码 ${code}）`);
        status.value = code === 0 ? "游戏已退出" : `游戏退出，代码 ${code}`;
        running.value = false;
        gameRunning.value = false;
      });
    } catch (e) {
      pushLog("事件监听失败: " + String(e));
    }
  }
});
</script>

<template>
  <div class="window">
    <!-- 标题栏 -->
    <header class="titlebar">
      <div class="brand">
        <span>
          <svg viewBox="0 0 32 34" width="20" height="22">
            <polygon points="16,2 30,10 16,18 2,10" fill="#5fa84e" />
            <polygon points="2,10 16,18 16,32 2,24" fill="#9c6b3f" />
            <polygon points="30,10 16,18 16,32 30,24" fill="#7a5130" />
          </svg>
        </span>
        <span class="brand-name">MC Launcher</span>
        <span class="brand-ver">0.1.0</span>
      </div>
      <div class="titlebar-actions">
        <button class="iconbtn" title="安装版本" @click="openSheet('install')">
          <svg viewBox="0 0 24 24">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
        <button class="iconbtn" title="设置" @click="openSheet('settings')">
          <svg viewBox="0 0 24 24">
            <circle cx="12" cy="12" r="3" />
            <path
              d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"
            />
          </svg>
        </button>
      </div>
    </header>

    <div class="main">
      <!-- 左侧版本库 -->
      <aside class="rail">
        <div class="rail-head">
          <span class="rail-title">版本库</span>
          <span class="rail-count">{{ versions.length }}</span>
          <button class="iconbtn" title="安装新版本" @click="openSheet('install')">
            <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
          </button>
        </div>

        <div class="rail-list">
          <div v-if="loading" class="install-empty">正在扫描…</div>
          <div v-else-if="!versions.length" class="install-empty">
            还没有版本<br />点右上角下载
          </div>
          <div
            v-for="v in versions"
            :key="v.id"
            class="vitem-wrap"
            :class="{ sel: v.id === selectedId }"
          >
            <button
              class="vitem"
              :class="{ sel: v.id === selectedId }"
              @click="selectedId = v.id"
            >
              <span class="cube">
                <svg viewBox="0 0 32 34" width="24" height="26">
                  <polygon points="16,2 30,10 16,18 2,10" :fill="cubeColors(v.loader).top" />
                  <polygon points="2,10 16,18 16,32 2,24" :fill="cubeColors(v.loader).left" />
                  <polygon points="30,10 16,18 16,32 30,24" :fill="cubeColors(v.loader).right" />
                </svg>
              </span>
              <span class="vinfo">
                <span class="vname">{{ v.id }}</span>
                <span class="vsub">
                  <span class="ldot" :style="{ background: loaderColor(v.loader) }"></span>
                  <span>{{ loaderLabel(v.loader) }}</span>
                  <span>·</span>
                  <span>Java {{ v.javaMajor ?? "?" }}</span>
                </span>
              </span>
            </button>
            <button
              class="vdel"
              title="删除这个版本"
              :disabled="!!installingId"
              @click.stop="confirmDeleteVersion(v.id)"
            >
              <svg viewBox="0 0 24 24">
                <path d="M4 7h16M9 7V5h6v2M10 11v6M14 11v6M6 7l1 13h10l1-13" />
              </svg>
            </button>
          </div>
        </div>

        <div class="rail-foot">
          <button class="acc-chip" title="账号与设置" @click="openSheet('settings')">
            <span class="avatar">
              <svg viewBox="0 0 8 8" width="26" height="26" shape-rendering="crispEdges">
                <rect width="8" height="8" fill="#7a5130" />
                <rect x="0" y="0" width="8" height="2" fill="#3b2a1a" />
                <rect x="1" y="3" width="2" height="1" fill="#fff" />
                <rect x="5" y="3" width="2" height="1" fill="#fff" />
                <rect x="1" y="4" width="2" height="1" fill="#3b6ea5" />
                <rect x="5" y="4" width="2" height="1" fill="#3b6ea5" />
                <rect x="3" y="6" width="2" height="1" fill="#5c3d22" />
              </svg>
            </span>
            <span class="acc-meta">
              <span class="acc-name">{{ account?.username ?? "未登录" }}</span>
              <span class="acc-sub">{{
                account
                  ? account.kind === "microsoft"
                    ? "正版账号"
                    : "离线账号"
                  : "点击添加账号"
              }}</span>
            </span>
            <span class="iconbtn" title="设置">
              <svg viewBox="0 0 24 24">
                <circle cx="12" cy="12" r="3" />
                <path
                  d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"
                />
              </svg>
            </span>
          </button>
        </div>
      </aside>

      <!-- 中央主屏 -->
      <section class="stage">
        <div class="stage-top">
          <span class="overline">当前版本</span>
          <div class="stage-actions">
            <button
              v-if="selected && selected.loader === 'vanilla'"
              class="ghostbtn"
              :disabled="!!installingId"
              @click="installFabric"
            >
              <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
              装 Fabric
            </button>
            <button
              v-if="selected && selected.loader === 'vanilla'"
              class="ghostbtn"
              :disabled="!!installingId"
              @click="installQuilt"
            >
              <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
              装 Quilt
            </button>
            <button
              v-if="selected && selected.loader === 'vanilla'"
              class="ghostbtn"
              :disabled="!!installingId"
              @click="installLoader('forge')"
            >
              <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
              装 Forge
            </button>
            <button
              v-if="selected && selected.loader === 'vanilla'"
              class="ghostbtn"
              :disabled="!!installingId"
              @click="installLoader('neoforge')"
            >
              <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
              装 NeoForge
            </button>
            <button class="ghostbtn" @click="openContent('mods')">
              <svg viewBox="0 0 24 24">
                <path d="M4 7h16M4 12h16M4 17h10" />
              </svg>
              内容管理
            </button>
          </div>
        </div>

        <div v-if="!selected" class="hero">
          <div class="hero-left">
            <h1 class="hero-title">—</h1>
            <p class="hero-note">还没有选择版本。左边挑一个，或者点右上角安装。</p>
          </div>
        </div>

        <template v-else>
          <div class="hero">
            <div class="hero-left">
              <h1 class="hero-title">{{ selected.id }}</h1>
              <div class="hero-meta">
                <span class="lchip" :style="chipStyle(selected.loader)">{{
                  loaderLabel(selected.loader)
                }}</span>
                <span class="metaitem">Java {{ selected.javaMajor ?? "?" }}</span>
                <span class="metasep"></span>
                <span class="metaitem">游戏 {{ selected.gameVersion }}</span>
              </div>
              <p class="hero-note">
                {{
                  selected.loader === "vanilla"
                    ? "原版实例，文件已就绪。可安装 Fabric / Forge / NeoForge 加载器以使用模组。"
                    : `${loaderLabel(selected.loader)} 加载器已就绪，文件完整性校验通过，可直接启动。`
                }}
              </p>
            </div>
            <div class="hero-cube">
              <svg viewBox="0 0 32 34">
                <polygon
                  points="16,2 30,10 16,18 2,10"
                  :fill="cubeColors(selected.loader).top"
                />
                <polygon
                  points="2,10 16,18 16,32 2,24"
                  :fill="cubeColors(selected.loader).left"
                />
                <polygon
                  points="30,10 16,18 16,32 30,24"
                  :fill="cubeColors(selected.loader).right"
                />
              </svg>
            </div>
          </div>
        </template>

        <div class="stage-spacer"></div>

        <div class="progress" :class="{ on: progress && progress.total > 0 }">
          <div class="progress-head">
            <span class="progress-stage">{{ progress?.stage ?? "准备中" }}</span>
            <span class="progress-num"
              >{{ progress?.done ?? 0 }} / {{ progress?.total ?? 0 }}</span
            >
          </div>
          <div class="progress-track">
            <div class="progress-fill" :style="{ width: pct + '%' }"></div>
          </div>
        </div>

        <div class="dock">
          <button class="dock-acc" title="切换账号" @click="openSheet('settings')">
            <span class="avatar">
              <svg viewBox="0 0 8 8" width="30" height="30" shape-rendering="crispEdges">
                <rect width="8" height="8" fill="#7a5130" />
                <rect x="0" y="0" width="8" height="2" fill="#3b2a1a" />
                <rect x="1" y="3" width="2" height="1" fill="#fff" />
                <rect x="5" y="3" width="2" height="1" fill="#fff" />
                <rect x="1" y="4" width="2" height="1" fill="#3b6ea5" />
                <rect x="5" y="4" width="2" height="1" fill="#3b6ea5" />
                <rect x="3" y="6" width="2" height="1" fill="#5c3d22" />
              </svg>
            </span>
            <span>
              <span class="dock-line1"
                >以 {{ account?.username ?? "Player" }} 身份启动</span
              ><br />
              <span class="dock-line2">{{
                account ? "离线账号 · 点击切换" : "点击添加离线账号"
              }}</span>
            </span>
          </button>

          <button
            v-if="gameRunning"
            class="launchbtn stop"
            :disabled="launching"
            @click="stopGame"
          >
            <svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2" /></svg>
            <span>停止游戏</span>
          </button>
          <button v-else class="launchbtn" :disabled="launching || !selected" @click="launch">
            <span v-if="launching" class="spinner"></span>
            <svg v-else viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20" /></svg>
            <span>{{ launching ? "启动中" : "启动游戏" }}</span>
          </button>
        </div>
      </section>
    </div>

    <!-- 日志抽屉 -->
    <div class="logdrawer" :class="{ open: showLogs }">
      <div class="log-inner">
        <div class="log-head">
          <span>运行日志</span>
          <span>· {{ logs.length }} 行</span>
          <span class="spacer"></span>
          <button class="log-mini" @click="clearLogs">清空</button>
          <button class="log-mini" @click="toggleLogs(false)">收起</button>
        </div>
        <div ref="logEl" class="log-body">{{ logs.join("\n") || "（空）" }}</div>
      </div>
    </div>

    <!-- 状态栏 -->
    <footer class="statusbar">
      <span class="statusdot" :class="{ pulse: running }"></span>
      <span class="statustext">{{ status }}</span>
      <span>·</span>
      <span>已找到 {{ versions.length }} 个版本</span>
      <span class="right">
        <span class="statuspath" :title="gameDir">{{ gameDir }}</span>
        <button class="logtoggle" :class="{ open: showLogs }" @click="toggleLogs()">
          <svg viewBox="0 0 10 10"><path d="M3 1.5L7 5L3 8.5" /></svg>
          <span>运行日志</span>
          <span>· {{ logs.length }} 行</span>
        </button>
      </span>
    </footer>

    <!-- 遮罩 -->
    <div class="scrim" :class="{ show: !!sheet }" @click="closeSheets"></div>

    <!-- 安装面板 -->
    <aside class="sheet" :class="{ open: sheet === 'install' }">
      <div class="sheet-head">
        <span class="sheet-title">安装版本</span>
        <span class="sheet-sub">Mojang 官方清单</span>
        <button class="iconbtn" title="关闭" @click="closeSheets">
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
        </button>
      </div>
      <div class="sheet-body">
        <div class="searchwrap">
          <svg viewBox="0 0 24 24">
            <circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" />
          </svg>
          <input
            v-model="installSearch"
            class="searchinput"
            type="text"
            placeholder="搜索版本，如 1.20.4"
          />
        </div>

        <div class="segbar">
          <button class="seg" :class="{ on: installFilter === 'all' }" @click="installFilter = 'all'">
            全部
          </button>
          <button
            class="seg"
            :class="{ on: installFilter === 'release' }"
            @click="installFilter = 'release'"
          >
            正式版
          </button>
          <button
            class="seg"
            :class="{ on: installFilter === 'snapshot' }"
            @click="installFilter = 'snapshot'"
          >
            快照
          </button>
        </div>

        <div v-if="remoteLoading" class="install-empty">获取版本清单…</div>
        <div v-else-if="!groupedRemote.length" class="install-empty">
          没有匹配的版本
        </div>
        <template v-else>
          <div v-for="g in groupedRemote" :key="g.label">
            <div class="grouphead">{{ g.label }}</div>
            <div v-for="r in g.items" :key="r.id" class="irow">
              <span class="iname">{{ r.id }}</span>
              <span class="tag" :class="r.type === 'release' ? 'rel' : 'snap'">{{
                r.type === "release" ? "正式" : "快照"
              }}</span>
              <span v-if="r.id === installingId" class="ipct">{{ installPct }}%</span>
              <span v-else-if="installedGames.has(r.id)" class="idone">
                <svg viewBox="0 0 24 24"><path d="M4 12.5l5 5L20 6.5" /></svg>
                已安装
              </span>
              <button v-else class="ibtn" :disabled="!!installingId" @click="install(r.id)">
                安装
              </button>
            </div>
          </div>
        </template>
      </div>
    </aside>

    <!-- 设置面板 -->
    <aside class="sheet" :class="{ open: sheet === 'settings' }">
      <div class="sheet-head">
        <span class="sheet-title">设置</span>
        <span class="sheet-sub">账号 · 目录 · 日志</span>
        <button class="iconbtn" title="关闭" @click="closeSheets">
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
        </button>
      </div>
      <div class="sheet-body">
        <div class="sec">
          <div class="sec-label">账号</div>
          <div
            v-for="(acc, i) in accountStore.accounts"
            :key="acc.uuid"
            class="accrow"
            @click="switchAccount(i)"
          >
            <span class="nm">{{ acc.username }}</span>
            <span class="kindtag">{{ acc.kind === "microsoft" ? "正版" : "离线" }}</span>
            <span v-if="i === accountStore.current" class="curmark">当前</span>
            <button class="accdel" title="删除" @click.stop="removeAccount(i)">
              <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
            </button>
          </div>

          <div class="addrow">
            <input
              v-model="nameInput"
              class="textinput"
              maxlength="16"
              placeholder="离线用户名"
              @keyup.enter="doLoginOffline"
            />
            <button class="solidbtn" @click="doLoginOffline">离线登录</button>
          </div>
        </div>

        <div class="sec">
          <div class="sec-label">游戏目录</div>
          <code class="pathcode">{{ gameDir || "%APPDATA%\\.minecraft" }}</code>
          <div class="toolrow">
            <button class="ghostbtn" @click="openMods">
              <svg viewBox="0 0 24 24">
                <path
                  d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
                />
              </svg>
              打开 mods 文件夹
            </button>
          </div>
        </div>

        <div class="sec">
          <div class="sec-label">启动设置</div>

          <div class="toggleRow">
            <span class="lbl">版本隔离</span>
            <button
              class="switch"
              :class="{ on: config.isolateVersions }"
              title="每个版本独立的 mods / saves / config"
              @click="config.isolateVersions = !config.isolateVersions"
            ></button>
          </div>
          <p class="about-sub" style="margin: 2px 0 12px">
            开启后 mods、存档、配置各版本独立（HMCL 默认行为）；关闭则所有版本共用根目录
          </p>

          <div class="memrow">
            <label class="memlabel">最小内存</label>
            <input
              v-model.number="config.minMemoryMb"
              class="textinput meminput"
              type="number"
              min="256"
              step="256"
              placeholder="默认"
            />
            <span class="memunit">MB</span>
          </div>
          <div class="memrow">
            <label class="memlabel">最大内存</label>
            <input
              v-model.number="config.maxMemoryMb"
              class="textinput meminput"
              type="number"
              min="512"
              step="512"
              placeholder="默认"
            />
            <span class="memunit">MB</span>
          </div>

          <div style="margin-top: 12px">
            <label class="memlabel">JVM 参数</label>
            <input
              v-model="config.jvmArgs"
              class="textinput"
              style="margin-top: 6px"
              placeholder="例如 -XX:+UseG1GC -XX:MaxGCPauseMillis=50"
            />
          </div>
          <div style="margin-top: 10px">
            <label class="memlabel">游戏参数</label>
            <input
              v-model="config.gameArgs"
              class="textinput"
              style="margin-top: 6px"
              placeholder="例如 --fullscreen"
            />
          </div>

          <div style="margin-top: 12px">
            <label class="memlabel">下载源</label>
            <div style="display: flex; gap: 6px; margin-top: 6px">
              <button
                class="ghostbtn"
                :style="config.downloadSource === 'mirror' ? 'border-color: var(--green); color: var(--green)' : ''"
                @click="config.downloadSource = 'mirror'"
              >
                镜像（快）
              </button>
              <button
                class="ghostbtn"
                :style="config.downloadSource === 'official' ? 'border-color: var(--green); color: var(--green)' : ''"
                @click="config.downloadSource = 'official'"
              >
                官方
              </button>
            </div>
            <p class="about-sub" style="margin: 6px 0 0">
              影响 Forge / NeoForge 的版本清单和安装包下载。镜像走 BMCLAPI。
            </p>
          </div>

          <div class="toolrow" style="margin-top: 12px; align-items: center">
            <button
              class="solidbtn"
              :disabled="!configDirty"
              @click="saveConfig"
            >
              {{ configDirty ? "保存设置" : "已保存" }}
            </button>
            <span v-if="configDirty" class="about-sub" style="margin: 0">
              有未保存的改动
            </span>
          </div>
        </div>

        <div class="sec">
          <div class="sec-label">第三方验证</div>
          <p class="about-sub" style="margin-bottom: 8px">
            填服务器地址（如 <code>https://littleskin.cn/api/yggdrasil</code>），
            启动时会自动下载 authlib-injector 并注入。留空 = 不启用。
          </p>
          <input
            v-model="config.authlibServer"
            class="textinput"
            placeholder="https://.../api/yggdrasil"
          />
        </div>

        <div class="sec">
          <div class="sec-label">日志</div>
          <div class="toggleRow">
            <span class="lbl">启动时自动展开日志</span>
            <button class="switch" :class="{ on: autoLogs }" title="切换" @click="autoLogs = !autoLogs"></button>
          </div>
        </div>

        <div class="sec">
          <div class="sec-label">关于</div>
          <p class="about-line">MC Launcher 0.1.0</p>
          <p class="about-sub">Rust + Tauri 2 + Vue 3 · 已安装 {{ versions.length }} 个版本</p>
        </div>
      </div>
    </aside>

    <!-- 内容管理抽屉 -->
    <aside class="sheet" :class="{ open: sheet === 'content' }">
      <div class="sheet-head">
        <span class="sheet-title">内容管理</span>
        <span class="sheet-sub">{{ selected?.id ?? "未选择版本" }}</span>
        <button class="iconbtn" title="关闭" @click="closeSheets">
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
        </button>
      </div>
      <div class="sheet-body">
        <div class="segbar">
          <button
            class="seg"
            :class="{ on: contentTab === 'mods' }"
            @click="contentTab = 'mods'"
          >
            模组
          </button>
          <button
            class="seg"
            :class="{ on: contentTab === 'resourcepacks' }"
            @click="
              contentTab = 'resourcepacks';
              loadResourcePacks();
            "
          >
            资源包
          </button>
          <button
            class="seg"
            :class="{ on: contentTab === 'worlds' }"
            @click="
              contentTab = 'worlds';
              loadWorlds();
            "
          >
            存档
          </button>
        </div>

        <!-- 模组 -->
        <div v-if="contentTab === 'mods'">
          <div class="searchwrap" style="margin-bottom: 8px">
            <svg viewBox="0 0 24 24">
              <circle cx="11" cy="11" r="7" /><path d="M20 20l-3.5-3.5" />
            </svg>
            <input
              v-model="modrinthQuery"
              class="searchinput"
              type="text"
              placeholder="在 Modrinth 搜索模组，回车"
              @keyup.enter="searchModrinth"
            />
          </div>

          <!-- Modrinth 结果 -->
          <div v-if="modrinthHits.length" style="margin-bottom: 12px">
            <div class="grouphead">Modrinth 搜索结果</div>
            <div v-for="h in modrinthHits" :key="h.projectId" class="irow">
              <span class="iname">
                {{ h.title }}
                <span style="color: var(--text3); font-size: 12px">
                  · {{ humanSize(h.downloads) }} 下载
                </span>
              </span>
              <button
                class="ibtn"
                :disabled="!!installingModId"
                @click="installFromModrinth(h)"
              >
                {{ installingModId === h.projectId ? "安装中…" : "安装" }}
              </button>
            </div>
          </div>
          <div v-else-if="modrinthBusy" class="install-empty">搜索中…</div>

          <!-- 本地模组 -->
          <div class="grouphead">已安装 · {{ mods.length }}</div>
          <div v-if="!mods.length" class="install-empty">
            这个版本还没有模组<br />
            <span style="font-size: 12px">上面搜一个，或者手动放进 mods 目录</span>
          </div>
          <div
            v-for="m in mods"
            :key="m.fileName"
            class="irow"
            :style="m.enabled ? '' : 'opacity: .55'"
          >
            <span class="iname">
              {{ m.name }}
              <span style="color: var(--text3); font-size: 12px">
                · {{ m.version || "?" }} · {{ humanSize(m.sizeBytes) }}
              </span>
            </span>
            <button class="ibtn" @click="toggleMod(m)">
              {{ m.enabled ? "禁用" : "启用" }}
            </button>
            <button class="ibtn" @click="deleteMod(m)">删除</button>
          </div>

          <div class="toolrow">
            <button class="ghostbtn" :disabled="updateChecking" @click="checkModUpdates">
              {{ updateChecking ? "检查中…" : "检查更新" }}
            </button>
            <button class="ghostbtn" @click="openMods">打开 mods 文件夹</button>
            <button class="ghostbtn" @click="loadMods">刷新</button>
          </div>

          <!-- 可更新列表 -->
          <div v-if="modUpdates.length" style="margin-top: 10px">
            <div class="grouphead">可更新 · {{ modUpdates.length }}</div>
            <div v-for="u in modUpdates" :key="u.fileName" class="irow">
              <span class="iname">
                {{ u.name }}
                <span style="color: var(--amber); font-size: 12px">
                  {{ u.currentVersion }} → {{ u.latestVersion }}
                </span>
              </span>
              <button class="ibtn" @click="applyUpdate(u)">更新</button>
            </div>
          </div>
        </div>

        <!-- 资源包 -->
        <div v-else-if="contentTab === 'resourcepacks'">
          <div v-if="!resourcePacks.length" class="install-empty">
            还没有资源包<br />
            <span style="font-size: 12px">把 .zip 直接放进 resourcepacks 目录</span>
          </div>
          <div v-for="p in resourcePacks" :key="p.fileName" class="irow">
            <span class="iname">
              {{ p.displayName }}
              <span style="color: var(--text3); font-size: 12px">
                · {{ humanSize(p.sizeBytes) }}
              </span>
            </span>
            <button class="ibtn" @click="deleteResourcePack(p.fileName)">
              删除
            </button>
          </div>
          <div class="toolrow">
            <button class="ghostbtn" @click="openResourcePacksDir">
              打开资源包目录
            </button>
            <button class="ghostbtn" @click="loadResourcePacks">
              刷新
            </button>
          </div>
        </div>

        <!-- 存档 -->
        <div v-else>
          <div v-if="!worlds.length" class="install-empty">
            这个版本还没有存档
          </div>
          <div v-for="w in worlds" :key="w.dirName" class="irow">
            <span class="iname">
              {{ w.displayName }}
              <span style="color: var(--text3); font-size: 12px">
                · {{ humanSize(w.sizeBytes) }} · {{ humanTime(w.lastPlayed) }}
              </span>
            </span>
            <button class="ibtn" @click="backupWorld(w.dirName)">
              备份
            </button>
            <button class="ibtn" @click="deleteWorld(w.dirName)">删除</button>
          </div>
          <div class="toolrow">
            <button class="ghostbtn" @click="importWorld">导入世界</button>
            <button class="ghostbtn" @click="openSavesDir">打开存档目录</button>
            <button class="ghostbtn" @click="loadWorlds">刷新</button>
          </div>
        </div>
      </div>
    </aside>

    <!-- Toast -->
    <div class="toast" :class="{ show: !!toast }">{{ toast }}</div>
  </div>
</template>
