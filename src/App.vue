<template>
  <component :is="shell" :key="theme" />
</template>

<script setup lang="ts">
// 主题调度：按 theme 挂载对应外壳，换主题整壳重挂，互不残留
// 2026-12-14：三套 Shell 改成 defineAsyncComponent 按需加载（各自独立 chunk），
// 主包不再带另外两套；加载中与加载失败都显式画出来，避免静默白屏。
import { computed, defineAsyncComponent, h, onMounted, type Component } from "vue";
import { theme, applyTheme } from "./theme";
import { initLauncher } from "./launcher";

// 加载中占位：与主题同色的底 + 一条来回滑的细进度条
function ShellLoading() {
  return h("div", { class: "shell-loading" }, [h("i", { class: "shell-loading-bar" })]);
}

// 加载失败：错误原文 + 重新加载。之前异步化白屏就是因为失败被静默吞掉、没人看见。
function ShellError(props: { error?: Error }) {
  const msg = props.error?.message || String(props.error || "未知错误");
  return h("div", { class: "shell-error" }, [
    h("p", { class: "shell-error-title" }, "界面加载失败"),
    h("pre", { class: "shell-error-msg" }, msg),
    h("button", {
      class: "shell-error-btn",
      onClick: () => location.reload(),
    }, "重新加载"),
  ]);
}

function lazyShell(loader: () => Promise<Component>) {
  return defineAsyncComponent({
    loader,
    loadingComponent: ShellLoading,
    errorComponent: ShellError,
    delay: 150,
    timeout: 15000,
  });
}

const SHELLS = {
  night: lazyShell(() => import("./themes/night/Shell.vue")),
  glass: lazyShell(() => import("./themes/glass/Shell.vue")),
  voxel: lazyShell(() => import("./themes/voxel/Shell.vue")),
};

const shell = computed(() => SHELLS[theme.value]);

// 数据加载不依赖 DOM，提前到 setup 执行，不等外壳挂载完
void initLauncher();

onMounted(() => {
  applyTheme(theme.value);
});
</script>

<style scoped>
.shell-loading {
  position: fixed;
  inset: 0;
  display: grid;
  place-items: center;
  background: var(--bg, #0b0d10);
}
.shell-loading-bar {
  display: block;
  width: 120px;
  height: 3px;
  border-radius: 2px;
  background: var(--panel-3, #22272e);
  overflow: hidden;
  position: relative;
}
.shell-loading-bar::after {
  content: "";
  position: absolute;
  inset: 0;
  width: 40%;
  background: var(--accent, #d8b46a);
  animation: shell-slide 0.9s ease-in-out infinite;
}
@keyframes shell-slide {
  from { transform: translateX(-100%); }
  to { transform: translateX(350%); }
}
.shell-error {
  position: fixed;
  inset: 0;
  padding: 40px;
  background: var(--bg, #0b0d10);
  color: var(--text, #e6e6e6);
  font: 13px/1.6 system-ui, "Segoe UI", sans-serif;
}
.shell-error-title {
  margin: 0 0 12px;
  font-size: 16px;
}
.shell-error-msg {
  margin: 0;
  padding: 12px 14px;
  border-radius: 8px;
  background: var(--panel-2, #161a1f);
  border: 1px solid var(--line, #2a3038);
  white-space: pre-wrap;
  word-break: break-word;
}
.shell-error-btn {
  margin-top: 16px;
  padding: 8px 18px;
  border-radius: 8px;
  border: 1px solid var(--line, #2a3038);
  background: var(--panel-3, #22272e);
  color: inherit;
  font: inherit;
  cursor: pointer;
}
.shell-error-btn:hover {
  background: var(--panel-4, #2b323a);
}
</style>
