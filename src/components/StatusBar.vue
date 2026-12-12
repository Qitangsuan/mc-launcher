<template>
  <footer class="statusbar">
    <span><span class="sdot"></span>{{ status }}</span>
    <button v-if="cancellableVersion" class="ghost cancel" :disabled="cancelling" @click="cancelInstall">
      {{ cancelling ? "取消中…" : "取消下载" }}
    </button>
    <span class="sp"></span>
    <span v-if="selected">{{ loaderLabel(selected.loader) }} · Java {{ selected.javaMajor ?? "?" }}</span>
    <span class="dir" :title="gameDir">{{ gameDir || "%APPDATA%\\.minecraft" }}</span>
  </footer>
</template>

<script setup lang="ts">
import { status, selected, gameDir, loaderLabel, cancellableVersion, cancelling, cancelInstall } from "../launcher";
</script>

<style scoped>
.cancel { height: 24px; flex: none; color: var(--danger); padding: 0 10px; }
.cancel:disabled { cursor: wait; }
.dir { min-width: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
</style>
