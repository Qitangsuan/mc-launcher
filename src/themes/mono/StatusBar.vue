<script setup lang="ts">
import { computed, ref, watch } from "vue";
import {
  autoLogs, cancelInstall, cancellableVersion, cancelling, gameDir, installingId, loaderLabel,
  logs, migrationRunning, migrationTask, openSettings, pct, progress, selected, showLogs, status, toggleLogs,
} from "../../launcher";
import Icon from "./Icon.vue";

const follow = ref(true);
const output = ref<HTMLElement>();
// 日志缓冲区满 400 行后长度不再变化，继续跟随最后一条记录。
watch([output, follow, () => logs.value.length, () => logs.value.at(-1)], () => {
  if (follow.value && output.value) output.value.scrollTop = output.value.scrollHeight;
}, { flush: "post" });
const label = computed(() => progress.value ? `${progress.value.stage} · ${progress.value.done} / ${progress.value.total}` : status.value);
</script>

<template>
  <section v-if="showLogs" class="console" aria-label="运行日志" @keydown.esc="toggleLogs">
    <div class="line">
      <strong>运行日志 · {{ logs.length }}</strong>
      <label class="check end"><input type="checkbox" v-model="autoLogs" />启动时打开</label>
      <label class="check"><input type="checkbox" v-model="follow" />自动滚动</label>
      <button class="compact" @click="logs = []">清空</button>
      <button class="icon" title="关闭日志" @click="toggleLogs"><Icon name="close" /></button>
    </div>
    <div class="output" ref="output" tabindex="0">
      <div v-if="!logs.length">暂无日志</div>
      <div v-for="(entry, index) in logs" :key="index">{{ entry }}</div>
    </div>
  </section>
  <footer class="line">
    <button class="flat compact" :aria-pressed="showLogs" @click="toggleLogs"><Icon name="log" :size="16" />日志</button>
    <span class="clip" :title="label">{{ label }}</span>
    <template v-if="progress && progress.total > 0"><progress max="100" :value="pct" aria-label="下载进度" />{{ pct }}%</template>
    <button v-if="cancellableVersion" class="compact" :disabled="cancelling" @click="cancelInstall">{{ cancelling ? '取消中…' : '取消下载' }}</button>
    <button v-if="migrationRunning" class="compact" @click="openSettings('dir')">迁移 {{ migrationTask?.percent }}%</button>
    <span class="grow" />
    <span v-if="selected && !installingId && !progress" class="clip">{{ loaderLabel(selected.loader) }} · Java {{ selected.javaMajor ?? '自动' }}</span>
    <button v-if="gameDir" class="link path" :title="gameDir" @click="openSettings('dir')"><Icon name="folder" :size="15" /><span class="clip">{{ gameDir }}</span></button>
  </footer>
</template>

<style scoped>
footer { flex: none; height: var(--footer); border-top: 1px solid var(--line); padding: 0 var(--gutter) 0 calc(var(--gutter) - 10px); font-size: 12px; color: #606060; background: #fff9; }
button[aria-pressed=true] { color: var(--ink); background: #e9e9e9; }
footer .path { font-size: 12px; max-width: 33%; flex-shrink: 1; }
progress { width: 10%; flex: none; }
.console { height: var(--logs); flex: none; background: #191919; color: #efefef; display: flex; flex-direction: column; font-size: 13px; }
.console .line { padding: 7px var(--gutter); border-bottom: 1px solid #383838; gap: 16px; }
.console button { background: #2c2c2c; border-color: #454545; }
.console button:hover { background: #444; }
.output { padding: 10px var(--gutter); overflow: auto; white-space: pre-wrap; font: 13px/1.7 var(--mono); color: #ddd; outline-offset: -3px; }
</style>
