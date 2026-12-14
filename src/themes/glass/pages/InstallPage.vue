<template>
  <main class="stage">
    <div class="page-head">
      <h1>安装版本</h1>
      <span class="sub">Mojang 官方清单 · 已安装 {{ installedCount }} 个 · 点版本选加载器</span>
    </div>
    <div class="toolbar">
      <label class="search">
        <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7" /><path d="M16.5 16.5L21 21" /></svg>
        <input v-model="installSearch" placeholder="搜索版本，如 1.20.4" />
      </label>
      <div class="filters">
        <button class="filter" :class="{ on: installFilter === 'all' }" @click="installFilter = 'all'">全部</button>
        <button class="filter" :class="{ on: installFilter === 'release' }" @click="installFilter = 'release'">正式版</button>
        <button class="filter" :class="{ on: installFilter === 'snapshot' }" @click="installFilter = 'snapshot'">快照</button>
      </div>
    </div>

    <div v-if="remoteLoading" class="empty-block">正在拉取 Mojang 版本清单…</div>

    <div v-else class="install-wrap">
      <div class="list">
        <div class="list-head"><span>版本</span><span>类型</span><span>发布时间</span><span></span></div>
        <template v-for="g in groupedRemote" :key="g.label">
          <div class="group-label">{{ g.label }}</div>
          <div
            v-for="v in g.items"
            :key="v.id"
            class="vrow"
            :class="{ sel: installPick?.id === v.id, installing: installingId === v.id }"
            @click="installPick = v"
          >
            <span class="vid">{{ v.id }}</span>
            <span class="vtype" :class="{ snap: v.type !== 'release' }">{{ v.type === "release" ? "正式版" : "快照" }}</span>
            <span class="vdate">
              {{ v.releaseTime ? v.releaseTime.slice(0, 10) : "" }}
              <b v-if="installingId === v.id">下载中 {{ pct }}%</b>
            </span>
            <span class="vact">
              <button v-if="cancellableVersion === v.id" class="ghost cancel" :disabled="cancelling" @click.stop="cancelInstall">
                {{ cancelling ? "取消中…" : "取消下载" }}
              </button>
              <span v-else-if="isInstalled(v.id)" class="vdone"><svg viewBox="0 0 24 24"><path d="M4 12.5l5 5L20 6.5" /></svg>已安装</span>
              <button v-else class="ghost" :disabled="!!installingId" @click.stop="install(v.id)">{{ installingId === v.id ? "安装中…" : "安装" }}</button>
            </span>
            <span v-if="installingId === v.id" class="progress"><i :style="{ width: pct + '%' }"></i></span>
          </div>
        </template>
        <div v-if="!groupedRemote.length" class="empty-block" style="margin: 12px 18px">没有匹配的版本</div>
      </div>

      <aside v-if="installPick" class="detail">
        <div class="d-head">
          <span class="d-ver">{{ installPick.id }}</span>
          <span class="vtype" :class="{ snap: installPick.type !== 'release' }">{{ installPick.type === "release" ? "正式版" : "快照" }}</span>
        </div>
        <p class="d-meta">{{ installPick.releaseTime ? installPick.releaseTime.slice(0, 10) : "" }} · Mojang 官方清单</p>

        <div class="d-block">
          <span class="d-label">加载器</span>
          <div class="loader-opts">
            <button
              v-for="o in loaders"
              :key="o.value"
              class="loader"
              :class="{ on: installPickLoader === o.value }"
              @click="installPickLoader = o.value"
            >{{ o.label }}</button>
          </div>
          <p class="d-hint">选加载器会先装原版，再自动装对应加载器并建好实例。</p>
        </div>

        <button class="launch d-btn" :disabled="!!installingId" @click="startInstall">{{ installLabel }}</button>
        <p class="d-note">安装到 {{ gameDir || "%APPDATA%\\.minecraft" }} · 镜像源 · 8 并发</p>
      </aside>
    </div>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted, watch } from "vue";
import {
  remoteVersions, remoteLoading, installSearch, installFilter, installPick, installPickLoader,
  groupedRemote, installedGames, installingId, pct, gameDir, isTauri,
  loadRemote, install, installVersionWithLoader, cancellableVersion, cancelling, cancelInstall,
} from "../../../launcher";

const loaders: { label: string; value: "vanilla" | "fabric" | "forge" | "neoforge" | "quilt" }[] = [
  { label: "原版", value: "vanilla" },
  { label: "Fabric", value: "fabric" },
  { label: "Forge", value: "forge" },
  { label: "NeoForge", value: "neoforge" },
  { label: "Quilt", value: "quilt" },
];

const installedCount = computed(() => installedGames.value.size);
const isInstalled = (id: string) => installedGames.value.has(id);
const installLabel = computed(() => {
  if (installingId.value && installPick.value && installingId.value === installPick.value.id) return "安装中 " + pct.value + "%";
  return "开始安装";
});

async function startInstall() {
  if (!installPick.value) return;
  await installVersionWithLoader(installPick.value.id, installPickLoader.value);
}

onMounted(async () => {
  await loadRemote();
  if (!installPick.value && remoteVersions.value.length) installPick.value = remoteVersions.value[0];
});
watch(remoteVersions, (list) => {
  if (!installPick.value && list.length) installPick.value = list[0];
});
</script>

<style scoped>
.stage { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 26px 30px; }
.page-head { display: flex; align-items: baseline; gap: 12px; margin-bottom: 18px; }
.page-head h1 { font-size: 22px; font-weight: 600; letter-spacing: -0.01em; color: var(--text); }
.page-head .sub { font-size: 12px; color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 14px; flex-wrap: wrap; }
.search { position: relative; flex: 1; max-width: 380px; }
.search svg { position: absolute; left: 13px; top: 50%; transform: translateY(-50%); width: 15px; height: 15px; stroke: var(--muted); stroke-width: 1.9; fill: none; }
.search input { width: 100%; height: 38px; padding: 0 14px 0 38px; border-radius: 11px; border: 1px solid var(--line); background: #fff; color: var(--text); font-size: 12px; font-family: var(--font); }
.search input::placeholder { color: var(--muted-2); }
.search input:focus { outline: none; border-color: var(--green); box-shadow: 0 0 0 3px rgba(212, 72, 31, 0.12); }
.filters { display: flex; gap: 6px; }
.filter { height: 32px; padding: 0 14px; border-radius: 999px; border: 1px solid var(--line); background: rgba(255, 255, 255, 0.8); color: var(--muted); font-size: 12px; cursor: pointer; transition: all 0.16s var(--ease); }
.filter:hover { color: var(--text); background: #fff; }
.filter.on { color: #b93a15; border-color: rgba(204, 69, 32, 0.3); background: rgba(204, 69, 32, 0.1); }
.install-wrap { display: grid; grid-template-columns: minmax(0, 1fr) 330px; gap: 16px; align-items: start; }
.list { background: rgba(255, 255, 255, 0.92); border: 1px solid var(--line); border-radius: 16px; overflow: hidden; box-shadow: 0 10px 26px rgba(24, 39, 75, 0.07); }
.list-head { display: grid; grid-template-columns: minmax(0, 1fr) 108px 128px 108px; gap: 10px; padding: 10px 16px; font-size: 12px; color: var(--muted); background: rgba(24, 39, 75, 0.03); border-bottom: 1px solid var(--line); }
.vrow { display: grid; grid-template-columns: minmax(0, 1fr) 108px 128px 108px; gap: 10px; align-items: center; padding: 10px 16px; border-bottom: 1px solid var(--line-soft); cursor: pointer; transition: background 0.14s var(--ease); }
.vrow:hover { background: rgba(24, 39, 75, 0.025); }
.vrow.sel { background: rgba(204, 69, 32, 0.06); }
.group-label { padding: 8px 16px; font-size: 12px; color: var(--muted); background: rgba(24, 39, 75, 0.04); border-bottom: 1px solid var(--line-soft); }
.vid { font: 12px/1 var(--mono); color: var(--text); }
.vdate { font: 12px/1 var(--mono); color: var(--muted); }
.vtype .tag { font-size: 12px; border-radius: 999px; padding: 2px 9px; background: rgba(76, 132, 64, 0.12); color: #3f6b34; }
.vact { display: flex; justify-content: flex-end; }
.vdone { display: inline-flex; align-items: center; gap: 5px; font-size: 12px; color: #3f6b34; }
.vdone svg { width: 13px; height: 13px; stroke: currentColor; stroke-width: 2; fill: none; }
.detail { background: rgba(255, 255, 255, 0.94); border: 1px solid var(--line); border-radius: 16px; padding: 18px 20px; box-shadow: 0 10px 26px rgba(24, 39, 75, 0.07); position: sticky; top: 0; }
.d-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 6px; }
.d-ver { font: 600 22px/1 var(--mono); color: var(--text); }
.d-meta { font-size: 12px; color: var(--muted); }
.d-label { display: block; font-size: 12px; color: var(--muted); margin: 16px 0 8px; }
.loader { display: flex; flex-wrap: wrap; gap: 6px; }
.loader-opts { display: flex; flex-wrap: wrap; gap: 6px; }
.loader-opts .loader { height: 30px; padding: 0 13px; border-radius: 9px; border: 1px solid var(--line); background: #fff; color: var(--text-2); font-size: 12px; cursor: pointer; font-family: var(--font); transition: all 0.15s var(--ease); }
.loader-opts .loader:hover { border-color: #d3dae4; color: var(--text); }
.loader-opts .loader.on { border-color: rgba(204, 69, 32, 0.34); background: rgba(204, 69, 32, 0.09); color: #b93a15; font-weight: 600; }
.d-hint, .d-note { font-size: 12px; color: var(--muted); line-height: 1.6; margin-top: 10px; }
.progress { height: 8px; border-radius: 999px; background: rgba(24, 39, 75, 0.07); overflow: hidden; margin-top: 12px; }
.progress i { display: block; height: 100%; background: linear-gradient(90deg, #e05426, #c33d16); border-radius: 999px; }
.empty-block { background: rgba(255, 255, 255, 0.86); border: 1px dashed var(--line); border-radius: 14px; padding: 18px 20px; font-size: 12px; color: var(--muted); }

</style>
