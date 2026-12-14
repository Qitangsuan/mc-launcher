<template>
  <footer class="statusbar">
    <span><span class="sdot"></span>{{ status }}</span>
    <button v-if="migrationRunning" class="ghost mig" @click="openSettings('dir')">{{ migrationLabel }}</button>
    <button v-if="cancellableVersion" class="ghost cancel" :disabled="cancelling" @click="cancelInstall">
      {{ cancelling ? "取消中…" : "取消下载" }}
    </button>
    <button class="ghost log" :class="{ on: showLogs }" title="运行日志" @click="toggleLogs">日志</button>
    <span class="sp"></span>
    <span v-if="selected">{{ loaderLabel(selected.loader) }} · Java {{ selected.javaMajor ?? "?" }}</span>
    <span class="dir" :title="gameDir">{{ gameDir || "%APPDATA%\\.minecraft" }}</span>
  </footer>
</template>

<script setup lang="ts">
import { computed } from "vue";
import {
  status, selected, gameDir, loaderLabel, cancellableVersion, cancelling, cancelInstall,
  migrationTask, openSettings, showLogs, toggleLogs,
} from "../../../launcher";

const migrationRunning = computed(
  () => !!migrationTask.value && (migrationTask.value.phase === "copying" || migrationTask.value.phase === "verifying"),
);
const migrationLabel = computed(() => {
  const task = migrationTask.value;
  return task ? "迁移 " + task.percent + "%" : "";
});
</script>

<style scoped>
.cancel { height: 24px; flex: none; color: var(--danger); padding: 0 10px; }
.cancel:disabled { cursor: wait; }
.mig { height: 24px; flex: none; padding: 0 10px; }
.log { height: 24px; flex: none; padding: 0 10px; color: var(--text-2); }
.log:hover { color: var(--text); }
.log.on { color: var(--text); border-color: #3a424d; }
.dir { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
