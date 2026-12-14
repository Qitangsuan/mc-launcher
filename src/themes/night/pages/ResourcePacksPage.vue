<template>
  <main class="stage">
    <div class="page-head">
      <h1>资源包</h1>
      <span class="sub" v-if="selected">{{ selected.id }} · {{ loaderLabel(selected.loader) }} · 已安装 {{ resourcePacks.length }} 个</span>
    </div>

    <div class="toolbar">
      <button class="ghost" :disabled="busy" @click="doImport">导入 ZIP</button>
      <button class="ghost" @click="openResourcePacksDir">打开目录</button>
      <button class="ghost" :disabled="busy" @click="refresh">刷新</button>
      <span class="spacer" />
      <button class="ghost" @click="go('library')">返回内容页</button>
    </div>

    <div v-if="!resourcePacks.length" class="empty-block">
      还没有资源包。导入 ZIP 后，进游戏「选项 → 资源包」按需启用；启动器不修改启用顺序。
    </div>
    <ul v-else class="rp-list">
      <li v-for="rp in resourcePacks" :key="rp.fileName">
        <span class="rp-icon"><svg viewBox="0 0 24 24"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg></span>
        <span class="rp-main">
          <span class="rp-name">{{ rp.displayName }}</span>
          <span class="rp-meta">{{ rp.fileName }} · {{ humanSize(rp.sizeBytes) }}</span>
        </span>
        <button
          class="ghost mini"
          :class="{ danger: confirmName === rp.fileName }"
          @click="confirmName === rp.fileName ? doDelete(rp.fileName) : (confirmName = rp.fileName)"
        >{{ confirmName === rp.fileName ? "确认删除" : "删除" }}</button>
      </li>
    </ul>

    <p class="hint">第一版只管理 ZIP 资源包：导入、删除、打开目录，不改游戏里的启用顺序。</p>
  </main>
</template>

<script setup lang="ts">
import { onMounted, ref } from "vue";
import {
  resourcePacks, selected, humanSize, loaderLabel, go, versionBatch,
  loadResourcePacks, importResourcePack, deleteResourcePack, openResourcePacksDir,
} from "../../../launcher";

const busy = ref(false);
const confirmName = ref("");

async function doImport() {
  busy.value = true;
  try {
    await importResourcePack();
  } finally {
    busy.value = false;
  }
}
async function doDelete(fileName: string) {
  confirmName.value = "";
  busy.value = true;
  try {
    await deleteResourcePack(fileName);
  } finally {
    busy.value = false;
  }
}
async function refresh() {
  busy.value = true;
  try {
    await loadResourcePacks(versionBatch.value);
  } finally {
    busy.value = false;
  }
}

onMounted(() => {
  loadResourcePacks(versionBatch.value);
});
</script>

<style scoped>
.stage { flex: 1; overflow-y: auto; padding: 26px 30px 34px; background: var(--bg); }
.page-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 18px; }
.page-head h1 { font-size: var(--fs-22); font-weight: 600; letter-spacing: -.01em; }
.page-head .sub { font-size: var(--fs-12); color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 8px; margin-bottom: 16px; }
.toolbar .spacer { flex: 1; }
.empty-block { font-size: var(--fs-12); color: var(--muted); padding: 14px 16px; border: 1px dashed var(--line); border-radius: var(--r-14); }
.rp-list { list-style: none; margin: 0; padding: 0; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); overflow: hidden; }
.rp-list li { display: flex; align-items: center; gap: 12px; padding: 12px 16px; }
.rp-list li + li { border-top: 1px solid var(--line); }
.rp-icon { width: 34px; height: 34px; border-radius: 9px; display: grid; place-items: center; background: #171a1f; border: 1px solid var(--line); flex: none; }
.rp-icon svg { width: 18px; height: 18px; fill: none; stroke: var(--muted); stroke-width: 1.6; }
.rp-main { display: flex; flex-direction: column; gap: 2px; min-width: 0; flex: 1; }
.rp-name { font-size: 13px; font-weight: 600; }
.rp-meta { font-size: 11px; color: var(--muted); }
.mini { font-size: var(--fs-12); min-height: 28px; padding: 5px 9px; height: auto; }
.mini.danger { color: #ff9a9a; border-color: rgba(255, 120, 120, 0.45); }
.hint { margin-top: 14px; font-size: 11px; color: var(--muted); }
</style>
