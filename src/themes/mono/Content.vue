<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  backupWorld, configSaved, copySharedWorld, copyWorld, deleteResourcePack, deleteWorld, go,
  humanSize, humanTime, importResourcePack, importWorld, loadResourcePacks, loadSharedWorlds,
  loadWorlds, migrationRunning, openResourcePacksDir, openSavesDir, page, resourcePacks, selected,
  selectedId, sharedWorlds, versionBatch, versions, worlds, type WorldInfo,
} from "../../launcher";
import { confirmAction, useAction } from "./actions";
import Icon from "./Icon.vue";
import Modal from "./Modal.vue";

const packs = computed(() => page.value === "resourcepacks");
const isolated = computed(() => configSaved.value.isolateVersions);
const others = computed(() => versions.value.filter(v => v.id !== selectedId.value));
const source = ref<WorldInfo>();
const target = ref("");
const { busy, run } = useAction();
const locked = computed(() => !!busy.value || migrationRunning.value);
function refresh() {
  if (!selected.value) return;
  void run("读取", async () => {
    if (packs.value) await loadResourcePacks(versionBatch.value);
    else await Promise.all([loadWorlds(versionBatch.value), loadSharedWorlds()]);
  });
}
function remove(name: string) {
  const batch = versionBatch.value;
  const kind = packs.value ? "资源包" : "存档";
  void run("删除", async () => {
    if (!await confirmAction("删除" + kind, `确定删除${kind}「${name}」？此操作无法撤销。`)) return;
    if (batch !== versionBatch.value) return;
    if (packs.value) await deleteResourcePack(name);
    else await deleteWorld(name);
  });
}
function copy() {
  void run("复制", async () => {
    if (source.value && await copyWorld(source.value.dirName, target.value)) source.value = undefined;
  });
}
onMounted(refresh);
</script>

<template>
  <div class="page stack">
    <div class="spread">
      <h1>{{ packs ? '资源包' : '世界存档' }}</h1>
      <div v-if="selected" class="actions">
        <button class="icon flat" title="刷新" :disabled="!!busy" @click="refresh"><Icon name="refresh" /></button>
        <button @click="packs ? openResourcePacksDir() : openSavesDir()"><Icon name="folder" />打开目录</button>
        <button class="primary" :disabled="locked" @click="run('导入', packs ? importResourcePack : importWorld)"><Icon name="add" />导入 ZIP</button>
      </div>
    </div>
    <div v-if="!selected" class="card empty">请先选择一个游戏版本。<button @click="go('versions')">前往版本库</button></div>
    <template v-else>
      <div class="spread muted">
        <span>{{ isolated ? '当前版本' : '共享目录' }} · {{ packs ? resourcePacks.length : worlds.length }} 个</span>
        <span v-if="busy" role="status">正在{{ busy }}…</span>
        <span v-else-if="packs">在游戏「选项 → 资源包」中启用或调整顺序。</span>
        <span v-else>切换游戏版本前，建议先备份存档。</span>
      </div>
      <div v-if="busy === '读取'" class="card empty">正在读取目录…</div>
      <div v-else-if="packs" class="card">
        <div v-if="!resourcePacks.length" class="empty">暂无资源包，请导入 ZIP 文件。</div>
        <div v-for="pack in resourcePacks" :key="pack.fileName" class="row">
          <span class="mark"><Icon name="image" /></span>
          <div class="grow"><strong>{{ pack.displayName }}</strong><small>{{ pack.fileName }} · {{ humanSize(pack.sizeBytes) }}</small></div>
          <button class="icon flat delete" :title="'删除 ' + pack.displayName" :disabled="locked" @click="remove(pack.fileName)"><Icon name="trash" /></button>
        </div>
      </div>
      <template v-else>
        <div class="card">
          <div v-if="!worlds.length" class="empty"><Icon name="worlds" :size="32" />在游戏中创建一个世界，或导入已有存档。</div>
          <div v-for="world in worlds" :key="world.dirName" class="row">
            <span class="mark"><Icon name="mountain" :size="22" /></span>
            <div class="grow"><strong>{{ world.displayName }}</strong><small>{{ world.dirName }} · {{ humanTime(world.lastPlayed) }} · {{ humanSize(world.sizeBytes) }}</small></div>
            <button :disabled="locked" @click="run('备份', () => backupWorld(world.dirName))">备份 ZIP</button>
            <button :disabled="locked || (!isolated && !others.length)" @click="source = world; target = others[0]?.id ?? ''">复制到…</button>
            <button class="icon flat delete" :title="'删除 ' + world.displayName" :disabled="locked" @click="remove(world.dirName)"><Icon name="trash" /></button>
          </div>
        </div>
        <template v-if="isolated">
          <h2>共享目录存档</h2>
          <div class="card">
            <div class="row muted" v-if="!sharedWorlds.length">共享目录中没有存档。</div>
            <div v-for="world in sharedWorlds" :key="world.dirName" class="row">
              <div class="grow"><strong>{{ world.displayName }}</strong><small>{{ world.dirName }} · {{ humanTime(world.lastPlayed) }} · {{ humanSize(world.sizeBytes) }}</small></div>
              <button :disabled="locked" @click="run('复制', () => copySharedWorld(world.dirName))">复制到当前版本</button>
            </div>
          </div>
        </template>
      </template>
    </template>
    <Modal v-if="source" title="复制存档" :locked="!!busy" @close="source = undefined">
      <p>将「{{ source.displayName }}」复制到以下目录，原存档会保留。</p>
      <select v-model="target" aria-label="复制目标" :disabled="locked">
        <option v-for="v in others" :key="v.id" :value="v.id">{{ v.id }}</option>
        <option v-if="isolated" value="">共享目录</option>
      </select>
      <div class="actions"><button class="end" :disabled="!!busy" @click="source = undefined">取消</button><button class="primary" :disabled="locked" @click="copy">{{ busy ? '复制中…' : '确认复制' }}</button></div>
    </Modal>
  </div>
</template>
