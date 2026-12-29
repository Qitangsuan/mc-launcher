<script setup lang="ts">
import { watch } from "vue";
import {
  account, gameRunning, go, humanSize, humanTime, installingId, launch, launching, loading,
  loadWorlds, loaderLabel, migrationRunning, openSettings, selected, stopGame, versionBatch, versions, worlds,
} from "../../launcher";
import Icon from "./Icon.vue";
// 加载器安装完成可能直接替换选中 ID；首页只展示当前实例的存档。
watch(() => selected.value?.id, id => {
  if (id) void loadWorlds(versionBatch.value);
}, { immediate: true });
</script>

<template>
  <div class="page stack">
    <div class="spread">
      <h1>启动游戏</h1>
      <button class="flat" @click="openSettings('launch')"><Icon name="settings" :size="16" />启动设置</button>
    </div>
    <section class="hero">
      <div class="eyebrow">MINECRAFT <i /> JAVA EDITION</div>
      <template v-if="selected">
        <h2>{{ selected.gameVersion }}</h2>
        <div class="actions specs">
          <span>{{ loaderLabel(selected.loader) }}</span><span>Java {{ selected.javaMajor ?? '自动' }}</span>
          <span v-if="worlds[0]">上次游玩：{{ humanTime(worlds[0].lastPlayed) }}</span>
        </div>
      </template>
      <template v-else>
        <h2 class="welcome">{{ loading ? '正在查找版本…' : versions.length ? '选择游戏版本' : '开始你的旅程' }}</h2>
        <p v-if="!loading">{{ versions.length ? '从版本库中选择要启动的版本。' : '先安装一个游戏版本，或选择已有的游戏目录。' }}</p>
      </template>
      <div class="actions controls">
        <button v-if="gameRunning" :disabled="launching" @click="stopGame"><Icon name="stop" />停止游戏</button>
        <button v-else-if="!selected" :disabled="loading" @click="go(versions.length ? 'versions' : 'install')"><Icon name="add" />{{ versions.length ? '选择版本' : '安装版本' }}</button>
        <button v-else :disabled="launching || migrationRunning || !!installingId" @click="launch()">
          <Icon name="play" />{{ launching ? '启动中…' : migrationRunning ? '迁移中…' : installingId ? '安装中…' : '启动游戏' }}
        </button>
        <button v-if="!selected" class="secondary" @click="openSettings('dir')">选择游戏目录</button>
        <button v-else-if="!account && !gameRunning" class="secondary" @click="openSettings('account')">需先登录微软账号<Icon name="right" :size="14" /></button>
        <button v-else class="secondary" @click="go('versions')">切换版本<Icon name="down" :size="14" /></button>
      </div>
    </section>
    <div class="quick">
      <button class="card" @click="go('versions')"><Icon name="layers" />版本库<span class="muted">{{ versions.length }}</span><Icon name="upRight" :size="16" class="end" /></button>
      <button class="card" @click="go('mods')"><Icon name="mods" />管理模组<Icon name="upRight" :size="16" class="end" /></button>
      <button class="card" @click="go('servers')"><Icon name="server" />服务器<Icon name="upRight" :size="16" class="end" /></button>
    </div>
    <template v-if="selected">
      <div class="spread"><h2>最近游玩</h2><button class="link muted" @click="go('library')">全部存档<Icon name="right" :size="14" /></button></div>
      <div v-if="worlds.length" class="quick recent">
        <button class="card" v-for="(world, i) in worlds.slice(0, 3)" :key="world.dirName" @click="go('library')">
          <span class="thumb" :style="{ backgroundPosition: `${55 + 22 * i}% center` }" />
          <span class="grow"><strong class="clip" :title="world.displayName">{{ world.displayName }}</strong><small>{{ humanTime(world.lastPlayed) }} · {{ humanSize(world.sizeBytes) }}</small></span>
        </button>
      </div>
      <p v-else class="muted recent">还没有存档。在游戏里创建世界，或到「世界存档」导入 ZIP。</p>
    </template>
    <div v-else-if="!loading" class="card row">
      <span class="mark"><Icon name="user" /></span>
      <div class="grow"><strong>{{ account?.username || '登录微软账号' }}</strong><small>{{ account ? '已登录' : '启动游戏需要拥有 Minecraft: Java Edition 的微软账号。' }}</small></div>
      <button @click="openSettings('account')">{{ account ? '管理账号' : '前往登录' }}<Icon name="right" :size="14" /></button>
    </div>
  </div>
</template>

<style scoped>
.hero {
  background: linear-gradient(90deg, #0e0e0efc, #121212eb 23%, #151515b0 43%, transparent 72%), url('./ridge.svg') center right / cover, #222;
  border-radius: 21px; box-shadow: 0 12px 30px #0001; color: white;
  display: flex; flex-direction: column; justify-content: center; align-items: flex-start;
  padding: clamp(24px, 4.3vw, 74px); min-height: clamp(245px, 43vh, 530px);
}
.eyebrow { display: flex; align-items: center; gap: 11px; font-size: 11px; color: #ddd; letter-spacing: .21em; font-weight: 600; }
.eyebrow i { width: 4px; height: 4px; background: #aaa; border-radius: 50%; }
.hero h2 { font-size: clamp(56px, 6.3vw, 110px); letter-spacing: -.055em; line-height: 1.05; margin: 12px 0 17px; max-width: 70%; }
.hero .welcome { font-size: clamp(34px, 3.5vw, 62px); margin: 24px 0 16px; letter-spacing: -.035em; }
.hero p, .specs { color: #eee; font-size: 14px; text-shadow: 0 1px 4px #0007; }
.specs span + span::before { content: '·'; padding-right: 8px; color: #aaa; }
.controls { margin-top: clamp(26px, 5vh, 60px); gap: 12px; }
.controls button { min-height: 48px; padding-inline: 27px; border-radius: 12px; font-size: 15px; color: #111; font-weight: 600; border-color: transparent; }
.controls button:focus-visible { outline-color: white; }
.controls .secondary { color: white; background: #15151566; border-color: #ffffff50; padding-inline: 17px; font-size: 13px; font-weight: 500; }
.controls .secondary:hover:enabled { background: #444; border-color: #fff9; }
.quick { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 14px; }
.quick button { justify-content: flex-start; gap: 12px; padding: clamp(14px, 1.7vw, 24px); font-size: 14px; font-weight: 600; text-align: left; }
.quick button:hover { transform: translateY(-2px); background: white; box-shadow: 0 6px 18px #00000008; }
.quick .end, .quick small { color: var(--muted); font-weight: 400; }
.quick small { white-space: normal; }
.recent { margin-top: -6px; }
.recent button { padding: 13px; }
.thumb { width: 58px; height: 50px; border-radius: 9px; background: url('./ridge.svg') center / cover; flex: none; }
@media(max-width: 1050px), (max-height: 690px) {
  .hero { padding: 26px 32px; }
  .hero h2 { font-size: 52px; }
  .hero .welcome { font-size: 36px; }
  .controls button { min-height: 42px; padding-inline: 17px; }
  .quick { gap: 10px; }
  .quick button { padding: 12px; }
  .thumb { width: 42px; height: 42px; }
}
@media(max-height: 640px) {
  .page { padding-block: 14px; gap: 12px; }
  .hero { min-height: 228px; padding-block: 20px; }
  .controls { margin-top: 22px; }
}
</style>
