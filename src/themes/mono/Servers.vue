<script setup lang="ts">
import { onMounted, ref } from "vue";
import { account, go, gameRunning, installingId, isTauri, launch, launching, migrationRunning, openSettings, pushLog, selected, showToast } from "../../launcher";
import { confirmAction } from "./actions";
import Icon from "./Icon.vue";

interface Server { name: string; address: string }
const list = ref<Server[]>([]);
const name = ref("");
const address = ref("");
const busy = ref(false);
const loaded = ref(false);
const error = ref("");
// 写入成功后以命令返回的列表为准，出错保留原列表和表单。
async function request(command: "list_servers" | "add_server" | "remove_server", args?: Record<string, string>) {
  if (!isTauri || busy.value) return false;
  busy.value = true;
  error.value = "";
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    list.value = await invoke<Server[]>(command, args);
    loaded.value = true;
    return true;
  } catch (e) {
    error.value = String(e);
    pushLog("服务器列表：" + error.value);
    return false;
  } finally { busy.value = false; }
}
async function add() {
  if (!name.value.trim() || !address.value.trim() || !loaded.value) return;
  if (await request("add_server", { name: name.value.trim(), address: address.value.trim() })) {
    name.value = address.value = "";
    showToast("已添加服务器");
  }
}
async function remove(server: Server) {
  if (await confirmAction("删除服务器", `从列表移除「${server.name}」？\n${server.address}`, "移除") &&
      await request("remove_server", { address: server.address })) showToast("已移除服务器");
}
onMounted(() => request("list_servers"));
</script>

<template>
  <div class="page stack">
    <div class="spread"><h1>服务器</h1><button :disabled="busy || !isTauri" @click="request('list_servers')"><Icon name="refresh" />刷新</button></div>
    <div v-if="!isTauri" class="card empty">请在桌面应用中管理服务器。</div>
    <template v-else>
      <form class="card pad" @submit.prevent="add">
        <label>名称<input v-model="name" required maxlength="64" placeholder="例如：生存服" :disabled="busy || !loaded" /></label>
        <label>地址<input v-model="address" required maxlength="261" placeholder="play.example.org:25565" spellcheck="false" :disabled="busy || !loaded" /></label>
        <button class="primary" :disabled="busy || !loaded || !name.trim() || !address.trim()"><Icon name="add" />添加服务器</button>
      </form>
      <p v-if="error" class="error" role="alert">{{ error }}</p>
      <div v-if="!loaded && busy" class="empty">正在读取服务器列表…</div>
      <template v-if="loaded">
        <div class="spread">
          <h2>已保存 · {{ list.length }}</h2>
          <button v-if="!account" class="link" @click="openSettings('account')">需先登录微软账号<Icon name="right" /></button>
          <button v-else-if="!selected" class="link" @click="go('versions')">请先选择游戏版本<Icon name="right" /></button>
          <span v-else-if="gameRunning" class="muted">请先退出正在运行的游戏。</span>
        </div>
        <div class="card">
          <div v-if="!list.length" class="empty">填写名称和地址即可添加服务器，默认端口为 25565。</div>
          <div class="row" v-for="server in list" :key="server.address">
            <span class="mark"><Icon name="server" /></span>
            <div class="grow"><strong>{{ server.name }}</strong><small class="code">{{ server.address }}</small></div>
            <button :disabled="busy || !selected || launching || migrationRunning || !!installingId || gameRunning" @click="launch(server.address)"><Icon name="play" :size="15" />启动进服</button>
            <button class="icon flat delete" :title="'移除 ' + server.name" :disabled="busy" @click="remove(server)"><Icon name="trash" /></button>
          </div>
        </div>
      </template>
    </template>
  </div>
</template>

<style scoped>
form { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr) auto; align-items: end; gap: 12px; }
label { display: grid; gap: 7px; }
form button { min-height: 40px; }
</style>
