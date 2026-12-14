<template>
  <header class="titlebar" data-tauri-drag-region @mousedown="startDrag">
    <label class="iconbtn rail-btn" title="收起或展开版本库" @click="toggleRail">
      <svg viewBox="0 0 24 24"><path d="M4 7h16M4 12h16M4 17h16" /></svg>
    </label>
    <a class="brand" href="#" @click.prevent="go('home')">
      <svg width="18" height="19" viewBox="0 0 32 34"><polygon points="16,2 30,10 16,18 2,10" fill="#6fbf5a" /><polygon points="2,10 16,18 16,32 2,24" fill="#4a7a3f" /><polygon points="30,10 16,18 16,32 30,24" fill="#3c6333" /></svg>
      <span class="brand-name">MC Launcher</span>
      <span class="brand-ver">0.2</span>
    </a>
    <nav class="tabs">
      <a class="tab" :class="{ on: page === 'home' }" href="#" @click.prevent="go('home')">启动</a>
      <a class="tab" :class="{ on: page === 'library' }" href="#" @click.prevent="go('library')">内容</a>
    </nav>
    <div class="ver-picker-wrap" v-if="railCollapsed" @mousedown.stop>
      <details class="ver-picker" ref="pickerEl">
        <summary>
          <span>{{ selected?.gameVersion ?? "选择版本" }}</span>
          <small v-if="selected && selected.loader !== 'vanilla'" class="ver-loader">{{ loaderLabel(selected.loader) }}</small>
          <svg viewBox="0 0 24 24"><path d="M6 9l6 6 6-6" /></svg>
        </summary>
        <div class="ver-menu">
          <button v-for="v in versions" :key="v.id" class="ver-item" :class="{ on: v.id === selectedId }" @click="pick(v.id)">
            <span>{{ v.id }}</span><small>{{ loaderLabel(v.loader) }} · Java {{ v.javaMajor ?? "?" }}</small>
          </button>
        </div>
      </details>
    </div>
    <div class="tbar-actions">
      <a class="iconbtn" href="#" title="安装版本" @click.prevent="go('install')"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg></a>
      <a class="iconbtn" href="#" title="设置" @click.prevent="openSettings('account')"><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3" /><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" /></svg></a>
    </div>
    <div class="win-controls" @mousedown.stop="() => {}">
      <button class="winbtn" title="最小化" @click="minimizeWin"><svg viewBox="0 0 12 12"><path d="M2.5 6h7" /></svg></button>
      <button class="winbtn" title="最大化/还原" @click="maximizeWin"><svg viewBox="0 0 12 12"><rect x="2.5" y="2.5" width="7" height="7" rx="1" /></svg></button>
      <button class="winbtn close" title="关闭" @click="closeWin"><svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg></button>
    </div>
  </header>
</template>

<script setup lang="ts">
import { ref } from "vue";
import {
  page, railCollapsed, toggleRail, go, openSettings,
  selected, versions, selectedId, loaderLabel,
} from "../../../launcher";

import { isTauri, selectVersion } from "../../../launcher";

const pickerEl = ref<HTMLDetailsElement | null>(null);
function pick(id: string) {
  selectVersion(id);
  if (pickerEl.value) pickerEl.value.open = false;
}

async function startDrag(e: MouseEvent) {
  if (!isTauri) return;
  const target = e.target as HTMLElement;
  if (
    target.closest(
      "button, a, input, label, .tabs, .iconbtn, .win-controls, .brand, .ver-picker-wrap, .ver-picker",
    )
  )
    return;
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
