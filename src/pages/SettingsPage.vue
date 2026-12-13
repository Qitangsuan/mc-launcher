<template>
  <div class="set-wrap">
    <nav class="set-nav">
      <span class="set-nav-title">设置</span>
      <a v-for="t in tabs" :key="t.value" class="set-nav-item" :class="{ on: settingsTab === t.value }" href="#" @click.prevent="settingsTab = t.value">{{ t.label }}</a>
    </nav>

    <div class="set-body">
      <section v-if="settingsTab === 'account'" class="set-sec">
        <h2>账号</h2>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">离线用户名</span>
              <span class="desc">不登录也能玩，UUID 由用户名逐字节生成（与 Java nameUUIDFromBytes 一致）</span>
            </div>
            <div class="inline">
              <input class="textinput" v-model="nameInput" placeholder="玩家名" />
              <button class="ghost" @click="doLoginOffline">离线登录</button>
            </div>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">微软正版账号</span>
              <span class="desc">代码已完成（Device Code → Xbox Live → XSTS → Minecraft Token），需自备 Azure client_id；个人账号注册应用受限</span>
            </div>
            <button class="ghost" disabled>暂不可用</button>
          </div>
        </div>
        <p class="set-note">账号保存在 %APPDATA%\mc-launcher\accounts.json，不上传任何服务器。</p>
      </section>

      <section v-if="settingsTab === 'account'" class="set-sec">
        <h2>皮肤</h2>
        <div class="skin-panel">
          <div class="skin-avatar">
            <svg width="64" height="64" viewBox="0 0 8 8" shape-rendering="crispEdges"><rect width="8" height="8" fill="#7a5130" /><rect y="0" width="8" height="2" fill="#3b2a1a" /><rect x="1" y="3" width="2" height="1" fill="#fff" /><rect x="5" y="3" width="2" height="1" fill="#fff" /><rect x="1" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="5" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="3" y="6" width="2" height="1" fill="#5c3d22" /></svg>
          </div>
          <div class="skin-body">
            <span class="skin-title">{{ account?.username ?? "Player" }} 的皮肤</span>
            <span class="skin-desc">离线账号没有 Mojang 官方皮肤。换皮肤要走皮肤站（LittleSkin、Blessing Skin 之类）配合 authlib-injector（项目已支持），或者安装 CustomSkinLoader 模组用本地皮肤文件。</span>
            <div class="skin-actions">
              <button class="ghost" disabled>更换皮肤</button>
              <button class="ghost" disabled>皮肤站设置</button>
            </div>
          </div>
        </div>
        <p class="set-note">这一步还没接后端，按钮先禁用。</p>
      </section>

      <section v-if="settingsTab === 'dir'" class="set-sec">
        <h2>游戏目录</h2>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">游戏目录 <span v-if="!gameDirIsDefault" class="tag-inline">自定义</span></span>
              <span class="desc">版本、存档、模组都放在这里；换目录不会移动已有文件</span>
            </div>
            <div class="btnrow">
              <span class="path">{{ gameDir || "%APPDATA%\\.minecraft" }}</span>
              <button class="ghost" :disabled="switchingDir" @click="changeDir">{{ switchingDir ? "切换中…" : "更换" }}</button>
              <button v-if="!gameDirIsDefault" class="ghost" :disabled="switchingDir" @click="resetDir">恢复默认</button>
            </div>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">打开游戏目录</span>
              <span class="desc">当前实际生效的根目录</span>
            </div>
            <button class="ghost" @click="openGameDir">打开</button>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">打开 mods 文件夹</span>
              <span class="desc">当前选中版本的模组目录</span>
            </div>
            <button class="ghost" @click="openModsDir">打开</button>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">打开存档文件夹</span>
              <span class="desc">saves 目录，所有版本共用或按版本隔离</span>
            </div>
            <button class="ghost" @click="openSavesDir">打开</button>
          </div>
        </div>
      </section>

      <section v-if="settingsTab === 'launch'" class="set-sec">
        <h2>启动设置</h2>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">版本隔离</span>
              <span class="desc">开启后 mods、存档、配置各版本独立（HMCL 默认行为）；关闭则共用根目录</span>
            </div>
            <label class="sw"><input type="checkbox" v-model="config.isolateVersions" /><span></span></label>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">内存</span>
              <span class="desc">留空使用 Java 默认值</span>
            </div>
            <div class="inline">
              <input class="textinput small" type="number" v-model.number="config.minMemoryMb" placeholder="2048" /><span class="unit">最小 MB</span>
              <input class="textinput small" type="number" v-model.number="config.maxMemoryMb" placeholder="4096" /><span class="unit">最大 MB</span>
            </div>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">JVM 参数</span>
              <span class="desc">追加到启动命令，空格分隔</span>
            </div>
            <input class="textinput wide" v-model="config.jvmArgs" placeholder="-XX:+UseG1GC -XX:MaxGCPauseMillis=50" />
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">游戏参数</span>
              <span class="desc">例如 --fullscreen</span>
            </div>
            <input class="textinput wide" v-model="config.gameArgs" placeholder="--fullscreen" />
          </div>
        </div>
        <div class="save-row">
          <span class="save-hint">{{ configDirty ? "有未保存的修改" : "设置已保存" }}</span>
          <button class="launch save-btn" :disabled="!configDirty" @click="saveConfig">保存设置</button>
        </div>
      </section>

      <section v-if="settingsTab === 'download'" class="set-sec">
        <h2>下载</h2>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">下载源</span>
              <span class="desc">镜像更快，官方最稳</span>
            </div>
            <div class="seg">
              <button :class="{ on: config.downloadSource === 'mirror' }" @click="config.downloadSource = 'mirror'">镜像</button>
              <button :class="{ on: config.downloadSource === 'official' }" @click="config.downloadSource = 'official'">官方</button>
            </div>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">下载后自动校验</span>
              <span class="desc">SHA1 校验失败会重试 3 次（500ms / 1s / 2s 退避）</span>
            </div>
            <label class="sw"><input type="checkbox" checked disabled /><span></span></label>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">并发下载数</span>
              <span class="desc">同时下载的文件数（1-16，默认 8；网络差可调低）</span>
            </div>
            <input class="textinput num" type="number" min="1" max="16" v-model.number="config.downloadConcurrency" />
          </div>
        </div>
        <div class="save-row">
          <span class="save-hint">{{ configDirty ? "有未保存的修改" : "设置已保存" }}</span>
          <button class="launch save-btn" :disabled="!configDirty" @click="saveConfig">保存设置</button>
        </div>
        <p class="set-note">下载源与并发数保存在 config.json，保存后下次下载生效。</p>
      </section>

      <section v-if="settingsTab === 'about'" class="set-sec">
        <h2>关于</h2>
        <div class="card">
          <div class="row">
            <div class="about-line"><b>MC Launcher</b><span>0.2.0</span></div>
            <button class="ghost" disabled>检查更新</button>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">启动链路</span>
              <span class="desc">Rust 自研：版本 JSON 解析、inheritsFrom 合并、rules 过滤、SHA1 并发下载、natives 解压、参数拼接</span>
            </div>
            <span class="about-line"><span>MIT 许可</span></span>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">回到启动页</span>
              <span class="desc">查看当前版本并启动游戏</span>
            </div>
            <a class="ghost" href="#" @click.prevent="go('home')">启动页</a>
          </div>
        </div>
        <p class="set-note">游戏日志在游戏工作目录的 logs 下，文件名包含版本和进程号。启动时可在日志面板查看完整路径。</p>
      </section>
    </div>
  </div>
</template>

<script setup lang="ts">
import { settingsTab, config, configDirty, account, nameInput, gameDir, gameDirIsDefault, doLoginOffline, saveConfig, openModsDir, openSavesDir, go, showToast, inspectGameDir, switchGameDir, openGameDir } from "../launcher";

import { ref } from "vue";

const switchingDir = ref(false);

async function changeDir() {
  const { open, ask } = await import("@tauri-apps/plugin-dialog");
  const picked = await open({ directory: true, multiple: false, title: "选择游戏目录" });
  if (!picked || Array.isArray(picked)) return;
  switchingDir.value = true;
  try {
    const info = await inspectGameDir(picked);
    if (!info) return;
    if (!info.readable || !info.writable) {
      showToast(info.readable ? "该目录不可写" : "该目录不存在或不可读");
      return;
    }
    const lines = [
      "切换到：" + info.resolvedPath,
      "识别到 " + info.versionCount + " 个版本",
      ...(info.warnings.length ? ["警告：", ...info.warnings] : []),
      "",
      "不会自动移动或删除已有文件。",
    ];
    const ok = await ask(lines.join("\n"), {
      title: "切换游戏目录",
      kind: "warning",
      okLabel: "切换",
      cancelLabel: "取消",
    });
    if (!ok) return;
    await switchGameDir(picked);
  } finally {
    switchingDir.value = false;
  }
}

async function resetDir() {
  const { ask } = await import("@tauri-apps/plugin-dialog");
  const ok = await ask("恢复使用默认目录？当前自定义目录中的文件不会被删除。", {
    title: "恢复默认目录",
    okLabel: "恢复",
    cancelLabel: "取消",
  });
  if (!ok) return;
  switchingDir.value = true;
  try {
    await switchGameDir(null);
  } finally {
    switchingDir.value = false;
  }
}

const tabs: { label: string; value: typeof settingsTab.value }[] = [
  { label: "账号", value: "account" },
  { label: "游戏目录", value: "dir" },
  { label: "启动设置", value: "launch" },
  { label: "下载", value: "download" },
  { label: "关于", value: "about" },
];
</script>

<style scoped>
.set-wrap { flex: 1; display: flex; min-height: 0; }
.skin-panel { display: flex; gap: 18px; background: var(--panel); border: 1px solid var(--line); border-radius: var(--r-14); padding: 18px; align-items: center; }
.skin-avatar { width: 72px; height: 72px; flex: none; border-radius: 12px; background: var(--panel-2); border: 1px solid var(--line); display: grid; place-items: center; overflow: hidden; }
.skin-body { flex: 1; min-width: 0; }
.skin-title { display: block; font-size: var(--fs-13); font-weight: 600; }
.skin-desc { display: block; font-size: var(--fs-11); color: var(--muted); margin-top: 4px; line-height: 1.6; max-width: 64ch; }
.skin-actions { display: flex; gap: 8px; margin-top: 12px; }
.save-row { display: flex; align-items: center; justify-content: flex-end; gap: 14px; margin-top: 16px; }
.save-hint { font-size: var(--fs-12); color: var(--muted); }
.save-btn { height: 42px; padding: 0 26px; font-size: var(--fs-13); border: 0; cursor: pointer; }
.save-btn:disabled { opacity: .55; cursor: default; }
.tag-inline { font-size: 10px; font-weight: 500; color: #7db36a; border: 1px solid currentColor; border-radius: 4px; padding: 0 4px; margin-left: 6px; vertical-align: 1px; }
.num { width: 90px; }
</style>
