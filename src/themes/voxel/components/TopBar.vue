<template>
  <header class="titlebar" data-tauri-drag-region @mousedown="startDrag">
    <svg class="tb-icon px" viewBox="0 0 16 16" width="18" height="18" aria-hidden="true">
      <rect x="1" y="1" width="14" height="6" fill="#4E9A2C" />
      <rect x="1" y="7" width="14" height="8" fill="#8A5A36" />
      <rect x="3" y="7" width="2" height="2" fill="#4E9A2C" />
      <rect x="9" y="7" width="3" height="1" fill="#4E9A2C" />
      <rect x="1" y="1" width="14" height="1" fill="#6DB844" />
    </svg>
    <span class="tb-name">MC 启动器</span>
    <span class="tb-ver mono">0.2.0</span>

    <div class="ver-picker-wrap" @mousedown.stop>
      <select class="ver-picker" :value="selectedId" aria-label="切换游戏版本" @change="pick">
        <option v-if="!versions.length" value="" disabled>选择版本</option>
        <option v-for="v in versions" :key="v.id" :value="v.id">
          {{ v.gameVersion ?? v.id }} · {{ loaderLabel(v.loader) }}
        </option>
      </select>
    </div>

    <div class="tbar-actions">
      <a class="iconbtn" href="#" title="安装版本" @click.prevent="go('install')">
        <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
      </a>
      <span class="tb-acct">{{ account?.username ?? "未登录" }}</span>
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
// 方块纪元 · 标题栏：墨绿底、像素图标，版本下拉常驻（这一版没有左侧版本库栏）
import { isTauri, selectVersion, versions, selectedId, loaderLabel, account, go } from "../../../launcher";

function pick(event: Event) {
  const select = event.target as HTMLSelectElement;
  if (!select.value) return;
  selectVersion(select.value);
}

async function startDrag(e: MouseEvent) {
  if (!isTauri) return;
  const target = e.target as HTMLElement;
  if (target.closest("button, a, input, label, summary, details, .win-controls, .ver-picker-wrap")) return;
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
.titlebar {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 40px;
  flex: none;
  padding: 0 12px 0 82px;
  background: #232a1c;
  color: #eef1e4;
  border-bottom: 2px solid #141a10;
  position: relative;
  z-index: 20;
}
.tb-icon {
  flex: none;
  image-rendering: pixelated;
}
.tb-name {
  font-weight: 700;
  font-size: 12px;
  letter-spacing: 0.06em;
}
.tb-ver {
  font: 12px/1 var(--mono);
  color: #aeb8a7;
}
.ver-picker-wrap {
  margin-left: 14px;
  position: relative;
  flex: none;
}
.ver-picker {
  appearance: none;
  width: 150px;
  height: 28px;
  padding: 0 26px 0 9px;
  border: 1px solid #4a5540;
  border-radius: 0;
  background-color: #2f3826;
  background-image: linear-gradient(45deg, transparent 50%, #eef1e4 50%), linear-gradient(135deg, #eef1e4 50%, transparent 50%);
  background-position: calc(100% - 13px) 11px, calc(100% - 8px) 11px;
  background-size: 5px 5px;
  background-repeat: no-repeat;
  color: #eef1e4;
  font: 12px/1 var(--font);
  cursor: pointer;
}
.ver-picker option {
  background: #eef1e4;
  color: #1d2418;
}
.ver-picker:focus-visible {
  outline: 2px solid #c9a227;
  outline-offset: 2px;
}
.tbar-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 8px;
}
.iconbtn {
  width: 26px;
  height: 26px;
  display: grid;
  place-items: center;
  border: 2px solid #4a5540;
  background: #2f3826;
  color: #eef1e4;
  cursor: pointer;
  text-decoration: none;
}
.iconbtn:hover {
  background: #3d4a32;
}
.iconbtn svg {
  width: 14px;
  height: 14px;
  stroke: currentColor;
  stroke-width: 2;
  fill: none;
}
.tb-acct {
  font-size: 12px;
  color: #aeb8a7;
}
.win-controls {
  display: flex;
  align-items: stretch;
  margin-left: 8px;
  height: 40px;
  margin-right: -12px;
}
.winbtn {
  width: 42px;
  border: 0;
  background: transparent;
  color: #c9d2c0;
  cursor: pointer;
  display: grid;
  place-items: center;
}
.winbtn:hover {
  background: #3d4a32;
  color: #fff;
}
.winbtn.close:hover {
  background: #c42b1c;
  color: #fff;
}
.winbtn svg {
  width: 12px;
  height: 12px;
  stroke: currentColor;
  stroke-width: 1.7;
  fill: none;
  stroke-linecap: round;
}
</style>
