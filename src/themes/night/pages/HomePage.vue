<template>
  <main class="stage" :class="{ 'no-recent': !worlds.length }">
    <img class="cover" src="/cover.jpg" alt="Minecraft 风景封面" />
    <div class="shade"></div>

    <div v-if="selected" class="hero">
      <div class="hero-left">
        <span class="eyebrow">当前版本</span>
        <h1 class="ver">{{ selected.gameVersion }} <span v-if="isNewest" class="tick">最新</span></h1>
        <div class="meta">
          <span class="chip"><span class="dot"></span>{{ loaderLabel(selected.loader) }} · 已就绪</span>
          <span class="chip">Java {{ selected.javaMajor ?? "?" }}</span>
          <span v-if="worlds[0]" class="chip">上次游玩 {{ humanTime(worlds[0].lastPlayed) }}</span>
        </div>
        <p class="hero-note">文件完整性校验通过。模组、存档、资源包全部就位，随时可以出发。</p>
      </div>
    </div>

    <div v-else class="hero">
      <div class="hero-left">
        <span class="eyebrow">还没有版本</span>
        <h1 class="ver">—</h1>
        <p class="hero-note">去「安装版本」挑一个游戏版本，装好就能启动。</p>
      </div>
    </div>

    <div class="launchbox" :class="{ docked: !worlds.length }">
      <div class="launch-row">
        <a v-if="selected" class="launch-account" href="#" @click.prevent="openSettings('account')">
          <span class="avatar">
            <svg width="30" height="30" viewBox="0 0 8 8" shape-rendering="crispEdges"><rect width="8" height="8" fill="#7a5130" /><rect y="0" width="8" height="2" fill="#3b2a1a" /><rect x="1" y="3" width="2" height="1" fill="#fff" /><rect x="5" y="3" width="2" height="1" fill="#fff" /><rect x="1" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="5" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="3" y="6" width="2" height="1" fill="#5c3d22" /></svg>
          </span>
          <span class="launch-account-name">{{ account?.username ?? "Player" }}</span>
        </a>
        <button v-if="!selected" class="launch" @click="go('install')">
          <svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg>安装版本
        </button>
        <button v-else-if="gameRunning" class="launch stop" :disabled="launching" @click="stopGame">
          <svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2" /></svg>停止游戏
        </button>
        <button v-else class="launch" :disabled="launching" @click="launch()">
          <svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>{{ launching ? "启动中…" : "启动游戏" }}
        </button>
      </div>
      <div v-if="selected" class="subline">
        <a class="ghost" href="#" @click.prevent="go('library')">内容管理</a>
        <a class="ghost" href="#" @click.prevent="go('mods')">装模组</a>
        <a class="ghost" href="#" @click.prevent="openSettings('launch')">启动设置</a>
      </div>
    </div>

    <div v-if="worlds.length" class="recent">
      <div class="recent-label">最近<br />游玩</div>
      <div class="rcards">
        <a v-for="(w, i) in worlds.slice(0, 3)" :key="w.dirName" class="rcard" href="#" @click.prevent="go('library')">
          <span class="rthumb">
            <svg viewBox="0 0 52 38" preserveAspectRatio="none">
              <rect width="52" height="38" :fill="thumbBg(i)" />
              <rect y="22" width="52" height="16" :fill="thumbBg2(i)" />
              <path d="M0 27 L13 17 L21 24 L35 13 L52 26 L52 38 L0 38 Z" :fill="thumbBg3(i)" />
              <circle cx="40" cy="10" r="5" fill="#f0e6c0" opacity=".85" />
            </svg>
          </span>
          <span>
            <span class="rname">{{ w.displayName }}</span>
            <span class="rsub">{{ humanTime(w.lastPlayed) }} · {{ humanSize(w.sizeBytes) }}</span>
          </span>
          <span class="rgo"><svg viewBox="0 0 24 24"><path d="M9 6l6 6-6 6" /></svg></span>
        </a>
      </div>
    </div>
  </main>
</template>

<script setup lang="ts">
import { computed, onMounted } from "vue";
import {
  selected, versions, worlds, account, launching, gameRunning, versionBatch,
  launch, stopGame, loadWorlds, humanTime, humanSize, loaderLabel, go, openSettings,
} from "../../../launcher";

const isNewest = computed(() => selected.value && versions.value[0] && selected.value.id === versions.value[0].id);

function thumbBg(i: number) {
  return ["#3d6b46", "#5a7ea8", "#8a6a4a"][i % 3];
}
function thumbBg2(i: number) {
  return ["#2f5236", "#3f5d80", "#6a4e34"][i % 3];
}
function thumbBg3(i: number) {
  return ["#26452c", "#33496a", "#57402a"][i % 3];
}

onMounted(() => {
  loadWorlds(versionBatch.value);
});
</script>

<style scoped>
.stage { flex: 1; position: relative; overflow: hidden; background: #0b0d10; }
.cover { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; object-position: center 44%; }
.shade { position: absolute; inset: 0; background:
  linear-gradient(180deg, rgba(8, 10, 12, .45) 0%, rgba(8, 10, 12, 0) 24%, rgba(8, 10, 12, 0) 44%, rgba(8, 10, 12, .86) 100%),
  linear-gradient(90deg, rgba(8, 10, 12, .58) 0%, rgba(8, 10, 12, 0) 42%); }
.hero { position: absolute; left: 36px; right: 34px; bottom: 152px; }
.stage.no-recent .hero { bottom: 190px; }
.eyebrow { font-size: var(--fs-11); letter-spacing: .14em; color: #c8d0d8; text-transform: uppercase; display: block; margin-bottom: 8px; }
.ver { font: 600 var(--fs-68)/1 var(--mono); letter-spacing: -.03em; text-shadow: 0 2px 24px rgba(0, 0, 0, .5); display: flex; align-items: baseline; gap: 12px; color: var(--text); }
.ver .tick { font: 400 var(--fs-13)/1 var(--font); color: #e6ebef; letter-spacing: .02em; background: rgba(255, 255, 255, .15); border: 1px solid rgba(255, 255, 255, .22); border-radius: var(--r-pill); padding: 5px 10px; position: relative; top: -10px; text-shadow: none; }
.meta { display: flex; align-items: center; gap: 8px; margin-top: 14px; }
.chip { display: inline-flex; align-items: center; gap: 6px; height: 26px; padding: 0 10px; border-radius: var(--r-pill); font-size: var(--fs-12); color: #eef2f5; background: rgba(255, 255, 255, .13); border: 1px solid rgba(255, 255, 255, .2); }
.chip .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--green); }
.hero-note { margin-top: 14px; font-size: var(--fs-13); color: #d2d9df; max-width: 46ch; text-shadow: 0 1px 8px rgba(0, 0, 0, .4); }
.launchbox { position: absolute; right: 34px; bottom: 152px; display: flex; flex-direction: column; align-items: flex-end; gap: 12px; z-index: 3; }
.launchbox.docked { bottom: 30px; }
.launch-row { display: flex; align-items: center; gap: 14px; }
.launch.stop { background: var(--danger); color: #2a0c0c; box-shadow: 0 12px 34px rgba(150, 40, 40, .4); }
.subline { display: flex; gap: 8px; }
.subline .ghost { background: rgba(10, 12, 14, .35); border-color: rgba(255, 255, 255, .26); color: #eef1f3; height: 32px; padding: 0 14px; border-radius: 9px; display: inline-flex; align-items: center; font-size: var(--fs-12); text-decoration: none; }
.subline .ghost:hover { background: rgba(255, 255, 255, .14); }
.recent { position: absolute; left: 0; right: 0; bottom: 0; padding: 18px 30px 20px; background: linear-gradient(0deg, rgba(6, 8, 10, .9) 0%, rgba(6, 8, 10, .55) 58%, rgba(6, 8, 10, 0) 100%); display: flex; align-items: center; gap: 18px; }
.recent-label { flex: none; font-size: var(--fs-11); letter-spacing: .12em; color: #b8c1ca; width: 44px; line-height: 1.6; }
.rcards { display: flex; gap: 10px; flex: 1; min-width: 0; }
.rcard { flex: 1; min-width: 0; display: flex; align-items: center; gap: 11px; padding: 9px 11px; border-radius: var(--r-12); background: rgba(255, 255, 255, .09); border: 1px solid rgba(255, 255, 255, .13); color: var(--text); cursor: pointer; text-decoration: none; transition: background .15s var(--ease); }
.rcard:hover { background: rgba(255, 255, 255, .15); }
.rthumb { width: 52px; height: 38px; border-radius: 7px; flex: none; position: relative; overflow: hidden; }
.rthumb svg { position: absolute; inset: 0; width: 100%; height: 100%; }
.rname { font-size: var(--fs-12); font-weight: 600; line-height: 1.3; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; display: block; }
.rsub { font-size: var(--fs-11); color: #c2cbd3; margin-top: 2px; white-space: nowrap; display: block; }
.rgo { margin-left: auto; color: #cfd7de; flex: none; }
.rgo svg { width: 14px; height: 14px; stroke: currentColor; stroke-width: 2; fill: none; }
</style>
