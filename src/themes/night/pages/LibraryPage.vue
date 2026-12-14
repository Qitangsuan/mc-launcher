<template>
  <main class="stage">
    <div class="page-head">
      <h1>我的世界</h1>
      <span class="sub" v-if="selected">{{ selected.id }} · {{ loaderLabel(selected.loader) }} · {{ worlds.length }} 个存档</span>
    </div>

    <section>
      <div class="sec-head"><h2>最近存档</h2><span class="count">{{ worlds.length }} 个</span></div>
      <div class="grid3">
        <div v-for="(w, i) in worlds.slice(0, 6)" :key="w.dirName" class="savecard">
          <span class="sthumb">
            <svg viewBox="0 0 320 118" preserveAspectRatio="none">
              <rect width="320" height="118" :fill="thumbBg(i)" />
              <rect y="64" width="320" height="54" :fill="thumbBg2(i)" />
              <path d="M0 78 L70 48 L120 72 L190 40 L320 84 L320 118 L0 118 Z" :fill="thumbBg3(i)" />
              <circle cx="258" cy="26" r="14" fill="#f5e6b0" opacity=".9" />
              <rect x="30" y="52" width="28" height="24" fill="#7a5130" />
              <rect x="30" y="52" width="28" height="6" :fill="thumbBg2(i)" />
            </svg>
          </span>
          <span class="sbody">
            <span class="sname">{{ w.displayName }}</span>
            <span class="smeta">{{ humanTime(w.lastPlayed) }} · {{ humanSize(w.sizeBytes) }}</span>
          </span>
          <div class="world-actions">
            <button class="ghost mini" title="备份成 zip" @click.stop="backupWorld(w.dirName)">备份</button>
            <details class="copy-menu">
              <summary class="ghost mini">复制到…</summary>
              <div class="copy-list">
                <button
                  v-for="v in otherVersions"
                  :key="v.id"
                  class="ghost mini"
                  @click.stop="doCopyWorld(w.dirName, v.id)"
                >{{ v.id }}</button>
                <button v-if="isolate" class="ghost mini" @click.stop="doCopyWorld(w.dirName, '')">共享目录</button>
              </div>
            </details>
            <button
              class="ghost mini"
              :class="{ danger: confirmWorld === w.dirName }"
              @click.stop="confirmWorld === w.dirName ? doDeleteWorld(w.dirName) : (confirmWorld = w.dirName)"
            >{{ confirmWorld === w.dirName ? "确认删除" : "删除" }}</button>
          </div>
        </div>
      </div>
      <div v-if="!worlds.length" class="empty-block">还没有存档。启动游戏后创建的存档会出现在这里。</div>
      <div v-if="isolate && sharedWorlds.length" class="shared-block">
        <div class="sec-head"><h2>共享目录存档</h2><span class="count">{{ sharedWorlds.length }} 个 · 可复制到当前版本</span></div>
        <div class="grid3">
          <div v-for="w in sharedWorlds.slice(0, 6)" :key="'shared-' + w.dirName" class="savecard shared">
            <span class="sbody">
              <span class="sname">{{ w.displayName }}</span>
              <span class="smeta">{{ humanTime(w.lastPlayed) }} · {{ humanSize(w.sizeBytes) }}</span>
            </span>
            <div class="world-actions">
              <button class="ghost mini" @click.stop="doCopyShared(w.dirName)">复制过来</button>
            </div>
          </div>
        </div>
      </div>
    </section>

    <section>
      <div class="sec-head"><h2>内容</h2><span class="count" v-if="selected">当前版本 {{ selected.id }}</span></div>
      <div class="grid3">
        <a class="catcard" href="#" @click.prevent="go('mods')">
          <span class="cat-top">
            <span class="cat-icon"><svg viewBox="0 0 24 24"><path d="M12 2l8 4.5v9L12 20l-8-4.5v-9z" /><path d="M12 11l8-4.5M12 11L4 6.5M12 11v9" /></svg></span>
            <span><span class="cat-name">模组</span><span class="cat-sub">Modrinth 搜索 · 已启用 {{ enabledModCount }} / {{ mods.length }}</span></span>
          </span>
          <span class="cat-bottom"><span class="cat-num">{{ mods.length }}</span><span class="ghost">管理</span></span>
        </a>
        <a class="catcard" href="#" @click.prevent="go('resourcepacks')">
          <span class="cat-top">
            <span class="cat-icon"><svg viewBox="0 0 24 24"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg></span>
            <span><span class="cat-name">资源包</span><span class="cat-sub">已加载 {{ resourcePacks.length }} 个</span></span>
          </span>
          <span class="cat-bottom"><span class="cat-num">{{ resourcePacks.length }}</span><span class="ghost">管理</span></span>
        </a>
        <a class="catcard" href="#servers" @click.prevent="manageServers">
          <span class="cat-top">
            <span class="cat-icon"><svg viewBox="0 0 24 24"><path d="M3 5h18v6H3zM3 13h18v6H3z" /><path d="M7 8h.01M7 16h.01" /></svg></span>
            <span><span class="cat-name">服务器</span><span class="cat-sub">保存的服务器列表</span></span>
          </span>
          <span class="cat-bottom"><span class="cat-num">{{ serverCount }}</span><span class="ghost">管理</span></span>
        </a>
      </div>
    </section>

    <section id="servers" ref="serverSection" aria-labelledby="server-heading">
      <div class="sec-head">
        <h2 id="server-heading">服务器</h2>
        <span v-if="loaded" class="count">{{ servers.length }} 个</span>
        <button v-if="isTauri" class="ghost refresh" :disabled="busy" @click="loadServers">刷新</button>
      </div>
      <div v-if="!isTauri" class="empty-block">请在桌面启动器中管理服务器。</div>
      <template v-else>
        <form class="server-form" @submit.prevent="addServer">
          <label>服务器名称
            <input ref="nameInput" v-model="serverName" class="textinput" placeholder="例如：生存服"
              maxlength="64" required :disabled="busy || !loaded" />
          </label>
          <label>服务器地址
            <input v-model="serverAddress" class="textinput" placeholder="play.example.org:25565" spellcheck="false"
              maxlength="261" required :disabled="busy || !loaded" />
          </label>
          <button class="ghost add" type="submit" :disabled="busy || !loaded || !serverName.trim() || !serverAddress.trim()">
            添加服务器
          </button>
        </form>
        <p v-if="serverError" class="server-error" role="alert">{{ serverError }}</p>
        <div v-if="!loaded && busy" class="empty-block" role="status">正在读取服务器列表…</div>
        <div v-else-if="loaded && !servers.length" class="empty-block">还没有保存服务器。填写名称和地址即可添加，默认端口为 25565。</div>
        <ul v-else-if="servers.length" class="server-list">
          <li v-for="server in servers" :key="server.address">
            <div class="server-info"><strong>{{ server.name }}</strong><span>{{ server.address }}</span></div>
            <template v-if="confirmAddress === server.address">
              <button class="ghost" :disabled="busy" @click="confirmAddress = ''">取消</button>
              <button class="ghost remove" :disabled="busy" @click="removeServer(server)">确认删除</button>
            </template>
            <button v-else class="ghost remove" :aria-label="'删除 ' + server.name" :disabled="busy"
              @click="confirmAddress = server.address">删除</button>
            <button v-if="confirmAddress !== server.address" class="ghost" :disabled="busy"
              @click="launchServer(server)">启动进服</button>
          </li>
        </ul>
      </template>
    </section>

    <div class="notice">
      <span class="tag">公告</span>
      <span>启动器正在重构界面，功能逐步搬回来。</span>
      <span class="when">刚刚</span>
    </div>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  worlds, mods, resourcePacks, selected, enabledModCount, isTauri, pushLog, showToast, versionBatch,
  loadWorlds, loadMods, loadResourcePacks, humanTime, humanSize, loaderLabel, go, launch,
  versions, selectedId, config, sharedWorlds,
  loadSharedWorlds, copyWorld, copySharedWorld, backupWorld, deleteWorld,
} from "../../../launcher";

function thumbBg(i: number) { return ["#7db36a", "#8aa7c6", "#e8c98a"][i % 3]; }
function thumbBg2(i: number) { return ["#5f9450", "#6b87a8", "#d3a964"][i % 3]; }
function thumbBg3(i: number) { return ["#4c7a3f", "#4f6a8c", "#4a9aa6"][i % 3]; }

interface Server { name: string; address: string }
const servers = ref<Server[]>([]);
const serverName = ref("");
const serverAddress = ref("");
const serverError = ref("");
const busy = ref(false);
const loaded = ref(false);
const confirmAddress = ref("");
const serverCount = computed(() => loaded.value ? servers.value.length : "—");
const otherVersions = computed(() => versions.value.filter((v) => v.id !== selectedId.value));
const isolate = computed(() => config.value.isolateVersions);
const confirmWorld = ref("");
async function doCopyWorld(dirName: string, targetId: string) {
  await copyWorld(dirName, targetId);
}
async function doCopyShared(dirName: string) {
  await copySharedWorld(dirName);
}
async function launchServer(server: Server) {
  await launch(server.address);
}
async function doDeleteWorld(dirName: string) {
  confirmWorld.value = "";
  await deleteWorld(dirName);
}
const serverSection = ref<HTMLElement>();
const nameInput = ref<HTMLInputElement>();

function manageServers() {
  serverSection.value?.scrollIntoView({ block: "nearest" });
  nameInput.value?.focus({ preventScroll: true });
}

// 写命令返回落盘后的完整列表；失败时保留旧数据和输入，允许重试。
async function requestServers(command: "list_servers" | "add_server" | "remove_server", args?: Record<string, string>) {
  if (!isTauri || busy.value) return false;
  busy.value = true;
  serverError.value = "";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    servers.value = await invoke<Server[]>(command, args);
    loaded.value = true;
    confirmAddress.value = "";
    return true;
  } catch (e) {
    serverError.value = String(e);
    pushLog("服务器列表：" + serverError.value);
    return false;
  } finally {
    busy.value = false;
  }
}
function loadServers() { return requestServers("list_servers"); }
async function addServer() {
  const name = serverName.value.trim();
  const address = serverAddress.value.trim();
  if (!name || !address) return;
  if (await requestServers("add_server", { name, address })) {
    serverName.value = serverAddress.value = "";
    showToast("已添加服务器");
  }
}
async function removeServer(server: Server) {
  if (await requestServers("remove_server", { address: server.address })) showToast("已删除服务器");
}

onMounted(() => {
  loadServers();
  loadWorlds(versionBatch.value);
  loadMods(versionBatch.value);
  loadResourcePacks(versionBatch.value);
  loadSharedWorlds();
});
</script>

<style scoped>
.stage { flex: 1; overflow-y: auto; padding: 26px 30px 34px; background: var(--bg); }
.page-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 20px; }
.page-head h1 { font-size: var(--fs-22); font-weight: 600; letter-spacing: -.01em; }
.page-head .sub { font-size: var(--fs-12); color: var(--muted); }
section { margin-bottom: 26px; }
.sec-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 10px; }
.sec-head h2 { font-size: var(--fs-16); font-weight: 600; }
.sec-head .count { font-size: var(--fs-12); color: var(--muted); }
.grid3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }
.savecard { background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); overflow: hidden; text-decoration: none; color: var(--text); display: block; transition: transform .15s var(--ease), border-color .15s var(--ease); }
.savecard:hover { transform: translateY(-1px); border-color: #343b45; }
.sthumb { height: 118px; position: relative; overflow: hidden; display: block; }
.sthumb svg { position: absolute; inset: 0; width: 100%; height: 100%; }
.sbody { padding: 11px 13px 13px; display: block; }
.sname { display: block; font-size: var(--fs-13); font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.smeta { display: block; font-size: var(--fs-11); color: var(--muted); margin-top: 3px; }
.catcard { background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); padding: 16px; display: flex; flex-direction: column; gap: 12px; text-decoration: none; color: var(--text); transition: border-color .15s var(--ease); }
.catcard:hover { border-color: #343b45; }
.cat-top { display: flex; align-items: center; gap: 10px; }
.cat-icon { width: 36px; height: 36px; border-radius: 10px; display: grid; place-items: center; flex: none; background: var(--panel-2); border: 1px solid var(--line); }
.cat-icon svg { width: 18px; height: 18px; stroke: var(--green); stroke-width: 1.8; fill: none; stroke-linecap: round; stroke-linejoin: round; }
.cat-name { font-size: var(--fs-13); font-weight: 600; display: block; }
.cat-sub { font-size: var(--fs-11); color: var(--muted); display: block; margin-top: 2px; }
.cat-bottom { display: flex; align-items: center; gap: 8px; }
.cat-num { font-size: var(--fs-22); font-weight: 600; font-variant-numeric: tabular-nums; }
.cat-bottom .ghost { margin-left: auto; height: 30px; padding: 0 13px; display: inline-flex; align-items: center; border-radius: 8px; border: 1px solid var(--line); background: var(--panel-2); color: var(--text); font-size: var(--fs-12); }
.empty-block { font-size: var(--fs-12); color: var(--muted); padding: 14px 16px; border: 1px dashed var(--line); border-radius: var(--r-12); background: var(--panel); }
.notice { display: flex; align-items: center; gap: 10px; padding: 11px 14px; border-radius: var(--r-10); background: rgba(217, 179, 108, .08); border: 1px solid rgba(217, 179, 108, .22); font-size: var(--fs-12); color: #e0c68a; }
.notice .tag { font-size: var(--fs-11); font-weight: 600; color: #f0d9a8; background: rgba(217, 179, 108, .16); border-radius: 5px; padding: 2px 7px; flex: none; }
.notice .when { margin-left: auto; color: #b49a62; flex: none; }
.refresh { margin-left: auto; }
.server-form { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr) auto; align-items: end; gap: 12px; margin-bottom: 12px; }
.server-form label { display: grid; gap: 6px; font-size: var(--fs-12); color: var(--text-2); }
.server-form .textinput { width: 100%; min-width: 0; }
.server-form .textinput:focus { border-color: var(--green); }
#servers button:disabled { opacity: .55; cursor: not-allowed; }
.server-form .add { height: 34px; font-weight: 600; background: var(--green); color: var(--green-ink); border: 0; }
.server-form .add:hover:not(:disabled) { background: var(--green-dark); }
.server-error { color: var(--danger); margin-bottom: 10px; font-size: var(--fs-13); overflow-wrap: anywhere; }
.server-list { list-style: none; padding: 0; margin: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-12); }
.server-list li { display: flex; gap: 8px; align-items: center; padding: 12px 16px; }
.server-list li + li { border-top: 1px solid var(--line); }
.server-info { flex: 1; min-width: 0; overflow-wrap: anywhere; font-size: var(--fs-13); }
.server-info span { display: block; margin-top: 4px; font: var(--fs-12) var(--mono); color: var(--muted); }
.server-list .remove { color: var(--danger); }
.server-list .remove:hover { border-color: var(--danger); }

.world-actions { display: flex; gap: 6px; align-items: center; justify-content: flex-end; padding: 0 12px 12px; }
.world-actions .mini { font-size: var(--fs-12); min-height: 28px; padding: 5px 9px; height: auto; }
.world-actions .mini.danger { color: #ff9a9a; border-color: rgba(255, 120, 120, 0.45); }
.copy-menu { position: relative; }
.copy-menu summary { list-style: none; cursor: pointer; }
.copy-menu summary::-webkit-details-marker { display: none; }
details:not([open]) .copy-list { display: none; }
.copy-list { position: absolute; right: 0; bottom: calc(100% + 6px); z-index: 30; display: grid; gap: 4px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); padding: 6px; min-width: 200px; box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35); }
.copy-list button { white-space: nowrap; min-height: 28px; }
.shared-block { margin-top: 18px; }
.savecard.shared { border-style: dashed; }
</style>
