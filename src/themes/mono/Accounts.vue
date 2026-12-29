<script setup lang="ts">
import { computed } from "vue";
import {
  account, accountStore, launching, loginMicrosoft, msLogin, removeAccount, showToast, switchAccount,
} from "../../launcher";
import { confirmAction, useAction } from "./actions";
import Icon from "./Icon.vue";

const { busy, run } = useAction();
const locked = computed(() => msLogin.value.busy || !!busy.value || launching.value);
async function copyCode() {
  try {
    await navigator.clipboard.writeText(msLogin.value.userCode);
    showToast("授权码已复制");
  } catch { showToast("请选择授权码，按 Ctrl+C 复制"); }
}
function remove(index: number) {
  void run("移除", async () => {
    const user = accountStore.value.accounts[index];
    if (await confirmAction("移除账号", `从本机移除「${user.username}」？再次使用时需要重新授权，不会删除游戏存档。`, "移除")) {
      if (user === accountStore.value.accounts[index]) await removeAccount(index);
    }
  });
}
</script>

<template>
  <section class="stack">
    <div class="card pad stack">
      <div class="row">
        <span class="mark"><Icon name="user" :size="24" /></span>
        <div class="grow">
          <div class="line"><h2>微软账号</h2><span class="tag" v-if="account?.kind === 'microsoft'">已登录</span></div>
          <small>请使用拥有 Minecraft: Java Edition 的微软账号，在浏览器中完成授权。</small>
        </div>
        <button class="primary" :disabled="locked" @click="loginMicrosoft">{{ msLogin.busy ? '等待授权…' : '登录微软账号' }}<Icon name="upRight" :size="16" /></button>
      </div>
      <div class="note stack" v-if="msLogin.busy && msLogin.userCode">
        <div>如果浏览器没有自动打开，请访问 <code>{{ msLogin.verificationUri }}</code></div>
        <div class="actions"><code class="device">{{ msLogin.userCode }}</code><button @click="copyCode"><Icon name="copy" :size="16" />复制授权码</button></div>
        <p>只在微软授权页面输入此代码，不要分享给他人。</p>
      </div>
      <p v-if="msLogin.message" role="status" class="note message">{{ msLogin.message }}</p>
    </div>
    <h2>本机账号 · {{ accountStore.accounts.length }}</h2>
    <div class="card">
      <div v-if="!accountStore.accounts.length" class="empty">登录成功后，可以在这里切换或移除账号。</div>
      <div v-for="(user, index) in accountStore.accounts" :key="user.uuid" class="row">
        <span class="mark">{{ user.username.slice(0, 1).toUpperCase() }}</span>
        <strong class="grow">{{ user.username }}</strong>
        <span v-if="accountStore.current === index" class="tag">当前账号</span>
        <button v-else :disabled="locked" @click="run('切换', () => switchAccount(index))">切换</button>
        <button class="flat delete" :disabled="locked" @click="remove(index)">移除</button>
      </div>
    </div>
  </section>
</template>

<style scoped>
.pad .row { padding: 0; }
.pad .mark { width: 46px; height: 46px; border-radius: 50%; }
.message { white-space: pre-wrap; overflow-wrap: anywhere; font-size: 14px; line-height: 1.85; }
code { user-select: all; font-size: 15px; }
.device { font-size: 28px; font-weight: 600; letter-spacing: .12em; }
</style>
