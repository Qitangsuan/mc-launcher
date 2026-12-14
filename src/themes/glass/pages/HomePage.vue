<template>
  <main class="stage">
    <div class="wrap">
      <section class="hero glass">
        <div class="hero-text">
          <span class="eyebrow">当前版本</span>
          <h1 class="ver">{{ selected?.gameVersion ?? "—" }}<span v-if="isNewest" class="badge">最新</span></h1>
          <p class="meta">
            <span v-if="selected" class="tag"><i class="dot"></i>{{ loaderLabel(selected.loader) }} · 已就绪</span>
            <span v-if="selected">Java {{ selected.javaMajor ?? "?" }}</span>
            <span v-if="worlds[0]" class="muted">·</span>
            <span v-if="worlds[0]">上次游玩 {{ humanTime(worlds[0].lastPlayed) }}</span>
            <span v-if="!selected" class="muted">还没有安装任何版本</span>
          </p>
          <p class="note">
            {{ selected ? "文件完整性校验通过。模组、存档、资源包全部就位，随时可以出发。" : "去「安装」挑一个游戏版本，装好就能启动。" }}
          </p>
          <div class="launchrow">
            <button v-if="!selected" class="launch" @click="go('install')">
              <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>
              <span>安装版本</span>
            </button>
            <button v-else-if="gameRunning" class="launch stop" :disabled="launching" @click="stopGame">
              <svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2" /></svg>
              <span>停止游戏</span>
            </button>
            <button v-else class="launch" :disabled="launching" @click="launch()">
              <svg viewBox="0 0 24 24"><path d="M7 4.5v15l12-7.5z" /></svg>
              <span>{{ launching ? "启动中…" : "启动游戏" }}</span>
            </button>
            <div class="side">
              <a class="btn ghost" href="#" @click.prevent="go('library')">内容管理</a>
              <a class="btn ghost" href="#" @click.prevent="go('mods')">装模组</a>
              <a class="btn ghost" href="#" @click.prevent="openSettings('launch')">启动设置</a>
            </div>
          </div>
        </div>
        <div class="shot">
          <img class="cover" src="/cover.jpg" alt="黄昏时分的方块世界：雪山、草原与河流" />
        </div>
      </section>

      <template v-if="worlds.length">
        <div class="sec-head">
          <h2>最近存档</h2>
          <span class="count">{{ worlds.length }} 个</span>
          <span class="spacer"></span>
          <a class="btn sm ghost" href="#" @click.prevent="go('library')">全部</a>
        </div>
        <div class="saves">
          <a
            v-for="(w, i) in worlds.slice(0, 3)"
            :key="w.dirName"
            class="save glass"
            href="#"
            @click.prevent="go('library')"
          >
            <span class="thumb">
              <svg viewBox="0 0 92 60" preserveAspectRatio="none" aria-hidden="true">
                <rect width="92" height="60" :fill="thumbBg(i)" />
                <path d="M0 40 L24 24 L42 36 L62 20 L92 38 V60 H0 Z" :fill="thumbBg2(i)" />
                <path d="M0 47 L32 37 L58 47 L92 41 V60 H0 Z" :fill="thumbBg3(i)" />
              </svg>
            </span>
            <span class="save-text">
              <b>{{ w.displayName }}</b>
              <span>{{ humanTime(w.lastPlayed) }} · {{ humanSize(w.sizeBytes) }}</span>
            </span>
          </a>
        </div>
      </template>
      <p v-else class="empty-hint">还没有存档记录。启动一次游戏后，这里会列出最近玩过的世界。</p>

      <div class="sec-head"><h2>快捷</h2></div>
      <div class="quick">
        <a class="card" href="#" @click.prevent="go('library')">
          <span class="ico">
            <svg viewBox="0 0 24 24"><path d="M3 7.5L12 3l9 4.5v9L12 21l-9-4.5z" /><path d="M3 7.5l9 4.5 9-4.5M12 12v9" /></svg>
          </span>
          <span><b>内容管理</b><span>存档、资源包、服务器</span></span>
        </a>
        <a class="card" href="#" @click.prevent="go('mods')">
          <span class="ico">
            <svg viewBox="0 0 24 24"><path d="M12 3l9 5-9 5-9-5z" /><path d="M3 12.5l9 5 9-5" /><path d="M3 16.5l9 5 9-5" /></svg>
          </span>
          <span><b>装模组</b><span>已启用 7 / 8 · 2 个可更新</span></span>
        </a>
        <a class="card" href="#" @click.prevent="openSettings('launch')">
          <span class="ico">
            <svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3.2" /><path d="M12 3v2.2M12 18.8V21M3 12h2.2M18.8 12H21M5.6 5.6l1.6 1.6M16.8 16.8l1.6 1.6M18.4 5.6l-1.6 1.6M7.2 16.8l-1.6 1.6" /></svg>
          </span>
          <span><b>启动设置</b><span>内存、隔离、参数</span></span>
        </a>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
// 晨雾 · 首页：卡片式 hero（左文案、右封面）+ 最近存档 + 快捷入口
import { computed, onMounted } from "vue";
import {
  selected, versions, worlds, launching, gameRunning, versionBatch,
  launch, stopGame, loadWorlds, humanTime, humanSize, loaderLabel, go, openSettings,
} from "../../../launcher";

const isNewest = computed(
  () => selected.value && versions.value[0] && selected.value.id === versions.value[0].id,
);

function thumbBg(i: number) {
  return ["#dcdee6", "#c9ccd6", "#d6d9e0"][i % 3];
}
function thumbBg2(i: number) {
  return ["#b9c2cc", "#aab3bf", "#c2c9d2"][i % 3];
}
function thumbBg3(i: number) {
  return ["#9aa5b1", "#8f9aa7", "#a8b2bd"][i % 3];
}

onMounted(() => {
  loadWorlds(versionBatch.value);
});
</script>

<style scoped>
.stage {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 22px 26px 30px;
  background: transparent;
}
.wrap {
  max-width: 1160px;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

/* ── hero 卡片 ── */
.hero {
  display: grid;
  grid-template-columns: 1.12fr 0.88fr;
  gap: 26px;
  align-items: center;
  padding: 26px 28px;
  border-radius: 20px;
  background: rgba(255, 255, 255, 0.86);
  border: 1px solid var(--line);
  box-shadow: 0 20px 44px rgba(24, 39, 75, 0.09);
}
.eyebrow {
  font-size: 12px;
  letter-spacing: 0.16em;
  color: var(--muted);
  text-transform: uppercase;
}
.ver {
  margin-top: 8px;
  font: 600 54px/1.02 var(--mono);
  letter-spacing: -0.02em;
  color: var(--text);
  display: flex;
  align-items: baseline;
  gap: 12px;
}
.badge {
  font: 600 12px/1 var(--font);
  letter-spacing: 0.02em;
  color: #b93a15;
  background: rgba(204, 69, 32, 0.1);
  border-radius: 999px;
  padding: 6px 11px;
  position: relative;
  top: -8px;
}
.meta {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 9px;
  margin-top: 14px;
  font-size: 12px;
  color: var(--text-2);
}
.tag {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 24px;
  padding: 0 10px;
  border-radius: 999px;
  font-size: 12px;
  background: rgba(204, 69, 32, 0.09);
  color: #b93a15;
}
.tag .dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #cc4520;
}
.muted {
  color: var(--muted-2);
}
.note {
  margin-top: 12px;
  font-size: 12px;
  line-height: 1.65;
  color: var(--muted);
  max-width: 46ch;
}
.launchrow {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 20px;
  flex-wrap: wrap;
}
.side {
  display: flex;
  gap: 8px;
}
.shot {
  border-radius: 16px;
  overflow: hidden;
  aspect-ratio: 16 / 10;
  box-shadow: 0 14px 34px rgba(24, 39, 75, 0.16);
}
.cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

/* ── 区块标题 ── */
.sec-head {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 4px;
}
.sec-head h2 {
  font-size: 14px;
  font-weight: 600;
  color: var(--text);
}
.count {
  font: 12px/1 var(--mono);
  color: var(--muted);
  background: rgba(24, 39, 75, 0.05);
  border-radius: 999px;
  padding: 4px 9px;
}
.spacer {
  flex: 1;
}

/* ── 存档卡 ── */
.empty-hint {
  font-size: 12px;
  color: var(--muted);
  background: rgba(255, 255, 255, 0.8);
  border: 1px dashed var(--line);
  border-radius: 14px;
  padding: 18px 20px;
}
.saves {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
}
.save {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid var(--line);
  text-decoration: none;
  color: var(--text);
  box-shadow: 0 8px 20px rgba(24, 39, 75, 0.06);
  transition: transform 0.18s var(--ease), box-shadow 0.18s var(--ease);
}
.save:hover {
  transform: translateY(-2px);
  box-shadow: 0 14px 28px rgba(24, 39, 75, 0.12);
}
.thumb {
  width: 92px;
  height: 60px;
  border-radius: 10px;
  overflow: hidden;
  flex: none;
}
.thumb svg {
  width: 100%;
  height: 100%;
  display: block;
}
.save-text {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.save-text b {
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.save-text span {
  font-size: 12px;
  color: var(--muted);
}

/* ── 快捷卡 ── */
.quick {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
}
.quick .card {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 16px;
  border-radius: 14px;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid var(--line);
  text-decoration: none;
  color: var(--text);
  box-shadow: 0 8px 20px rgba(24, 39, 75, 0.06);
  transition: transform 0.18s var(--ease), box-shadow 0.18s var(--ease);
}
.quick .card:hover {
  transform: translateY(-2px);
  box-shadow: 0 14px 28px rgba(24, 39, 75, 0.12);
}
.ico {
  width: 36px;
  height: 36px;
  border-radius: 11px;
  display: grid;
  place-items: center;
  background: rgba(204, 69, 32, 0.08);
  flex: none;
}
.ico svg {
  width: 19px;
  height: 19px;
  stroke: #cc4520;
  stroke-width: 1.7;
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.quick b {
  display: block;
  font-size: 12px;
  font-weight: 600;
}
.quick .card span span {
  display: block;
  font-size: 12px;
  color: var(--muted);
  margin-top: 2px;
}
</style>
