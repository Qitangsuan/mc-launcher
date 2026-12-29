<script setup lang="ts">
import { computed } from "vue";
import { version } from "../../../package.json";
import {
  config, configDirty, go, migrationRunning, saveConfig, selected, settingsTab, showLogs,
} from "../../launcher";
import { useAction } from "./actions";
import Accounts from "./Accounts.vue";
import Directory from "./Directory.vue";
import Icon from "./Icon.vue";

const tabs = { account: "账号", dir: "游戏目录", launch: "启动设置", download: "下载", about: "关于" } as const;
const { busy, run } = useAction();
function memory(key: "minMemoryMb" | "maxMemoryMb", e: Event) {
  const value = (e.target as HTMLInputElement).valueAsNumber;
  config.value[key] = Number.isNaN(value) ? null : value;
}
const invalid = computed(() => {
  const { minMemoryMb: min, maxMemoryMb: max, downloadConcurrency: count } = config.value;
  if (min !== null && (!Number.isInteger(min) || min < 256)) return "最小内存需为不低于 256 MB 的整数。";
  if (max !== null && (!Number.isInteger(max) || max < 512)) return "最大内存需为不低于 512 MB 的整数。";
  if (min !== null && max !== null && min > max) return "最小内存不能大于最大内存。";
  if (!Number.isInteger(count) || count < 1 || count > 16) return "并发下载数需为 1–16 之间的整数。";
  return "";
});
</script>

<template>
  <div class="page stack">
    <div class="spread">
      <h1>设置</h1>
      <div class="segments" aria-label="设置分类">
        <button v-for="(label, key) in tabs" :key="key" :aria-pressed="settingsTab === key" @click="settingsTab = key">{{ label }}</button>
      </div>
    </div>
    <Accounts v-if="settingsTab === 'account'" />
    <Directory v-else-if="settingsTab === 'dir'" />
    <div v-else-if="settingsTab === 'about'" class="stack">
      <div class="card">
        <div class="row"><h2>Norite</h2><span class="tag">v{{ version }}</span><span class="muted end">MIT 许可</span></div>
        <div class="row"><div class="grow"><strong>Norite · 独立开发的 Minecraft: Java Edition 启动器</strong><small>基于 Rust、Tauri 和 Vue 构建。非 Minecraft 官方产品，未经 Mojang 或 Microsoft 批准，与其无关联。</small></div><button @click="go('home')">回到启动页</button></div>
        <div class="row"><div class="grow"><strong>游戏日志</strong><small>保存在游戏工作目录的 logs 文件夹中，文件名包含版本和进程号。</small></div><button @click="showLogs = true">查看日志</button></div>
      </div>
    </div>
    <form v-else class="stack" @submit.prevent="run('保存', saveConfig)">
      <div v-if="settingsTab === 'launch'" class="card">
        <label class="row check"><span class="grow"><strong>版本隔离</strong><small>为每个版本单独保存模组、存档和配置。关闭后共用根目录。</small></span><input type="checkbox" v-model="config.isolateVersions" /></label>
        <div class="row">
          <div class="grow"><strong>Java 运行环境</strong><small>按游戏版本自动选择，缺少合适的运行环境时自动下载。实际路径见启动日志。</small></div>
          <span class="tag">{{ selected?.javaMajor ? `需要 Java ${selected.javaMajor}` : '自动选择' }}</span>
        </div>
        <div class="row">
          <div class="grow"><strong>内存分配</strong><small>留空使用 Java 默认值。</small></div>
          <div class="actions">
            <label>最小 MB<input type="number" min="256" placeholder="自动" :value="config.minMemoryMb" @input="memory('minMemoryMb', $event)" /></label>
            <label>最大 MB<input type="number" min="512" placeholder="自动" :value="config.maxMemoryMb" @input="memory('maxMemoryMb', $event)" /></label>
          </div>
        </div>
        <label class="row"><span class="grow"><strong>JVM 参数</strong><small>多个参数用空格分隔。</small></span><input v-model="config.jvmArgs" spellcheck="false" placeholder="-XX:+UseG1GC" /></label>
        <label class="row"><span class="grow"><strong>游戏参数</strong></span><input v-model="config.gameArgs" spellcheck="false" placeholder="--fullscreen" /></label>
      </div>
      <div v-else class="card">
        <div class="row">
          <div class="grow"><strong>下载源</strong><small>保存后，从下次下载开始生效。</small></div>
          <div class="segments">
            <button type="button" :aria-pressed="config.downloadSource === 'mirror'" @click="config.downloadSource = 'mirror'">镜像</button>
            <button type="button" :aria-pressed="config.downloadSource === 'official'" @click="config.downloadSource = 'official'">官方</button>
          </div>
        </div>
        <label class="row"><span class="grow"><strong>并发下载数</strong><small>同时下载 1–16 个文件，默认为 8。网络不稳定时可适当调低。</small></span><input type="number" min="1" max="16" required v-model.number="config.downloadConcurrency" /></label>
        <div class="row"><div class="grow"><strong>自动校验</strong><small>使用 SHA-1 核对文件，下载失败时最多重试 3 次。</small></div><span class="tag">已开启</span></div>
      </div>
      <div class="line"><span class="muted grow">{{ invalid || (configDirty ? '有未保存的修改' : '设置已保存') }}</span><button class="primary" :disabled="!!busy || !!invalid || !configDirty || migrationRunning"><Icon name="check" />{{ busy ? '保存中…' : '保存设置' }}</button></div>
    </form>
  </div>
</template>

<style scoped>
.page { max-width: 1120px; }
label.row input:not([type]) { width: min(53%, 460px); }
input[type=number] { width: 110px; }
.actions label { display: grid; font-size: 12px; gap: 4px; color: var(--muted); }
.actions input { font-size: 14px; color: var(--ink); }
</style>
