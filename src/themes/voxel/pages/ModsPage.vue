<template>
  <main class="stage">
    <div class="page-head">
      <h1>模组</h1>
      <span class="sub" v-if="selected">{{ selected.id }} · {{ loaderLabel(selected.loader) }} · 已启用 {{ enabledModCount }} / {{ mods.length }}</span>
    </div>
    <div class="toolbar">
      <label class="search">
        <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7" /><path d="M16.5 16.5L21 21" /></svg>
        <input
          v-model="modrinthQuery"
          :placeholder="isTauri ? '在 Modrinth 搜索模组，回车' : '浏览器预览模式不支持搜索'"
          :disabled="!isTauri"
          @keyup.enter="searchModrinth"
        />
      </label>
      <button class="ghost" @click="openModsDir">打开 mods 文件夹</button>
      <button class="ghost" :disabled="updateChecking" @click="checkModUpdates">{{ updateChecking ? "检查中…" : "检查更新" }}</button>
      <a class="ghost" href="#" style="margin-left: auto" @click.prevent="go('library')">返回内容页</a>
    </div>

    <section>
      <div class="sec-head">
        <h2>已安装</h2>
        <span class="count">{{ mods.length }} 个 · 启用 {{ enabledModCount }} 个</span>
        <button v-if="modUpdates.length" class="ghost" style="margin-left: auto" @click="applyAllUpdates">全部更新（{{ modUpdates.length }}）</button>
      </div>
      <div class="mod-toolbar">
        <label class="search">
          <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7" /><path d="M16.5 16.5L21 21" /></svg>
          <input v-model="modsQuery" placeholder="筛选已安装模组" />
        </label>
        <div class="chips">
          <button class="chip-filter" :class="{ on: modsFilter === 'all' }" @click="modsFilter = 'all'">全部 {{ mods.length }}</button>
          <button class="chip-filter" :class="{ on: modsFilter === 'enabled' }" @click="modsFilter = 'enabled'">已启用 {{ enabledModCount }}</button>
          <button class="chip-filter" :class="{ on: modsFilter === 'disabled' }" @click="modsFilter = 'disabled'">已禁用 {{ mods.length - enabledModCount }}</button>
          <button class="chip-filter" :class="{ on: modsFilter === 'updatable' }" @click="modsFilter = 'updatable'">可更新 {{ modUpdates.length }}</button>
        </div>
      </div>
      <div class="list">
        <div v-for="m in filteredMods" :key="m.fileName" class="modrow">
          <span class="mod-mark"><svg class="px" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="4" width="12" height="9" fill="#C98F4E"/><rect x="2" y="4" width="12" height="2" fill="#E0AC6C"/><rect x="7" y="6" width="2" height="4" fill="#4E9A2C"/><rect x="6" y="3" width="4" height="2" fill="#A8703A"/></svg></span>
          <a class="mod-main" href="#" @click.prevent="viewMod(m)">
            <span class="modname">{{ m.name }}<span class="mod-author">{{ m.modId }}</span></span>
            <span class="modmeta">{{ m.fileName }}</span>
          </a>
          <span class="mod-ver">v{{ m.version }}</span>
          <span v-if="modUpdates.some((u) => u.fileName === m.fileName)" class="upd-tag">可更新</span>
          <label class="sw" :title="m.enabled ? '点击禁用' : '点击启用'"><input type="checkbox" :checked="m.enabled" @change="toggleMod(m)" /><span></span></label>
          <button class="iconbtn" title="删除" @click="deleteMod(m)"><svg viewBox="0 0 24 24"><path d="M4 7h16M9 7V5h6v2M6 7l1 13h10l1-13" /></svg></button>
        </div>
        <div v-if="!filteredMods.length" class="empty-block" style="margin: 12px 16px">{{ mods.length ? "没有匹配的模组" : "还没有安装模组" }}</div>
      </div>
    </section>

    <section>
      <div class="sec-head">
        <h2>从 Modrinth 安装</h2>
        <span class="count" v-if="selected">适合 {{ selected.gameVersion }} · {{ loaderLabel(selected.loader) }}</span>
      </div>
      <div v-if="!isTauri" class="empty-block">浏览器预览模式不能搜索 Modrinth，跑起 Tauri 应用后可用。</div>
      <div v-else-if="!modrinthHits.length" class="empty-block">在上面搜索框输入关键词、回车，结果会出现在这里。</div>
      <div v-else class="results">
        <div v-for="hit in modrinthHits" :key="hit.projectId" class="result">
          <div class="r-head"><h3>{{ hit.title }}</h3><span class="r-badge">兼容</span></div>
          <p>{{ hit.description }}</p>
          <span class="r-meta">下载 {{ hit.downloads.toLocaleString() }}</span>
          <div class="rfoot">
            <button class="ghost" :disabled="installingModId === hit.projectId" @click="installFromModrinth(hit)">
              {{ installingModId === hit.projectId ? "安装中…" : "安装" }}
            </button>
          </div>
        </div>
      </div>
    </section>

    <div v-if="detailMod" class="modal">
      <div class="modal-backdrop" @click="closeModDetail"></div>
      <div class="modal-card">
        <button class="modal-close" title="关闭" @click="closeModDetail"><svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
        <div class="md-head">
          <span class="mod-mark lg"><svg class="px" viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="4" width="12" height="9" fill="#C98F4E"/><rect x="2" y="4" width="12" height="2" fill="#E0AC6C"/><rect x="7" y="6" width="2" height="4" fill="#4E9A2C"/><rect x="6" y="3" width="4" height="2" fill="#A8703A"/></svg></span>
          <div>
            <h2>{{ detailMod.name }}</h2>
            <span class="md-sub">{{ detailMod.modId }} · v{{ detailMod.version }} · {{ detailMod.enabled ? "已启用" : "已禁用" }}</span>
          </div>
          <span class="r-badge">本地文件</span>
        </div>

        <div class="md-sec">
          <h3>这个模组做什么</h3>
          <p v-if="detailMod.description">{{ detailMod.description }}</p>
          <p v-else>这个模组没有在 jar 里写介绍，可以去 Modrinth 页面看详情。</p>
          <p v-if="detailMod.authors.length" class="md-authors">作者：{{ detailMod.authors.join(" / ") }}</p>
          <p class="md-file">文件：{{ detailMod.fileName }} · {{ humanSize(detailMod.sizeBytes) }} · {{ loaderLabel(detailMod.loader) }} 加载器</p>
        </div>

        <div class="md-sec">
          <h3>依赖</h3>
          <template v-if="detailMod.depends.length">
            <div v-for="dep in detailMod.depends" :key="dep" class="dep">
              <span class="dep-dot" :class="{ ok: hasMod(dep) }"></span>{{ dep }}
              <span class="dep-state" :class="{ miss: !hasMod(dep) }">{{ hasMod(dep) ? "已安装" : "未安装" }}</span>
            </div>
          </template>
          <p v-else>没有声明额外依赖。</p>
        </div>

        <div class="md-actions">
          <button class="ghost" @click="openModsDir">打开文件夹</button>
          <button class="ghost" @click="toggleMod(detailMod)">{{ detailMod.enabled ? "禁用" : "启用" }}</button>
          <button class="ghost" @click="deleteMod(detailMod)">删除</button>
          <button class="ghost" style="margin-left: auto" @click="closeModDetail">关闭</button>
        </div>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
import { onMounted } from "vue";
import {
  mods, modsQuery, modsFilter, filteredMods, enabledModCount, modUpdates, updateChecking,
  detailMod, viewMod, closeModDetail, toggleMod, deleteMod, checkModUpdates, applyUpdate,
  openModsDir, modrinthQuery, modrinthHits, modrinthBusy, installingModId,
  searchModrinth, installFromModrinth, selected, loaderLabel, isTauri, humanSize, go, loadMods, versionBatch,
} from "../../../launcher";

function hasMod(modId: string) {
  return mods.value.some((m) => m.modId === modId);
}

async function applyAllUpdates() {
  for (const u of [...modUpdates.value]) {
    await applyUpdate(u);
  }
}

onMounted(() => {
  loadMods(versionBatch.value);
});
</script>

<style scoped>
/* 方块纪元 · 像素风（布局沿用同构样式，换成硬边、零圆角、硬阴影） */
.stage { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 26px 30px; }
.page-head { display: flex; align-items: baseline; gap: 12px; margin-bottom: 18px; }
.page-head h1 { font-size: 22px; font-weight: 600; letter-spacing: -0.01em; color: var(--text); }
.page-head .sub { font-size: 12px; color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 16px; flex-wrap: wrap; }
.search { position: relative; flex: 1; max-width: 420px; }
.search svg { position: absolute; left: 13px; top: 50%; transform: translateY(-50%); width: 15px; height: 15px; stroke: var(--muted); stroke-width: 1.9; fill: none; }
.search input { width: 100%; height: 38px; padding: 0 14px 0 38px; border-radius: 0; border: 2px solid var(--line); background: #fff; color: var(--text); font-size: 12px; font-family: var(--font); }
.search input::placeholder { color: var(--muted-2); }
.search input:focus { outline: none; border-color: var(--green); box-shadow: 0 0 0 3px rgba(212, 72, 31, 0.12); }
section { margin-bottom: 24px; }
.sec-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 12px; }
.sec-head h2 { font-size: 16px; font-weight: 600; color: var(--text); }
.sec-head .count { font-size: 12px; color: var(--muted); }
.mod-toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 12px; flex-wrap: wrap; }
.mod-toolbar .search { max-width: 260px; flex: none; }
.chips { display: flex; gap: 6px; margin-left: auto; }
.chip-filter { height: 32px; padding: 0 14px; border-radius: 0; border: 2px solid var(--line); background: var(--panel-2); color: var(--muted); font-size: 12px; cursor: pointer; transition: all 0.16s var(--ease); }
.chip-filter:hover { color: var(--text); background: #fff; }
.chip-filter.on { color: #3a5f2d; border-color: rgba(204, 69, 32, 0.3); background: rgba(77, 124, 60, 0.16); }
.list { background: var(--panel); border: 2px solid var(--line); border-radius: 0; overflow: hidden; box-shadow: 3px 3px 0 #232a1c; }
.modrow { display: grid; grid-template-columns: 34px minmax(0, 1fr) 90px 96px 56px 36px; gap: 12px; align-items: center; padding: 11px 16px; border-bottom: 2px solid var(--line-soft); }
.modrow:last-child { border-bottom: 0; }
.modrow:hover { background: rgba(42, 49, 34, 0.08); }
.mod-mark { width: 32px; height: 32px; border-radius: 0; display: grid; place-items: center; background: rgba(77, 124, 60, 0.12); }
.mod-mark svg { width: 22px; height: 22px; image-rendering: pixelated; }
.mod-main { min-width: 0; display: flex; flex-direction: column; gap: 2px; color: var(--text); text-decoration: none; }
.modname { font-size: 12px; font-weight: 600; display: flex; align-items: baseline; gap: 7px; }
.mod-author { font: 12px/1 var(--mono); color: var(--text-2); font-weight: 400; }
.modmeta { font: 12px/1.4 var(--mono); color: var(--muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.mod-version { font: 12px/1 var(--mono); color: var(--text-2); }
.mod-state { display: flex; }
.badge-state { display: inline-flex; align-items: center; height: 22px; padding: 0 9px; border-radius: 0; font-size: 12px; background: rgba(42, 49, 34, 0.08); color: var(--muted); }
.badge-state.upd { background: rgba(201, 162, 39, 0.2); color: #6b5410; }
.badge-state.ok { background: rgba(77, 124, 60, 0.16); color: #3a5f2d; }
.mod-actions { display: flex; align-items: center; gap: 8px; justify-content: flex-end; }
.hits { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; }
.hit { background: var(--panel); border: 2px solid var(--line); border-radius: 0; padding: 14px 16px; display: flex; flex-direction: column; gap: 8px; box-shadow: 3px 3px 0 #232a1c; }
.hit h3 { font-size: 12px; font-weight: 600; }
.hit p { font-size: 12px; color: var(--muted); line-height: 1.6; }
.hit .foot { margin-top: auto; display: flex; align-items: center; gap: 8px; }
.hit .dl { font: 12px/1 var(--mono); color: var(--text-2); margin-right: auto; }
.empty-block { background: var(--panel-2); border: 1px dashed var(--line); border-radius: 0; padding: 18px 20px; font-size: 12px; color: var(--muted); }


</style>
