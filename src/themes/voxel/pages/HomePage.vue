<template>
  <main class="stage">
    <div class="home">
      <div class="cover card">
        <img class="cover-img" src="/cover-pixel.png" alt="像素化的 Minecraft 风景封面" />
        <div class="shade"></div>
        <svg class="px cloud" viewBox="0 0 24 8" width="132" height="44" aria-hidden="true">
          <rect x="4" y="2" width="12" height="4" fill="#fff" />
          <rect x="2" y="4" width="18" height="2" fill="#fff" />
          <rect x="8" y="1" width="6" height="1" fill="#fff" />
        </svg>
        <svg class="px cloud c2" viewBox="0 0 24 8" width="108" height="36" aria-hidden="true">
          <rect x="4" y="2" width="12" height="4" fill="#fff" />
          <rect x="2" y="4" width="18" height="2" fill="#fff" />
          <rect x="8" y="1" width="6" height="1" fill="#fff" />
        </svg>
        <div class="ver">
          <span class="eyebrow">当前版本</span>
          <span class="num">{{ selected?.gameVersion ?? "—" }}</span>
          <span v-if="isNewest" class="tag tick">最新</span>
        </div>
      </div>

      <div class="facts">
        <div class="fact card">
          <span class="k">加载器</span>
          <span class="v"><i class="dot"></i>{{ selected ? loaderLabel(selected.loader) + " · 已就绪" : "未安装" }}</span>
        </div>
        <div class="fact card">
          <span class="k">运行环境</span>
          <span class="v">{{ selected ? "Java " + (selected.javaMajor ?? "?") : "—" }}</span>
        </div>
        <div class="fact card">
          <span class="k">上次游玩</span>
          <span class="v">{{ worlds[0] ? humanTime(worlds[0].lastPlayed) : "还没有记录" }}</span>
        </div>
      </div>

      <button v-if="!selected" class="launch" @click="go('install')">
        <svg class="px ico" viewBox="0 0 14 14" aria-hidden="true">
          <rect x="6" y="1" width="2" height="8" fill="#fff" />
          <rect x="3" y="6" width="8" height="2" fill="#fff" />
          <rect x="2" y="10" width="10" height="2" fill="#fff" />
        </svg>
        <span class="label">安装版本</span>
      </button>
      <button v-else-if="gameRunning" class="launch stop" :disabled="launching" @click="stopGame">
        <svg class="px ico" viewBox="0 0 14 14" aria-hidden="true">
          <rect x="3" y="3" width="8" height="8" fill="#fff" />
        </svg>
        <span class="label">停止游戏</span>
      </button>
      <button v-else class="launch" :disabled="launching" @click="launch()">
        <svg class="px ico" viewBox="0 0 14 14" aria-hidden="true">
          <rect x="3" y="1" width="2" height="12" fill="#fff" />
          <rect x="5" y="2" width="2" height="10" fill="#fff" />
          <rect x="7" y="3" width="2" height="8" fill="#fff" />
          <rect x="9" y="4" width="2" height="6" fill="#fff" />
          <rect x="11" y="6" width="1" height="2" fill="#fff" />
        </svg>
        <span class="label">{{ launching ? "启动中…" : "启动游戏" }}</span>
        <span v-if="selected" class="launch-sub">{{ selected.gameVersion }} · {{ loaderLabel(selected.loader) }}</span>
      </button>

      <div class="side-links">
        <a class="ghost" href="#" @click.prevent="go('library')">内容管理</a>
        <a class="ghost" href="#" @click.prevent="go('mods')">装模组</a>
        <a class="ghost" href="#" @click.prevent="openSettings('launch')">启动设置</a>
      </div>

      <template v-if="worlds.length">
        <div class="sec-head"><h2>最近存档</h2><span class="count">{{ worlds.length }} 个</span></div>
        <div class="saves">
          <a
            v-for="(w, i) in worlds.slice(0, 3)"
            :key="w.dirName"
            class="save card"
            href="#"
            @click.prevent="go('library')"
          >
            <span class="sthumb">
              <svg viewBox="0 0 92 60" preserveAspectRatio="none" aria-hidden="true">
                <rect width="92" height="60" :fill="thumbBg(i)" />
                <rect width="92" height="16" :fill="thumbSky(i)" />
                <path d="M0 40 L24 24 L42 36 L62 20 L92 38 V60 H0 Z" :fill="thumbBg2(i)" />
                <path d="M0 47 L32 37 L58 47 L92 41 V60 H0 Z" :fill="thumbBg3(i)" />
              </svg>
            </span>
            <span class="sbody">
              <b>{{ w.displayName }}</b>
              <span>{{ humanTime(w.lastPlayed) }} · {{ humanSize(w.sizeBytes) }}</span>
            </span>
          </a>
        </div>
      </template>
      <p v-else class="empty-block">还没有存档。启动一次游戏后，这里会列出最近玩过的世界。</p>

      <div class="notice card">
        <span class="tag">公告</span>
        <span>启动器正在重构界面，功能逐步搬回来。</span>
        <span class="when">刚刚</span>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
// 方块纪元 · 首页：像素封面 + 三项状态卡 + 大启动按钮 + 最近存档
import { computed, onMounted } from "vue";
import {
  selected, versions, worlds, launching, gameRunning, versionBatch,
  launch, stopGame, loadWorlds, humanTime, humanSize, loaderLabel, go, openSettings,
} from "../../../launcher";

const isNewest = computed(
  () => selected.value && versions.value[0] && selected.value.id === versions.value[0].id,
);

function thumbSky(i: number) {
  return ["#8EC5E8", "#232838", "#D5E2EC"][i % 3];
}
function thumbBg(i: number) {
  return ["#6FA35A", "#5A3826", "#98A0A8"][i % 3];
}
function thumbBg2(i: number) {
  return ["#4C8440", "#3B2418", "#7B838C"][i % 3];
}
function thumbBg3(i: number) {
  return ["#356B2D", "#2A1A10", "#68707A"][i % 3];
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
  padding: 16px;
}
.home {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 980px;
}

/* ── 封面卡 ── */
.cover {
  position: relative;
  height: 260px;
  overflow: hidden;
  padding: 0;
}
.cover-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  image-rendering: pixelated;
  display: block;
}
.shade {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(10, 14, 8, 0) 40%, rgba(10, 14, 8, 0.82) 100%);
}
.cloud {
  position: absolute;
  top: 26px;
  left: 34px;
  opacity: 0.92;
  image-rendering: pixelated;
}
.cloud.c2 {
  top: 84px;
  left: auto;
  right: 60px;
  opacity: 0.72;
}
.ver {
  position: absolute;
  left: 20px;
  bottom: 16px;
  display: flex;
  align-items: baseline;
  gap: 10px;
}
.eyebrow {
  font-size: 11px;
  letter-spacing: 0.14em;
  color: rgba(255, 255, 255, 0.8);
  text-transform: uppercase;
}
.num {
  font: 700 44px/1 var(--mono);
  color: #fff;
  text-shadow: 3px 3px 0 rgba(10, 14, 8, 0.6);
}
.tag {
  display: inline-flex;
  align-items: center;
  height: 22px;
  padding: 0 9px;
  font-size: 11px;
  font-weight: 700;
  background: #fff;
  color: #3a5f2d;
  border: 2px solid #141a10;
}
.tag.tick {
  align-self: center;
}

/* ── 状态卡 ── */
.facts {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}
.fact {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 11px 13px;
}
.fact .k {
  font-size: 11px;
  color: var(--muted);
}
.fact .v {
  font-size: 13px;
  font-weight: 700;
  color: var(--text);
  display: flex;
  align-items: center;
  gap: 6px;
}
.fact .dot {
  width: 7px;
  height: 7px;
  background: var(--green);
  display: inline-block;
}

/* ── 启动按钮 ── */
.launch {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  height: 54px;
  padding: 0 20px;
  font-family: var(--font);
  font-size: 16px;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: #fff;
  background: var(--green);
  border: 2px solid #141a10;
  box-shadow: 4px 4px 0 #141a10;
  cursor: pointer;
  transition: transform 0.1s var(--ease), box-shadow 0.1s var(--ease);
}
.launch:hover {
  background: var(--green-dark);
}
.launch:active {
  transform: translate(3px, 3px);
  box-shadow: 1px 1px 0 #141a10;
}
.launch:disabled {
  opacity: 0.6;
  cursor: default;
}
.launch.stop {
  background: #a8312a;
}
.launch .ico {
  width: 18px;
  height: 18px;
  image-rendering: pixelated;
  flex: none;
}
.launch-sub {
  font-size: 11px;
  font-weight: 400;
  letter-spacing: 0.02em;
  color: #ffffff;
  margin-left: auto;
}
.side-links {
  display: flex;
  gap: 8px;
}

/* ── 区块 ── */
.sec-head {
  display: flex;
  align-items: baseline;
  gap: 10px;
  margin-top: 4px;
}
.sec-head h2 {
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: var(--text);
}
.count {
  font: 11px/1 var(--mono);
  color: var(--text);
  background: #fff;
  border: 2px solid var(--line);
  padding: 3px 7px;
}
.saves {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}
.save {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px;
  text-decoration: none;
  color: var(--text);
}
.save:hover {
  background: var(--panel-3);
}
.sthumb {
  width: 82px;
  height: 54px;
  flex: none;
  border: 2px solid var(--line);
  overflow: hidden;
}
.sthumb svg {
  width: 100%;
  height: 100%;
  display: block;
  image-rendering: pixelated;
}
.sbody {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.sbody b {
  font-size: 13px;
  font-weight: 700;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.sbody span {
  font-size: 11px;
  color: var(--muted);
}
.empty-block {
  background: var(--panel);
  border: 2px dashed var(--line);
  padding: 16px;
  font-size: 13px;
  color: var(--muted);
}
.notice {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 11px 13px;
  font-size: 12px;
  color: var(--text-2);
  background: var(--panel-2);
}
.notice .tag {
  background: var(--green);
  color: #fff;
  border-color: #141a10;
}
.notice .when {
  margin-left: auto;
  color: var(--muted);
}
</style>
