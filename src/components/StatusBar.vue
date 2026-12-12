<template>
  <footer class="statusbar">
    <span><span class="sdot"></span>{{ status }}</span>
    <span class="sp"></span>
    <span v-if="selected">{{ loaderLabel(selected.loader) }} · Java {{ selected.javaMajor ?? "?" }}</span>
    <span>{{ gameDir || "%APPDATA%\\.minecraft" }}</span>
  </footer>
</template>

<script setup lang="ts">
import { status, selected, gameDir, loaderLabel } from "../launcher";
</script>
