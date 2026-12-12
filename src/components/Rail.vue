<template>
  <aside class="rail">
    <div class="rail-head">
      <span class="rail-title">版本库</span>
      <span class="rail-count">{{ versions.length }}</span>
      <a class="iconbtn" href="#" title="安装新版本" @click.prevent="go('install')"><svg viewBox="0 0 24 24"><path d="M12 5v14M5 12h14" /></svg></a>
    </div>
    <div class="rail-list">
      <a
        v-for="v in versions"
        :key="v.id"
        class="vitem"
        :class="{ sel: v.id === selectedId }"
        href="#"
        @click.prevent="selectVersion(v.id)"
      >
        <span class="vcube">
          <svg width="24" height="26" viewBox="0 0 32 34">
            <polygon points="16,2 30,10 16,18 2,10" :fill="cubeColors(v.loader).top" />
            <polygon points="2,10 16,18 16,32 2,24" :fill="cubeColors(v.loader).left" />
            <polygon points="30,10 16,18 16,32 30,24" :fill="cubeColors(v.loader).right" />
          </svg>
        </span>
        <span>
          <span class="vname">{{ v.id }}</span>
          <span class="vsub">{{ loaderLabel(v.loader) }} · Java {{ v.javaMajor ?? "?" }}</span>
        </span>
      </a>
      <div v-if="!versions.length" class="rail-empty">还没有版本<br />点 + 安装</div>
    </div>
    <a class="rail-foot" href="#" @click.prevent="openSettings('account')">
      <span class="avatar">
        <svg width="30" height="30" viewBox="0 0 8 8" shape-rendering="crispEdges"><rect width="8" height="8" fill="#7a5130" /><rect y="0" width="8" height="2" fill="#3b2a1a" /><rect x="1" y="3" width="2" height="1" fill="#fff" /><rect x="5" y="3" width="2" height="1" fill="#fff" /><rect x="1" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="5" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="3" y="6" width="2" height="1" fill="#5c3d22" /></svg>
      </span>
      <div class="who">{{ account?.username ?? "未登录" }}<small>{{ account ? "离线账号 · 点击切换" : "点击添加账号" }}</small></div>
    </a>
  </aside>
</template>

<script setup lang="ts">
import { versions, selectedId, account, go, openSettings, cubeColors, loaderLabel, loadMods } from "../launcher";

async function selectVersion(id: string) {
  selectedId.value = id;
  await loadMods();
}
</script>

<style scoped>
.rail-empty { padding: 18px 12px; font-size: 12px; color: var(--muted); line-height: 1.7; }
</style>
