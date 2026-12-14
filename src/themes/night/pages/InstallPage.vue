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
.stage { flex: 1; overflow-y: auto; padding: 26px 30px 34px; background: var(--bg); }
.page-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 20px; }
.page-head h1 { font-size: var(--fs-22); font-weight: 600; letter-spacing: -.01em; }
.page-head .sub { font-size: var(--fs-12); color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
.search { position: relative; flex: 1; max-width: 420px; }
.search svg { position: absolute; left: 12px; top: 50%; transform: translateY(-50%); width: 15px; height: 15px; stroke: var(--muted); stroke-width: 1.9; fill: none; }
.search input { width: 100%; height: 36px; padding: 0 12px 0 36px; border-radius: 9px; border: 1px solid var(--line); background: var(--panel-2); color: var(--text); font-size: var(--fs-13); font-family: var(--font); }
.search input::placeholder { color: var(--muted-2); }
.search input:focus { outline: none; border-color: #3a424d; }
.filters { display: flex; gap: 4px; margin-left: auto; }
.filter { height: 32px; padding: 0 13px; border-radius: 8px; border: 1px solid transparent; background: transparent; color: var(--muted); font-size: var(--fs-12); cursor: pointer; }
.filter:hover { color: var(--text); background: var(--panel-2); }
.filter.on { color: var(--text); background: var(--panel-2); border-color: var(--line); }
.install-wrap { display: flex; gap: 16px; align-items: flex-start; }
.list { flex: 1; min-width: 0; border: 1px solid var(--line); border-radius: var(--r-14); overflow: hidden; background: var(--panel); }
.list-head { display: grid; grid-template-columns: 170px 90px 1fr 120px; gap: 12px; padding: 10px 18px; background: var(--panel-2); border-bottom: 1px solid var(--line); font-size: var(--fs-11); color: var(--muted); }
.group-label { padding: 8px 18px 4px; font-size: var(--fs-11); color: var(--muted-2); background: var(--panel); }
.vrow { display: grid; grid-template-columns: 170px 90px 1fr 120px; gap: 12px; align-items: center; padding: 13px 18px; border-top: 1px solid var(--line-soft); position: relative; cursor: pointer; }
.vrow:hover { background: #171b20; }
.vrow.sel { background: #1a2027; box-shadow: inset 2px 0 0 var(--green); }
.vid { font: 600 var(--fs-14)/1.2 var(--mono); letter-spacing: -.01em; }
.vtype { display: inline-flex; align-items: center; height: 20px; padding: 0 8px; border-radius: 5px; font-size: var(--fs-11); background: var(--panel-2); border: 1px solid var(--line); color: var(--text-2); width: max-content; }
.vtype.snap { color: #d9b36c; border-color: rgba(217, 179, 108, .3); background: rgba(217, 179, 108, .08); }
.vdate { font-size: var(--fs-12); color: var(--muted); }
.vdate b { color: var(--green); font-weight: 600; }
.vact { display: flex; justify-content: flex-end; }
.vact .cancel { color: var(--danger); }
.vact .cancel:disabled { cursor: wait; }
.vact .ghost { height: 30px; padding: 0 14px; }
.vdone { display: inline-flex; align-items: center; gap: 6px; font-size: var(--fs-12); color: var(--muted); }
.vdone svg { width: 14px; height: 14px; stroke: var(--green); stroke-width: 2.2; fill: none; stroke-linecap: round; stroke-linejoin: round; }
.vrow.installing { background: rgba(87, 208, 111, .05); }
.vrow.installing .vid { color: var(--green); }
.progress { position: absolute; left: 0; bottom: 0; height: 2px; background: rgba(87, 208, 111, .16); width: 100%; }
.progress i { display: block; height: 100%; background: var(--green); transition: width .2s var(--ease); }
.detail { width: 304px; flex: none; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); padding: 18px; position: sticky; top: 0; }
.d-head { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.d-ver { font: 600 var(--fs-22)/1.1 var(--mono); letter-spacing: -.02em; }
.d-meta { font-size: var(--fs-11); color: var(--muted); margin-top: 6px; }
.d-block { margin-top: 18px; padding-top: 16px; border-top: 1px solid var(--line-soft); }
.d-label { display: block; font-size: var(--fs-12); color: var(--text-2); margin-bottom: 8px; }
.loader-opts { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
.loader { height: 36px; border-radius: 8px; border: 1px solid var(--line); background: var(--panel-2); color: var(--text-2); font-size: var(--fs-12); cursor: pointer; }
.loader:hover { border-color: #3a424d; color: var(--text); }
.loader.on { border-color: rgba(87, 208, 111, .5); background: rgba(87, 208, 111, .1); color: var(--green); }
.d-hint { font-size: var(--fs-11); color: var(--muted-2); margin-top: 8px; line-height: 1.5; }
.d-btn { width: 100%; justify-content: center; height: 46px; font-size: var(--fs-14); margin-top: 18px; border: 0; cursor: pointer; }
.d-btn:disabled { opacity: .65; cursor: default; }
.d-note { font-size: var(--fs-11); color: var(--muted-2); margin-top: 10px; line-height: 1.5; }
.empty-block { font-size: var(--fs-12); color: var(--muted); padding: 14px 16px; border: 1px dashed var(--line); border-radius: var(--r-12); background: var(--panel); }
</style>
