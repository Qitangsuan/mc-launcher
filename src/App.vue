<script setup lang="ts">
import { onErrorCaptured, ref } from "vue";
import { initLauncher } from "./launcher";
import Shell from "./themes/mono/Shell.vue";

const error = ref("");
onErrorCaptured((err, _instance, info) => {
  // Vue 生产版会将错误位置替换为错误码文档的 URL。
  if (!info.includes("render") && !info.endsWith("#runtime-1")) return;
  error.value = String(err);
  return false;
});
function reload() { location.reload(); }
void initLauncher();
</script>

<template>
  <div v-if="error" class="empty" role="alert" style="max-height:100%; overflow:auto">
    <h1>界面加载失败</h1><p>{{ error }}</p>
    <button class="primary" @click="reload">重新加载</button>
  </div>
  <Shell v-else />
</template>
