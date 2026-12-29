<script setup lang="ts">
import { computed, onMounted, watch } from "vue";
import {
  cancellableVersion, cancelling, cancelInstall, configSaved, gameDir, groupedRemote, install,
  installedGames, installingId, installFilter, installPick, installPickLoader, installSearch,
  installVersionWithLoader, loaderLabel, loadRemote, migrationRunning, openSettings, pct,
  remoteLoading, remoteVersions, launching, isTauri,
} from "../../launcher";
import Icon from "./Icon.vue";
const filters = { all: "全部", release: "正式版", snapshot: "快照" } as const;
const loaders = ["vanilla", "fabric", "forge", "neoforge", "quilt"] as const;
const locked = computed(() => !!installingId.value || migrationRunning.value || launching.value || !isTauri);
function typeLabel(type: string) { return type === "release" ? "正式版" : type === "snapshot" ? "快照" : "旧版"; }
onMounted(() => { if (!remoteLoading.value && !remoteVersions.value.length) void loadRemote(); });
watch(groupedRemote, groups => {
  if (!groups.some(group => group.items.some(v => v.id === installPick.value?.id))) {
    installPick.value = groups[0]?.items[0] ?? null;
  }
}, { immediate: true });
</script>

<template>
  <div class="page stack">
    <div class="spread"><h1>安装版本</h1><button class="flat" @click="openSettings('download')"><Icon name="settings" />下载设置</button></div>
    <div class="spread">
      <label class="search"><Icon name="search" /><input type="search" v-model="installSearch" aria-label="搜索可安装版本" placeholder="搜索版本，如 1.21.4" /></label>
      <div class="segments"><button v-for="(label, key) in filters" :key="key" :aria-pressed="key === installFilter" @click="installFilter = key">{{ label }}</button></div>
    </div>
    <div v-if="remoteLoading" class="card empty" role="status">正在读取 Mojang 版本清单…</div>
    <div v-else-if="!remoteVersions.length" class="card empty">无法读取版本清单，请检查网络或查看日志。<button @click="loadRemote">重新加载</button></div>
    <div v-else-if="!groupedRemote.length" class="card empty">没有匹配的版本<button @click="installSearch = ''; installFilter = 'all'">清除筛选</button></div>
    <div v-else class="split">
      <div class="card list">
        <section v-for="group in groupedRemote" :key="group.label">
          <h3>{{ group.label }}</h3>
          <div class="line entry" v-for="v in group.items" :key="v.id" :class="{ active: v.id === installPick?.id }">
            <button class="grow" :aria-pressed="v.id === installPick?.id" @click="installPick = v">
              <strong>{{ v.id }}</strong>
              <span class="muted">{{ typeLabel(v.type) }} · {{ v.releaseTime?.slice(0, 10) }}</span>
            </button>
            <button v-if="cancellableVersion === v.id" class="compact" :disabled="cancelling" @click="cancelInstall">{{ cancelling ? '取消中…' : `取消下载 ${pct}%` }}</button>
            <span v-else-if="installedGames.has(v.id)" class="muted">已安装</span>
            <button v-else class="compact" :disabled="locked" @click="install(v.id)">安装原版</button>
            <progress v-if="installingId === v.id" max="100" :value="pct" aria-label="安装进度" />
          </div>
        </section>
      </div>
      <aside v-if="installPick" class="card pad stack">
        <div><h2>{{ installPick.id }}</h2><small>{{ typeLabel(installPick.type) }} · {{ installPick.releaseTime?.slice(0, 10) }}</small></div>
        <div>
          <h3>加载器</h3>
          <div class="options">
            <button v-for="loader in loaders" :key="loader" :aria-pressed="installPickLoader === loader" @click="installPickLoader = loader">{{ loaderLabel(loader) }}</button>
          </div>
          <small>{{ installPickLoader === 'vanilla' ? '只安装游戏本体。' : '先安装原版，再安装对应加载器。' }}</small>
        </div>
        <button class="primary" :disabled="locked" @click="installVersionWithLoader(installPick.id, installPickLoader)">
          <Icon name="install" />{{ installingId ? '正在安装…' : migrationRunning ? '正在迁移…' : '开始安装' }}
        </button>
        <div class="muted">{{ configSaved.downloadSource === 'official' ? '官方源' : '镜像源' }} · {{ configSaved.downloadConcurrency }} 并发<small>{{ gameDir }}</small></div>
      </aside>
    </div>
  </div>
</template>

<style scoped>
.split { display: grid; grid-template-columns: minmax(0, 1fr) clamp(242px, 24vw, 340px); align-items: start; gap: var(--gap); }
.list { overflow: hidden; }
.list h3 { padding: 10px 16px; color: var(--muted); font-size: 13px; background: #fafafa; }
.entry { padding-right: 15px; border-top: 1px solid var(--rule); position: relative; }
.entry.active { background: #efefef; box-shadow: inset 3px 0 #222; }
.entry:hover { background: #f7f7f7; }
.entry .grow { border: none; background: transparent; padding: 14px 16px; flex-wrap: wrap; justify-content: space-between; white-space: normal; text-align: left; outline-offset: -3px; }
.entry progress { position: absolute; bottom: 0; height: 3px; }
aside { position: sticky; top: 12px; max-height: calc(100vh - var(--bar) - var(--footer) - var(--logs) - 24px); overflow-y: auto; }
aside h2 { font-size: 23px; }
.options { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; margin: 10px 0; }
.options button { padding: 7px; }
.options button:first-child { grid-column: span 2; }
.options button[aria-pressed=true] { border-color: #222; background: var(--soft); font-weight: 600; }
</style>
