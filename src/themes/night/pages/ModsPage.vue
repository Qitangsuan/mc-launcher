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
          <span class="mod-mark"><svg viewBox="0 0 24 24"><path d="M12 2l8 4.5v9L12 20l-8-4.5v-9z" /><path d="M12 11l8-4.5M12 11L4 6.5M12 11v9" /></svg></span>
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
          <span class="mod-mark lg"><svg viewBox="0 0 24 24"><path d="M12 2l8 4.5v9L12 20l-8-4.5v-9z" /><path d="M12 11l8-4.5M12 11L4 6.5M12 11v9" /></svg></span>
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
.stage { flex: 1; overflow-y: auto; padding: 26px 30px 34px; background: var(--bg); }
.page-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 20px; }
.page-head h1 { font-size: var(--fs-22); font-weight: 600; letter-spacing: -.01em; }
.page-head .sub { font-size: var(--fs-12); color: var(--muted); }
.toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 16px; }
.search { position: relative; flex: 1; max-width: 460px; }
.search svg { position: absolute; left: 12px; top: 50%; transform: translateY(-50%); width: 15px; height: 15px; stroke: var(--muted); stroke-width: 1.9; fill: none; }
.search input { width: 100%; height: 36px; padding: 0 12px 0 36px; border-radius: 9px; border: 1px solid var(--line); background: var(--panel-2); color: var(--text); font-size: var(--fs-13); font-family: var(--font); }
.search input::placeholder { color: var(--muted-2); }
.search input:focus { outline: none; border-color: #3a424d; }
.search input:disabled { opacity: .6; }
section { margin-bottom: 26px; }
.sec-head { display: flex; align-items: baseline; gap: 10px; margin-bottom: 10px; }
.sec-head h2 { font-size: var(--fs-16); font-weight: 600; }
.sec-head .count { font-size: var(--fs-12); color: var(--muted); }
.mod-toolbar { display: flex; align-items: center; gap: 10px; margin-bottom: 10px; }
.mod-toolbar .search { max-width: 240px; flex: none; }
.chips { display: flex; gap: 6px; margin-left: auto; }
.chip-filter { height: 30px; padding: 0 12px; border-radius: 8px; border: 1px solid var(--line); background: var(--panel-2); color: var(--muted); font-size: var(--fs-12); cursor: pointer; }
.chip-filter:hover { color: var(--text); }
.chip-filter.on { color: var(--text); border-color: #3a424d; background: var(--panel-3); }
.list { border: 1px solid var(--line); border-radius: var(--r-14); overflow: hidden; background: var(--panel); }
.modrow { display: flex; align-items: center; gap: 12px; padding: 11px 16px; border-bottom: 1px solid var(--line-soft); }
.modrow:last-child { border-bottom: 0; }
.modrow:hover { background: #171b20; }
.mod-mark { width: 32px; height: 32px; border-radius: 8px; background: var(--panel-2); border: 1px solid var(--line); display: grid; place-items: center; flex: none; }
.mod-mark svg { width: 16px; height: 16px; stroke: var(--green); stroke-width: 1.8; fill: none; stroke-linecap: round; stroke-linejoin: round; }
.mod-mark.lg { width: 46px; height: 46px; border-radius: 12px; }
.mod-mark.lg svg { width: 22px; height: 22px; }
.mod-main { flex: 1; min-width: 0; display: block; text-decoration: none; color: inherit; }
.mod-main:hover .modname { color: var(--green); }
.modname { display: block; font-size: var(--fs-13); font-weight: 500; }
.mod-author { font-size: var(--fs-11); color: var(--muted-2); font-weight: 400; margin-left: 6px; }
.modmeta { display: block; font-size: var(--fs-11); color: var(--muted); margin-top: 1px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.mod-ver { font: 11px/1 var(--mono); color: var(--muted); flex: none; }
.upd-tag { font-size: var(--fs-11); color: var(--amber); background: rgba(217, 179, 108, .1); border: 1px solid rgba(217, 179, 108, .3); border-radius: 5px; padding: 1px 6px; flex: none; }
.modrow .iconbtn { width: 28px; height: 28px; }
.modrow .iconbtn:hover { color: var(--danger); border-color: rgba(229, 115, 115, .4); }
.results { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }
.result { background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); padding: 14px; display: flex; flex-direction: column; gap: 5px; }
.r-head { display: flex; align-items: center; gap: 8px; }
.result h3 { font-size: var(--fs-13); font-weight: 600; }
.r-badge { font-size: var(--fs-11); color: var(--green); background: rgba(87, 208, 111, .1); border: 1px solid rgba(87, 208, 111, .3); border-radius: 5px; padding: 1px 6px; flex: none; }
.result p { font-size: var(--fs-11); color: var(--muted); line-height: 1.5; }
.r-meta { font-size: var(--fs-11); color: var(--muted-2); }
.rfoot { display: flex; align-items: center; gap: 8px; margin-top: 8px; }
.rfoot .ghost { height: 28px; padding: 0 12px; font-size: var(--fs-11); }
.empty-block { font-size: var(--fs-12); color: var(--muted); padding: 14px 16px; border: 1px dashed var(--line); border-radius: var(--r-12); background: var(--panel); }
.modal { position: fixed; inset: 0; z-index: 60; }
.modal-backdrop { position: absolute; inset: 0; background: rgba(5, 7, 9, .68); }
.modal-card { position: absolute; left: 50%; top: 50%; transform: translate(-50%, -50%); width: 620px; max-height: 78vh; overflow-y: auto; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-16); padding: 24px; box-shadow: 0 30px 90px rgba(0, 0, 0, .55); }
.modal-close { position: absolute; right: 14px; top: 14px; width: 30px; height: 30px; display: grid; place-items: center; border: 1px solid var(--line); border-radius: 8px; color: var(--muted); background: var(--panel); cursor: pointer; }
.modal-close:hover { color: var(--text); border-color: #3a424d; }
.modal-close svg { width: 14px; height: 14px; stroke: currentColor; stroke-width: 2; fill: none; stroke-linecap: round; }
.md-head { display: flex; align-items: center; gap: 12px; padding-right: 36px; }
.md-head h2 { font-size: var(--fs-16); font-weight: 600; line-height: 1.3; }
.md-sub { display: block; font-size: var(--fs-12); color: var(--muted); margin-top: 2px; }
.md-head .r-badge { margin-left: auto; flex: none; }
.md-sec { margin-top: 18px; padding-top: 16px; border-top: 1px solid var(--line-soft); }
.md-sec h3 { font-size: var(--fs-13); font-weight: 600; margin-bottom: 6px; }
.md-sec p { font-size: var(--fs-12); color: var(--text-2); line-height: 1.75; max-width: 60ch; }
.md-authors { color: var(--text-2) !important; font-size: var(--fs-12) !important; }
.md-file { color: var(--muted-2) !important; font-size: var(--fs-11) !important; }
.dep { display: flex; align-items: center; gap: 8px; font-size: var(--fs-12); color: var(--text-2); padding: 5px 0; }
.dep-dot { width: 7px; height: 7px; border-radius: 50%; flex: none; background: var(--muted-2); }
.dep-dot.ok { background: var(--green); }
.dep-state { margin-left: auto; font-size: var(--fs-11); color: var(--green); }
.dep-state.miss { color: var(--amber); }
.md-actions { display: flex; gap: 8px; margin-top: 18px; padding-top: 16px; border-top: 1px solid var(--line-soft); }
</style>
