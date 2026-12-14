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
.stage { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 26px 30px; }
.page-head { display: flex; align-items: baseline; gap: 12px; margin-bottom: 18px; }
.page-head h1 { font-size: 22px; font-weight: 600; color: var(--text); }
.page-head .sub { font-size: 12px; color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; }
.spacer { flex: 1; }
.rp-list { display: flex; flex-direction: column; gap: 8px; }
.rp-list .row, .rp-main { display: flex; align-items: center; gap: 12px; }
.rp-list > * { display: flex; align-items: center; gap: 12px; padding: 12px 16px; background: rgba(255, 255, 255, 0.92); border: 1px solid var(--line); border-radius: 14px; box-shadow: 0 6px 16px rgba(24, 39, 75, 0.05); }
.rp-icon { width: 34px; height: 34px; flex: none; border-radius: 10px; display: grid; place-items: center; background: rgba(204, 69, 32, 0.08); }
.rp-icon svg { width: 17px; height: 17px; stroke: #cc4520; stroke-width: 1.7; fill: none; }
.rp-name { font-size: 12px; font-weight: 600; }
.rp-meta { font-size: 12px; color: var(--muted); }
.empty-block { background: rgba(255, 255, 255, 0.86); border: 1px dashed var(--line); border-radius: 14px; padding: 18px 20px; font-size: 12px; color: var(--muted); }

</style>
