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
            <span class="cat-icon"><svg class="px" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="4" width="12" height="9" fill="#C98F4E"/><rect x="2" y="4" width="12" height="2" fill="#E0AC6C"/><rect x="7" y="6" width="2" height="4" fill="#4E9A2C"/><rect x="6" y="3" width="4" height="2" fill="#A8703A"/></svg></span>
            <span><span class="cat-name">模组</span><span class="cat-sub">Modrinth 搜索 · 已启用 {{ enabledModCount }} / {{ mods.length }}</span></span>
          </span>
          <span class="cat-bottom"><span class="cat-num">{{ mods.length }}</span><span class="ghost">管理</span></span>
        </a>
        <a class="catcard" href="#" @click.prevent="go('resourcepacks')">
          <span class="cat-top">
            <span class="cat-icon"><svg class="px" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="3" width="5" height="3" fill="#C9A227"/><rect x="2" y="5" width="12" height="8" fill="#C9A227"/><rect x="2" y="5" width="12" height="1" fill="#E4C25C"/><rect x="12" y="6" width="2" height="7" fill="#B08F1F"/></svg></span>
            <span><span class="cat-name">资源包</span><span class="cat-sub">已加载 {{ resourcePacks.length }} 个</span></span>
          </span>
          <span class="cat-bottom"><span class="cat-num">{{ resourcePacks.length }}</span><span class="ghost">管理</span></span>
        </a>
        <a class="catcard" href="#servers" @click.prevent="manageServers">
          <span class="cat-top">
            <span class="cat-icon"><svg class="px" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="3" width="12" height="4" fill="#8A8F98"/><rect x="2" y="9" width="12" height="4" fill="#8A8F98"/><rect x="4" y="5" width="2" height="1" fill="#8ED45E"/><rect x="4" y="11" width="2" height="1" fill="#8ED45E"/><rect x="9" y="5" width="3" height="1" fill="#5A6069"/><rect x="9" y="11" width="3" height="1" fill="#5A6069"/></svg></span>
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
/* 方块纪元 · 像素风（布局沿用同构样式，换成硬边、零圆角、硬阴影） */
.stage { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 26px 30px; }
.page-head { display: flex; align-items: baseline; gap: 12px; margin-bottom: 20px; }
.page-head h1 { font-size: 22px; font-weight: 600; letter-spacing: -0.01em; color: var(--text); }
.page-head .sub { font-size: 12px; color: var(--muted); }
section { margin-bottom: 24px; }
.sec-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 12px; }
.sec-head h2 { font-size: 16px; font-weight: 600; color: var(--text); }
.count { font: 12px/1 var(--mono); color: var(--muted); background: rgba(42, 49, 34, 0.08); border-radius: 0; padding: 4px 9px; }
.grid3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; }
.savecard { display: flex; flex-direction: column; background: var(--panel); border: 2px solid var(--line); border-radius: 0; overflow: hidden; box-shadow: 3px 3px 0 #232a1c; transition: transform 0.18s var(--ease), box-shadow 0.18s var(--ease); }
.savecard:hover { transform: translate(1px, 1px); box-shadow: 3px 3px 0 #232a1c; }
.sthumb { display: block; height: 118px; background: #eef2f7; }
.sthumb svg { width: 100%; height: 100%; display: block; }
.sbody { display: block; padding: 12px 14px 0; min-width: 0; }
.sname { display: block; font-size: 14px; font-weight: 600; color: var(--text); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.smeta { display: block; font-size: 12px; color: var(--muted); margin-top: 3px; }
.world-actions { display: flex; flex-wrap: wrap; gap: 6px; padding: 10px 14px 14px; margin-top: auto; }
.empty-block { background: var(--panel-2); border: 1px dashed var(--line); border-radius: 0; padding: 18px 20px; font-size: 12px; color: var(--muted); }
.shared-block { margin-top: 20px; }
.savecard.shared { padding: 12px 14px; }
.copy-menu { position: relative; }
details:not([open]) .copy-list { display: none; }
.copy-menu summary { list-style: none; }
.copy-list { position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; min-width: 200px; display: flex; flex-direction: column; gap: 4px; padding: 6px; background: var(--panel); border: 2px solid var(--line); box-shadow: 3px 3px 0 #232a1c; }
.copy-list button { width: 100%; white-space: nowrap; justify-content: flex-start; }
.server-form { display: grid; grid-template-columns: 1fr 1.4fr auto; gap: 10px; align-items: end; margin-bottom: 12px; }
.server-form label { display: flex; flex-direction: column; gap: 6px; font-size: 12px; color: var(--muted); }
.server-list { display: flex; flex-direction: column; gap: 8px; }
.server-list li { display: flex; align-items: center; gap: 10px; padding: 10px 14px; background: var(--panel); border: 2px solid var(--line); border-radius: 0; }
.server-info { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
.server-info strong { font-size: 12px; font-weight: 600; }
.server-info span { font-size: 12px; color: var(--muted); font-family: var(--mono); }
.server-error { font-size: 12px; color: var(--danger); margin: 6px 0; }
.catcard { display: flex; flex-direction: column; gap: 14px; padding: 16px 18px; background: var(--panel); border: 2px solid var(--line); border-radius: 0; text-decoration: none; color: var(--text); box-shadow: 3px 3px 0 #232a1c; transition: transform 0.18s var(--ease), box-shadow 0.18s var(--ease); }
.catcard:hover { transform: translate(1px, 1px); box-shadow: 3px 3px 0 #232a1c; }
.cat-top { display: flex; align-items: center; gap: 12px; }
.cat-icon { width: 38px; height: 38px; flex: none; border-radius: 0; display: grid; place-items: center; background: rgba(77, 124, 60, 0.12); }
.cat-icon svg { width: 24px; height: 24px; image-rendering: pixelated; }
.cat-name { display: block; font-size: 14px; font-weight: 600; }
.cat-sub { display: block; font-size: 12px; color: var(--muted); margin-top: 2px; }
.cat-bottom { display: flex; align-items: center; justify-content: space-between; }
.cat-num { font: 600 22px/1 var(--mono); color: var(--text); }
.refresh { margin-left: auto; }
.notice { display: flex; align-items: center; gap: 10px; margin-top: 22px; padding: 12px 16px; font-size: 12px; color: var(--muted); background: var(--panel-2); border: 2px solid var(--line); border-radius: 0; }
.notice .tag { background: rgba(77, 124, 60, 0.12); color: #3a5f2d; border-radius: 0; padding: 3px 9px; font-size: 12px; }
.notice .when { color: var(--text-2); margin-left: auto; }


</style>
