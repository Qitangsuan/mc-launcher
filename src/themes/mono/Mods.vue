<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import {
  applyUpdate, checkModUpdates, closeModDetail, deleteMod, detailMod, enabledModCount, filteredMods,
  go, humanSize, installFromModrinth, installingModId, isTauri, loaderLabel, loadMods, migrationRunning,
  modrinthBusy, modrinthHits, modrinthQuery, mods, modsFilter, modsQuery, modUpdates, openModsDir,
  searchModrinth, selected, toggleMod, updateChecking, versionBatch, viewMod, type ModInfo, type ModUpdate,
} from "../../launcher";
import { confirmAction, useAction } from "./actions";
import Modal from "./Modal.vue";
import Icon from "./Icon.vue";

const online = ref(false);
const searched = ref(false);
const { busy, run } = useAction();
const locked = computed(() => !!busy.value || !!installingModId.value || migrationRunning.value || updateChecking.value);
const filters = computed(() => ({
  all: `全部 ${mods.value.length}`, enabled: `已启用 ${enabledModCount.value}`,
  disabled: `已禁用 ${mods.value.length - enabledModCount.value}`, updatable: `可更新 ${modUpdates.value.length}`,
}));
const updates = computed(() => new Map(modUpdates.value.map(u => [u.fileName, u])));
async function update(list: ModUpdate[]) {
  const batch = versionBatch.value;
  await run("更新", async () => {
    for (const u of list) {
      if (batch !== versionBatch.value) break;
      await applyUpdate(u);
    }
  });
}
function remove(m: ModInfo) {
  const batch = versionBatch.value;
  void run("删除", async () => {
    if (await confirmAction("删除模组", `确认删除「${m.name}」？\n${m.fileName}\n其他模组可能依赖此文件。`) && batch === versionBatch.value) await deleteMod(m);
  });
}
function toggle(m: ModInfo) {
  void run("切换", async () => {
    await toggleMod(m);
    if (detailMod.value === m) closeModDetail();
  });
}
async function search() {
  if (!modrinthQuery.value.trim() || modrinthBusy.value) return;
  searched.value = true;
  await searchModrinth();
}
onMounted(() => { if (selected.value) void run("扫描", () => loadMods(versionBatch.value)); });
onUnmounted(closeModDetail);
</script>

<template>
  <div class="page stack">
    <div class="spread">
      <h1>模组</h1>
      <div class="actions" v-if="selected">
        <button @click="openModsDir"><Icon name="folder" />模组目录</button>
        <button :disabled="locked || !mods.length" @click="checkModUpdates"><Icon name="refresh" />{{ updateChecking ? '检查中…' : '检查更新' }}</button>
        <button v-if="modUpdates.length" class="primary" :disabled="locked" @click="update([...modUpdates])">{{ busy === '更新' ? '更新中…' : `全部更新 (${modUpdates.length})` }}</button>
      </div>
    </div>
    <div v-if="!selected" class="card empty">请先选择一个游戏版本。<button @click="go('versions')">前往版本库</button></div>
    <template v-else>
      <div class="spread">
        <div class="segments">
          <button :aria-pressed="!online" @click="online = false">已安装</button>
          <button :aria-pressed="online" @click="online = true">从 Modrinth 安装</button>
        </div>
        <span class="muted">{{ selected.gameVersion }} · {{ loaderLabel(selected.loader) }}</span>
      </div>
      <template v-if="!online">
        <div class="spread">
          <label class="search"><Icon name="search" /><input type="search" v-model="modsQuery" aria-label="搜索已安装模组" placeholder="搜索模组名或 ID" /></label>
          <div class="actions"><button class="compact" v-for="(label, key) in filters" :key="key" :class="{ primary: modsFilter === key }" @click="modsFilter = key">{{ label }}</button></div>
        </div>
        <div v-if="busy === '扫描'" class="card empty">正在扫描模组…</div>
        <div v-else-if="!filteredMods.length" class="card empty">
          <template v-if="mods.length">没有匹配的模组<button @click="modsFilter = 'all'; modsQuery = ''">清除筛选</button></template>
          <template v-else>这个版本还没有模组<button @click="online = true">搜索 Modrinth</button></template>
        </div>
        <div v-else class="card">
          <div class="row" v-for="m in filteredMods" :key="m.fileName">
            <span class="mark"><Icon name="mods" /></span>
            <div class="grow">
              <button class="link" @click="viewMod(m)"><strong>{{ m.name }}</strong><span class="muted">{{ m.version }}</span></button>
              <small class="clip" :title="m.fileName">{{ m.modId }} · {{ m.fileName }}</small>
            </div>
            <button v-if="updates.has(m.fileName)" class="compact" :title="'更新至 ' + updates.get(m.fileName)?.latestVersion" :disabled="locked" @click="update([updates.get(m.fileName)!])">更新</button>
            <button class="switch flat" role="switch" :aria-checked="m.enabled" :aria-label="'启用 ' + m.name" :disabled="locked" @click="toggle(m)">{{ m.enabled ? '已启用' : '已禁用' }}<i /></button>
            <button class="icon flat delete" :title="'删除 ' + m.name" :disabled="locked" @click="remove(m)"><Icon name="trash" /></button>
          </div>
        </div>
      </template>
      <template v-else>
        <form class="line" @submit.prevent="search">
          <label class="search"><Icon name="search" /><input type="search" aria-label="搜索 Modrinth" placeholder="输入关键词，如 Sodium" v-model="modrinthQuery" :disabled="!isTauri || modrinthBusy" /></label>
          <button class="primary" :disabled="!isTauri || modrinthBusy || !modrinthQuery.trim()">{{ modrinthBusy ? '搜索中…' : '搜索' }}</button>
        </form>
        <div v-if="modrinthBusy" class="card empty">正在搜索 Modrinth…</div>
        <div v-else-if="!modrinthHits.length" class="card empty">{{ !isTauri ? '请在桌面应用中使用 Modrinth。' : searched ? '暂无搜索结果，请更换关键词或查看日志。' : '搜索与当前游戏版本匹配的模组。' }}</div>
        <div v-else class="results">
          <article class="card pad stack" v-for="hit in modrinthHits" :key="hit.projectId">
            <h2>{{ hit.title }}</h2><p class="muted grow">{{ hit.description }}</p>
            <div class="spread"><small>下载 {{ hit.downloads.toLocaleString() }}</small><button :disabled="locked" @click="installFromModrinth(hit)">{{ installingModId === hit.projectId ? '安装中…' : '安装' }}</button></div>
          </article>
        </div>
      </template>
    </template>
    <Modal v-if="detailMod" :title="detailMod.name" @close="closeModDetail">
      <div>{{ detailMod.modId }} · {{ detailMod.version }} · {{ detailMod.enabled ? '已启用' : '已禁用' }}<small v-if="detailMod.authors.length">作者：{{ detailMod.authors.join(' / ') }}</small></div>
      <p>{{ detailMod.description || '该模组没有提供介绍。' }}</p>
      <div class="note">{{ detailMod.fileName }}<small>{{ humanSize(detailMod.sizeBytes) }} · {{ loaderLabel(detailMod.loader) }}</small></div>
      <div>
        <h3>依赖</h3><small v-if="!detailMod.depends.length">没有声明额外依赖。</small>
        <div v-for="dep in detailMod.depends" :key="dep" class="spread">{{ dep }}<small>{{ mods.some(m => m.modId === dep) ? '已安装' : '未找到' }}</small></div>
      </div>
      <div class="actions">
        <button @click="openModsDir">打开目录</button>
        <button :disabled="locked" @click="toggle(detailMod)">{{ detailMod.enabled ? '禁用' : '启用' }}</button>
        <button class="delete" :disabled="locked" @click="remove(detailMod)">删除</button>
        <button class="primary end" @click="closeModDetail">关闭</button>
      </div>
    </Modal>
  </div>
</template>

<style scoped>
.results { display: grid; grid-template-columns: repeat(auto-fill, minmax(255px, 1fr)); gap: 14px; }
.switch i { display: block; width: 33px; padding: 3px; background: #b5b5b5; border-radius: 12px; }
.switch i::before { content: ''; display: block; width: 14px; height: 14px; border-radius: 50%; background: white; transition: transform .15s; }
.switch[aria-checked=true] i { background: var(--ink); }
.switch[aria-checked=true] i::before { transform: translateX(13px); }
.link { max-width: 100%; flex-wrap: wrap; }
</style>
