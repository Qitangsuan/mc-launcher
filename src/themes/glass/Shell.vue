<template>
  <div class="shell">
    <TopBar />
    <div class="main">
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
// 晨雾外壳：导航全部在顶栏，没有左侧版本库栏
import { page, showLogs, toast } from "../../launcher";
import TopBar from "./components/TopBar.vue";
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
  background: #fff;
  border: 1px solid var(--line);
  color: var(--text);
  font-size: 12px;
  padding: 9px 18px;
  border-radius: 12px;
  z-index: 80;
  box-shadow: 0 16px 36px rgba(24, 39, 75, 0.16);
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
