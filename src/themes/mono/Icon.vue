<script setup lang="ts">
const paths = {
  home: 'M3 10l9-7 9 7v10H15v-7H9v7H3z',
  layers: 'M2 7l10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5',
  install: 'M12 2v13m-5-5 5 5 5-5M3 15v5h18v-5',
  mods: 'M9 4H4v6a3 3 0 1 1 0 5v5h6a3 3 0 1 1 5 0h5v-6a3 3 0 1 0 0-5V4h-6a2.5 2.5 0 1 0-5 0z',
  worlds: 'M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0M2 12h20M12 2c-6 5-6 15 0 20 6-5 6-15 0-20',
  settings: 'M3 7h4m6 0h8M3 17h9m6 0h3M7 7a3 3 0 1 0 6 0 3 3 0 1 0-6 0m5 10a3 3 0 1 0 6 0 3 3 0 1 0-6 0',
  server: 'M3 4h18v6H3zM3 14h18v6H3zM7 7h1m-1 10h1',
  image: 'M3 4h18v16H3zM3 17l6-6 4 4 2-2 6 6M14 9a1 1 0 1 0 2 0 1 1 0 1 0-2 0',
  user: 'M8 8a4 4 0 1 0 8 0 4 4 0 1 0-8 0M4 21a8 6 0 0 1 16 0',
  panel: 'M3 4h18v16H3zM9 4v16',
  play: 'M6 4v16l14-8z', stop: 'M5 5h14v14H5z',
  folder: 'M2 6a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z',
  log: 'M4 6l6 6-6 6m8 0h8',
  search: 'M3 10.5a7.5 7.5 0 1 0 15 0 7.5 7.5 0 1 0-15 0M16 16l5 5',
  upRight: 'M6 18 18 6M6 6h12v12', right: 'M9 5l7 7-7 7', down: 'M6 9l6 6 6-6',
  close: 'M5 5l14 14M19 5 5 19', minimize: 'M4 12h16', maximize: 'M5 5h14v14H5z',
  check: 'M4 12l5 5L20 6', add: 'M12 4v16M4 12h16',
  trash: 'M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7',
  refresh: 'M20 10a8 8 0 1 0-1 7M20 4v6h-6', copy: 'M8 8h13v13H8zM4 16H3V3h13v1',
  mountain: 'M2 19 9 6l4 7 3-5 6 11zM6 12l3 1 2-2',
};
defineProps<{ name: keyof typeof paths; size?: number }>();
</script>

<template>
  <svg aria-hidden="true" viewBox="0 0 24 24" :width="size ?? 18" :height="size ?? 18" fill="none"
    stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" style="flex:none">
    <path :d="paths[name]" />
  </svg>
</template>
