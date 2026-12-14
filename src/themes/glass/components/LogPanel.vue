<template>
  <div class="logpanel">
    <div class="log-head">
      <span class="log-title">运行日志</span>
      <span class="log-count">{{ logs.length }} 行</span>
      <button class="ghost" @click="clearLogs">清空</button>
      <button class="ghost" @click="showLogs = false">关闭</button>
    </div>
    <div ref="logEl" class="log-body">
      <div v-for="(line, i) in logs" :key="i" class="log-line">{{ line }}</div>
      <div v-if="!logs.length" class="log-empty">还没有日志</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { nextTick, ref, watch } from "vue";
import { logs, showLogs } from "../../../launcher";

const logEl = ref<HTMLElement | null>(null);
watch(
  () => logs.value.length,
  async () => {
    await nextTick();
    if (logEl.value) logEl.value.scrollTop = logEl.value.scrollHeight;
  }
);
function clearLogs() {
  logs.value = [];
}
</script>

<style scoped>
.logpanel { position: fixed; left: 0; right: 0; bottom: 30px; height: 240px; background: #0b0d10; border-top: 1px solid var(--line); z-index: 40; display: flex; flex-direction: column; }
.log-head { height: 38px; flex: none; display: flex; align-items: center; gap: 10px; padding: 0 16px; border-bottom: 1px solid var(--line-soft); }
.log-title { font-size: var(--fs-12); font-weight: 600; }
.log-count { font-size: var(--fs-11); color: var(--muted); }
.log-head .ghost { margin-left: auto; height: 26px; padding: 0 10px; font-size: var(--fs-11); }
.log-head .ghost + .ghost { margin-left: 0; }
.log-body { flex: 1; overflow-y: auto; padding: 8px 16px; font: 11px/1.6 var(--mono); }
.log-line { color: #9fb0a5; white-space: pre-wrap; word-break: break-all; }
.log-empty { color: var(--muted-2); }
</style>
