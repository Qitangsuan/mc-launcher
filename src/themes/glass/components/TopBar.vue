<template>
  <header class="topbar" data-tauri-drag-region @mousedown="startDrag">
    <a class="tb-brand" href="#" @click.prevent="go('home')">
      <svg viewBox="0 0 24 24" fill="none" stroke-width="1.75" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true">
        <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z" />
        <path d="M4 7.5l8 4.5 8-4.5M12 12v9" />
      </svg>
      <span>MC 启动器</span>
    </a>

    <nav class="tb-nav" aria-label="主导航">
      <a
        v-for="n in navs"
        :key="n.key"
        :class="{ on: page === n.key }"
        href="#"
        @click.prevent="n.key === 'settings' ? openSettings('account') : go(n.key)"
      >{{ n.label }}</a>
    </nav>

    <div class="tb-right">
      <span class="tb-ver">
        <b>{{ selected?.gameVersion ?? "—" }}</b>
        <span v-if="selected">{{ loaderLabel(selected.loader) }}</span>
      </span>
      <span class="tb-acct">
        <svg viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true">
          <rect width="8" height="8" fill="#7a5130" /><rect width="8" height="2" fill="#3b2a1a" />
          <rect x="1" y="3" width="2" height="1" fill="#fff" /><rect x="5" y="3" width="2" height="1" fill="#fff" />
          <rect x="1" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="5" y="4" width="2" height="1" fill="#3b6ea5" />
          <rect x="3" y="6" width="2" height="1" fill="#5c3d22" />
        </svg>
        <span>{{ account?.username ?? "未登录" }}</span>
      </span>
    </div>

    <div class="win-controls">
      <button class="winbtn" title="最小化" @click="minimizeWin">
        <svg viewBox="0 0 12 12"><path d="M2 6h8" /></svg>
      </button>
      <button class="winbtn" title="最大化" @click="maximizeWin">
        <svg viewBox="0 0 12 12"><rect x="2.5" y="2.5" width="7" height="7" /></svg>
      </button>
      <button class="winbtn close" title="关闭" @click="closeWin">
        <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
      </button>
    </div>
  </header>
</template>

<script setup lang="ts">
// 晨雾 · 顶栏：品牌 + 五项导航 + 版本胶囊 + 账号（导航在顶栏，不用左侧栏）
import { page, go, openSettings, selected, loaderLabel } from "../../../launcher";
import { account, isTauri } from "../../../launcher";

const navs: { key: "home" | "library" | "mods" | "install" | "settings"; label: string }[] = [
  { key: "home", label: "开始" },
  { key: "library", label: "内容" },
  { key: "mods", label: "模组" },
  { key: "install", label: "安装" },
  { key: "settings", label: "设置" },
];

async function startDrag(e: MouseEvent) {
  if (!isTauri) return;
  const target = e.target as HTMLElement;
  if (target.closest("button, a, input, label, .tb-nav, .win-controls, .tb-brand, .tb-right")) return;
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().startDragging();
  } catch (err) {
    console.error("startDragging failed:", err);
  }
}

async function minimizeWin() {
  if (!isTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().minimize();
}
async function maximizeWin() {
  if (!isTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().toggleMaximize();
}
async function closeWin() {
  if (!isTauri) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().close();
}
</script>

<style scoped>
.topbar {
  position: relative;
  z-index: 20;
  display: flex;
  align-items: center;
  gap: 20px;
  height: 56px;
  flex: none;
  padding: 0 138px 0 82px;
  background: rgba(255, 255, 255, 0.74);
  backdrop-filter: blur(20px) saturate(1.25);
  border-bottom: 1px solid var(--line);
}
.tb-brand {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 28px;
  font-weight: 600;
  font-size: 14px;
  letter-spacing: 0.02em;
  color: var(--text);
  text-decoration: none;
}
.tb-brand svg {
  width: 22px;
  height: 22px;
  flex: none;
  stroke: #cc4520;
}
.tb-nav {
  display: flex;
  gap: 2px;
}
.tb-nav a {
  display: inline-flex;
  align-items: center;
  height: 32px;
  padding: 0 14px;
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
  border-radius: 10px;
  text-decoration: none;
  transition: background-color 0.18s var(--ease), color 0.18s var(--ease);
}
.tb-nav a:hover {
  background: rgba(255, 255, 255, 0.72);
  color: var(--text);
}
.tb-nav a.on {
  background: rgba(204, 69, 32, 0.1);
  color: #b93a15;
}
.tb-right {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 12px;
}
.tb-ver {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding: 0 10px;
  font-size: 12px;
  color: var(--muted);
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid var(--line);
  border-radius: 999px;
}
.tb-ver b {
  font-family: var(--mono);
  color: var(--text);
}
.tb-acct {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-2);
}
.tb-acct svg {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  overflow: hidden;
}
.win-controls {
  position: absolute;
  right: 0;
  top: 0;
  height: 56px;
  display: flex;
  align-items: stretch;
}
.winbtn {
  width: 46px;
  border: 0;
  background: transparent;
  color: var(--muted-2);
  cursor: pointer;
  display: grid;
  place-items: center;
}
.winbtn:hover {
  background: rgba(24, 39, 75, 0.06);
  color: var(--text);
}
.winbtn.close:hover {
  background: #c42b1c;
  color: #fff;
}
.winbtn svg {
  width: 12px;
  height: 12px;
  stroke: currentColor;
  stroke-width: 1.6;
  fill: none;
  stroke-linecap: round;
}
</style>
