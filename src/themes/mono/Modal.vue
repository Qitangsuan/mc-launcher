<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { toast } from "../../launcher";
const props = defineProps<{ title: string; locked?: boolean }>();
const emit = defineEmits<{ close: [] }>();
const dialog = ref<HTMLDialogElement>();
onMounted(() => dialog.value?.showModal());
onBeforeUnmount(() => dialog.value?.close());
function close() {
  if (props.locked) return;
  dialog.value?.close();
  emit("close");
}
</script>

<template>
  <dialog ref="dialog" :aria-label="title" @cancel.prevent="close" @click.self="close">
    <div class="stack pad">
      <header class="line">
        <h2 class="grow">{{ title }}</h2>
        <button class="icon flat" aria-label="关闭" :disabled="locked" @click="close">✕</button>
      </header>
      <slot />
      <p v-if="toast" class="note" role="status">{{ toast }}</p>
    </div>
  </dialog>
</template>

<style scoped>
dialog { width: min(580px, 88vw); max-height: 84vh; border: none; padding: 0; border-radius: 18px; color: var(--ink); box-shadow: 0 22px 70px #0003; }
dialog::backdrop { background: #1118; }
.pad { padding: 24px; }
</style>
