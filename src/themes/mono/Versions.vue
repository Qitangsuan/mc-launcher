<script setup lang="ts">
import { computed, ref } from "vue";
import {
  versions, selectedId, loading, loadVersions, selectVersion, confirmDeleteVersion, loaderLabel,
  go, launching, gameRunning, migrationRunning, installingId, openSettings, status,
} from "../../launcher";
import Icon from "./Icon.vue";
const query = ref("");
const list = computed(() => versions.value.filter(v =>
  `${v.id} ${v.gameVersion} ${loaderLabel(v.loader)}`.toLowerCase().includes(query.value.trim().toLowerCase()),
));
</script>

<template>
  <div class="page stack">
    <div class="spread">
      <h1>版本库</h1>
      <div class="actions">
        <button @click="openSettings('dir')"><Icon name="folder" />游戏目录</button>
        <button class="primary" @click="go('install')"><Icon name="add" />安装版本</button>
      </div>
    </div>
    <div class="spread">
      <label class="search"><Icon name="search" /><input type="search" v-model="query" aria-label="查找本地版本" placeholder="搜索版本或加载器" /></label>
      <div class="line muted">共 {{ versions.length }} 个版本<button class="icon flat" title="重新扫描" :disabled="loading" @click="loadVersions"><Icon name="refresh" /></button></div>
    </div>
    <div class="card">
      <div v-if="loading" class="empty">正在扫描游戏目录…</div>
      <div v-else-if="!list.length" class="empty">
        <h2>{{ status === '扫描失败' ? '扫描失败，请查看日志' : versions.length ? '没有匹配的版本' : '还没有安装游戏版本' }}</h2>
        <button v-if="versions.length" @click="query = ''">清除筛选</button>
        <button v-else @click="go('install')">浏览可安装版本</button>
      </div>
      <div v-for="v in loading ? [] : list" :key="v.id" class="row">
        <span class="mark" :class="{ active: v.id === selectedId }"><Icon :name="v.id === selectedId ? 'check' : 'layers'" /></span>
        <div class="grow">
          <button class="link" @click="selectVersion(v.id)"><strong>{{ v.id }}</strong></button>
          <small>{{ v.gameVersion }} · {{ loaderLabel(v.loader) }} · Java {{ v.javaMajor ?? '自动' }}</small>
        </div>
        <span v-if="v.id === selectedId" class="tag">当前版本</span>
        <button @click="selectVersion(v.id); go('home')">{{ v.id === selectedId ? '回到启动页' : '选用' }}<Icon name="right" :size="14" /></button>
        <button class="icon flat delete" :title="'删除版本 ' + v.id" :disabled="launching || gameRunning || migrationRunning || !!installingId" @click="confirmDeleteVersion(v.id)"><Icon name="trash" /></button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.active { background: var(--ink); color: white; }
</style>
