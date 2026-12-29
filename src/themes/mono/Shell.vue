<script setup lang="ts">
import { computed } from "vue";
import {
  account, go, isTauri, loaderLabel, msLogin, openSettings, page, pushLog, railCollapsed,
  selected, selectVersion, showLogs, toast, toggleRail, versions,
} from "../../launcher";
import Icon from "./Icon.vue";
import StatusBar from "./StatusBar.vue";
import Home from "./Home.vue";
import Versions from "./Versions.vue";
import Install from "./Install.vue";
import Mods from "./Mods.vue";
import Content from "./Content.vue";
import Servers from "./Servers.vue";
import Settings from "./Settings.vue";

const items = [
  { key: "home", title: "启动", icon: "home" },
  { key: "versions", title: "版本库", icon: "layers" },
  { key: "install", title: "安装版本", icon: "install" },
  { key: "mods", title: "模组", icon: "mods" },
  { key: "library", title: "世界存档", icon: "worlds" },
  { key: "resourcepacks", title: "资源包", icon: "image" },
  { key: "servers", title: "服务器", icon: "server" },
] as const;
const panels = { home: Home, versions: Versions, install: Install, mods: Mods, library: Content, resourcepacks: Content, servers: Servers, settings: Settings };
const panelKey = computed(() => {
  if (["mods", "library", "resourcepacks"].includes(page.value)) return `${page.value}:${selected.value?.id}`;
  return page.value;
});
async function windowAction(action: "startDragging" | "minimize" | "toggleMaximize" | "close") {
  if (!isTauri) return;
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow()[action]();
  } catch (e) { pushLog("窗口操作失败：" + String(e)); }
}
function pick(e: Event) { selectVersion((e.target as HTMLSelectElement).value); }
</script>

<template>
  <div class="shell" :class="{ collapsed: railCollapsed, logging: showLogs }">
    <aside>
      <button class="brand" title="Norite" @click="go('home')">
        <svg viewBox="0 0 36 28" width="31" height="25" fill="currentColor" aria-hidden="true">
          <path d="M0 25 13 2l4 7-9 16zM12 25 25 2l11 23h-8l-4-9-5 9z" />
        </svg><span>Norite</span>
      </button>
      <nav aria-label="主导航">
        <template v-for="item in items" :key="item.key">
          <hr v-if="item.key === 'mods'" />
          <button :title="item.title" :aria-label="item.title" :aria-current="page === item.key ? 'page' : undefined" @click="go(item.key)">
            <Icon :name="item.icon" :size="19" /><span>{{ item.title }}</span>
          </button>
        </template>
      </nav>
      <button class="settings" title="设置" :aria-current="page === 'settings' ? 'page' : undefined" @click="openSettings('account')">
        <Icon name="settings" :size="19" /><span>设置</span>
      </button>
      <hr />
      <button class="profile" :title="account?.username || '登录微软账号'" @click="openSettings('account')">
        <i><Icon name="user" :size="19" /></i>
        <span class="clip">{{ account?.username || '未登录' }}<small>{{ msLogin.busy ? '等待授权…' : account ? '微软账号' : '登录微软账号' }}</small></span>
      </button>
    </aside>
    <div class="work">
      <header class="line">
        <button class="icon flat" :title="railCollapsed ? '展开导航' : '收起导航'" :aria-expanded="!railCollapsed" @click="toggleRail"><Icon name="panel" /></button>
        <span class="divider" />
        <label v-if="versions.length" class="picker line">
          <Icon name="layers" :size="16" />
          <span class="clip">{{ selected?.id || '选择版本' }}</span>
          <span v-if="selected" class="muted">{{ loaderLabel(selected.loader) }}</span>
          <Icon name="down" :size="14" />
          <select :value="selected?.id || ''" aria-label="切换当前游戏版本" :title="selected?.id" @change="pick">
            <option v-if="!selected" value="" disabled>选择版本</option>
            <option v-for="v in versions" :key="v.id" :value="v.id">{{ v.id }} · {{ loaderLabel(v.loader) }} · Java {{ v.javaMajor ?? '自动' }}</option>
          </select>
        </label>
        <button v-else class="flat" @click="go('install')"><Icon name="add" />安装版本</button>
        <div class="drag grow" @mousedown.left.prevent="windowAction($event.detail === 2 ? 'toggleMaximize' : 'startDragging')" />
        <div class="window">
          <button class="flat" title="最小化" @click="windowAction('minimize')"><Icon name="minimize" :size="16" /></button>
          <button class="flat" title="最大化或还原" @click="windowAction('toggleMaximize')"><Icon name="maximize" :size="16" /></button>
          <button class="flat" title="关闭" @click="windowAction('close')"><Icon name="close" :size="16" /></button>
        </div>
      </header>
      <main :key="panelKey"><component :is="panels[page]" /></main>
      <StatusBar />
      <transition name="toast"><div v-if="toast" class="toast" role="status">{{ toast }}</div></transition>
    </div>
  </div>
</template>

<style scoped>
.shell { display: flex; height: 100%; --rail: clamp(182px, 16vw, 250px); --bar: 54px; --logs: 0px; --footer: 42px; }
.shell.logging { --logs: clamp(170px, 28vh, 320px); }
aside { width: var(--rail); flex: none; display: flex; flex-direction: column; padding: 0 14px 12px; color: white; background: linear-gradient(157deg, #262626, #121212 59%, #1c1c1c); }
aside button { justify-content: flex-start; gap: 14px; border: 0; background: none; color: #bcbcbc; padding: 11px 15px; font-size: 14px; width: 100%; }
aside button:hover:enabled { background: #ffffff10; color: white; }
aside button[aria-current=page], aside button[aria-current=page]:hover { color: #111; background: linear-gradient(115deg, #fff, #e7e7e7); font-weight: 600; }
aside button[aria-current=page]:focus-visible { outline-color: white; }
aside .brand { color: white; font-size: clamp(16px, 1.37vw, 20px); letter-spacing: -.04em; font-weight: 650; min-height: 80px; padding-inline: 8px; gap: 9px; }
aside .brand:hover:enabled { background: transparent; }
nav { display: grid; gap: 4px; overflow-y: auto; padding: 4px; margin-inline: -4px; }
hr { border: 0; height: 1px; background: #ffffff20; margin: 12px 8px; flex: none; }
.settings { margin-top: auto; }
.profile { text-align: left; color: white; gap: 10px; padding: 9px 8px; }
.profile small { font-size: 12px; color: #bcbcbc; margin: 0; }
.profile i { display: grid; place-items: center; background: #ffffff13; border: 1px solid #ffffff24; border-radius: 50%; width: 35px; height: 35px; flex: none; }
.collapsed { --rail: 72px; }
.collapsed aside { padding-inline: 11px; }
.collapsed aside button { padding-inline: 0; justify-content: center; }
.collapsed aside span { display: none; }
.work { position: relative; min-width: 0; flex: 1; display: flex; flex-direction: column; background: linear-gradient(140deg, #fafafa 8%, #f2f2f2 79%); }
header { height: var(--bar); flex: none; border-bottom: 1px solid var(--line); padding-left: calc(var(--gutter) - 8px); user-select: none; }
.drag { height: 100%; }
.divider { height: 15px; width: 1px; background: var(--line); }
.picker { position: relative; border-radius: 8px; padding: 6px 10px; font-weight: 600; max-width: 48%; font-size: 13px; }
.picker .muted { font-weight: 400; }
.picker select { position: absolute; inset: 0; height: 100%; opacity: 0; }
.picker:hover { background: #00000007; }
.picker:focus-within { outline: 2px solid; }
.window { display: flex; height: 100%; }
.window button { width: 46px; border-radius: 0; color: var(--text); }
.window button:hover:enabled { background: #e4e4e4; }
.window button:last-child:hover:enabled { background: #191919; color: white; }
.window button:focus-visible { outline-offset: -4px; }
main { flex: 1; overflow: auto; min-height: 0; }
.toast { pointer-events: none; position: absolute; bottom: calc(var(--footer) + 15px); left: 50%; transform: translateX(-50%); background: #1c1c1c; color: white; padding: 11px 21px; border-radius: 12px; box-shadow: 0 10px 28px #0003; z-index: 10; }
.toast-enter-active, .toast-leave-active { transition: opacity .18s; }
.toast-enter-from, .toast-leave-to { opacity: 0; }
@media(max-width: 1050px) {
  .shell:not(.collapsed) { --rail: 166px; }
  aside { padding-inline: 10px; }
  aside .brand { padding-inline: 4px; }
}
@media(max-height: 690px) {
  .shell { --bar: 46px; --footer: 38px; }
  aside .brand { min-height: 62px; }
  aside button { padding-block: 8px; }
  hr { margin-block: 8px; }
}
</style>
