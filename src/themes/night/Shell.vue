<template>
  <div class="shell" :class="{ collapsed: railCollapsed }">
    <TopBar />
    <div class="main">
      <Rail v-if="page === 'home' || page === 'library'" />
      <HomePage v-if="page === 'home'" />
      <LibraryPage v-else-if="page === 'library'" />
      <ResourcePacksPage v-else-if="page === 'resourcepacks'" />
      <InstallPage v-else-if="page === 'install'" />
      <ModsPage v-else-if="page === 'mods'" />
      <SettingsPage v-else-if="page === 'settings'" />
    </div>
    <StatusBar />
    <LogPanel v-if="showLogs" />
    <transition name="toast">
      <div v-if="toast" class="toast">{{ toast }}</div>
    </transition>
  </div>
</template>

<script setup lang="ts">
// night 主题外壳（深空营地）：近黑底、琥珀主色、左侧 264px 版本库、沉浸封面
// 结构沿用 0.1.x 的 App.vue，逻辑全部来自 launcher.ts
import { page, railCollapsed, showLogs, toast } from "../../launcher";
import TopBar from "./components/TopBar.vue";
import Rail from "./components/Rail.vue";
import StatusBar from "./components/StatusBar.vue";
import LogPanel from "./components/LogPanel.vue";
import HomePage from "./pages/HomePage.vue";
import LibraryPage from "./pages/LibraryPage.vue";
import ResourcePacksPage from "./pages/ResourcePacksPage.vue";
import InstallPage from "./pages/InstallPage.vue";
import ModsPage from "./pages/ModsPage.vue";
import SettingsPage from "./pages/SettingsPage.vue";
</script>

<style scoped>
.toast {
  position: fixed;
  left: 50%;
  bottom: 52px;
  transform: translateX(-50%);
  background: var(--panel-3);
  border: 1px solid var(--line);
  color: var(--text);
  font-size: 13px;
  padding: 9px 18px;
  border-radius: 10px;
  z-index: 80;
  box-shadow: 0 12px 30px rgba(0, 0, 0, 0.4);
  pointer-events: none;
}
.toast-enter-active,
.toast-leave-active {
  transition: opacity 0.18s ease, transform 0.18s ease;
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translate(-50%, 6px);
}
</style>
