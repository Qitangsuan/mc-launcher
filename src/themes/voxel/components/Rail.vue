<template>
  <nav class="nav" aria-label="主导航">
    <a
      v-for="n in navs"
      :key="n.key"
      class="nav-item"
      :class="{ on: page === n.key }"
      href="#"
      :title="n.label"
      @click.prevent="n.key === 'settings' ? openSettings('account') : go(n.key)"
    >
      <span class="nav-icon">
        <svg class="px" viewBox="0 0 16 16" width="26" height="26" aria-hidden="true" v-html="n.svg"></svg>
      </span>
      <span class="nav-label">{{ n.label }}</span>
    </a>
  </nav>
</template>

<script setup lang="ts">
// 方块纪元 · 左侧 96 像素物品栏导航（像素图标 + 单字标签）
import { page, go, openSettings } from "../../../launcher";

const navs = [
  {
    key: "home" as const,
    label: "开始",
    svg: '<rect x="2" y="2" width="12" height="5" fill="#4E9A2C"/><rect x="2" y="7" width="12" height="7" fill="#8A5A36"/><rect x="6" y="9" width="4" height="5" fill="#1A2117"/><rect x="2" y="2" width="12" height="1" fill="#6DB844"/>',
  },
  {
    key: "library" as const,
    label: "内容",
    svg: '<rect x="2" y="3" width="12" height="3" fill="#C98F4E"/><rect x="2" y="6" width="12" height="7" fill="#A8703A"/><rect x="7" y="7" width="2" height="3" fill="#F4D58A"/><rect x="2" y="3" width="12" height="1" fill="#E0AC6C"/>',
  },
  {
    key: "mods" as const,
    label: "模组",
    svg: '<rect x="2" y="2" width="5" height="5" fill="#4E9A2C"/><rect x="9" y="2" width="5" height="5" fill="#12798C"/><rect x="2" y="9" width="5" height="5" fill="#C98F4E"/><rect x="9" y="9" width="5" height="5" fill="#B2362A"/>',
  },
  {
    key: "install" as const,
    label: "安装",
    svg: '<rect x="7" y="2" width="2" height="7" fill="currentColor"/><rect x="4" y="7" width="8" height="2" fill="currentColor"/><rect x="6" y="9" width="4" height="2" fill="currentColor"/><rect x="2" y="12" width="12" height="2" fill="currentColor"/>',
  },
  {
    key: "settings" as const,
    label: "设置",
    svg: '<rect x="6" y="1" width="4" height="3" fill="currentColor"/><rect x="6" y="12" width="4" height="3" fill="currentColor"/><rect x="1" y="6" width="3" height="4" fill="currentColor"/><rect x="12" y="6" width="3" height="4" fill="currentColor"/><rect x="3" y="3" width="10" height="10" fill="currentColor"/><rect x="6" y="6" width="4" height="4" fill="#E7EBE0"/>',
  },
];
</script>

<style scoped>
.nav {
  width: 96px;
  flex: none;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 10px 8px;
  background: var(--panel-2);
  border-right: 2px solid var(--line);
}
.nav-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 9px 4px 7px;
  color: var(--muted);
  text-decoration: none;
  border: 2px solid transparent;
  background: transparent;
  cursor: pointer;
  transition: background 0.14s var(--ease), color 0.14s var(--ease);
}
.nav-item:hover {
  background: var(--panel-3);
  border-color: var(--line);
  color: var(--text);
}
.nav-item.on {
  background: #fff;
  border-color: var(--line);
  box-shadow: 2px 2px 0 var(--line);
  color: var(--text);
}
.nav-icon {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
}
.nav-icon svg {
  display: block;
  image-rendering: pixelated;
}
.nav-label {
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.04em;
}
</style>
