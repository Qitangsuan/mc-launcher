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
              <span class="lbl">微软正版账号 <span v-if="account?.kind === 'microsoft'" class="tag-inline">已登录</span></span>
              <span class="desc">在 Azure「应用注册」里建应用：账户类型选「任何组织目录中的账户和个人 Microsoft 账户」，身份验证里把「允许公共客户端流」设为是，然后把客户端 ID 填到这里。</span>
            </div>
          </div>
          <div class="skin-form ms-form">
            <input class="textinput" v-model="msClientId" placeholder="Azure 应用程序(客户端) ID" spellcheck="false" />
            <button class="ghost" :disabled="msSaving || !msClientId.trim() || msClientId.trim() === config.microsoftClientId.trim()" @click="saveMsClientId">{{ msSaving ? "保存中…" : "保存" }}</button>
            <button class="ghost" :disabled="msLogin.busy || !config.microsoftClientId.trim()" @click="doMsLogin">{{ msLogin.busy ? "等待授权…" : "登录微软账号" }}</button>
          </div>
          <div v-if="msLogin.userCode" class="skin-state">浏览器打开 {{ msLogin.verificationUri }}，输入代码 <b>{{ msLogin.userCode }}</b></div>
          <div v-if="msLogin.message" class="skin-state">{{ msLogin.message }}</div>
        </div>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">皮肤站账号</span>
              <span class="desc">用皮肤站账号登录后，启动游戏会使用该站签发的 token。离线 token 皮肤站不认，只用离线账号皮肤不会生效。</span>
            </div>
            <span v-if="account?.kind === 'authlib'" class="tag-inline">已登录</span>
          </div>
          <div class="row">
            <div class="row-main">
              <span class="lbl">登录</span>
              <span class="desc">{{ account?.kind === 'authlib' ? "当前：" + account.username + " @ " + account.authServer : "填皮肤站地址、账号和密码" }}</span>
            </div>
          </div>
          <div class="skin-form authlib-form">
            <input class="textinput" v-model="authlibServer" placeholder="https://littleskin.cn/api/yggdrasil" spellcheck="false" />
            <input class="textinput" v-model="authlibUser" placeholder="邮箱或用户名" autocomplete="username" />
            <input class="textinput" type="password" v-model="authlibPass" placeholder="密码" autocomplete="current-password" @keyup.enter="doAuthlibLogin" />
            <button class="ghost" :disabled="authlibBusy || !authlibServer.trim() || !authlibUser.trim() || !authlibPass" @click="doAuthlibLogin">
              {{ authlibBusy ? "登录中…" : "登录皮肤站" }}
            </button>
          </div>
          <div v-if="authlibMessage" class="skin-state" :class="{ 'authlib-error': authlibMessage.includes('失败') || authlibMessage.includes('404') || authlibMessage.includes('错误') }">{{ authlibMessage }}</div>
        </div>
        <p class="set-note">账号保存在 %APPDATA%\mc-launcher\accounts.json，不上传任何服务器。皮肤站密码只用于登录请求，不保存。</p>
      </section>

      <section v-if="settingsTab === 'account'" class="set-sec">
        <h2>皮肤</h2>
        <div class="skin-panel">
          <div class="skin-avatar">
            <svg width="64" height="64" viewBox="0 0 8 8" shape-rendering="crispEdges"><rect width="8" height="8" fill="#7a5130" /><rect y="0" width="8" height="2" fill="#3b2a1a" /><rect x="1" y="3" width="2" height="1" fill="#fff" /><rect x="5" y="3" width="2" height="1" fill="#fff" /><rect x="1" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="5" y="4" width="2" height="1" fill="#3b6ea5" /><rect x="3" y="6" width="2" height="1" fill="#5c3d22" /></svg>
          </div>
          <div class="skin-body">
            <span class="skin-title">{{ account?.username ?? "Player" }} 的皮肤</span>
            <span class="skin-desc">离线账号没有 Mojang 官方皮肤。填皮肤站地址后，启动游戏时会自动注入 authlib-injector，把认证转到皮肤站；在皮肤站网页上传皮肤即可在游戏里看到。</span>
            <div class="skin-form">
              <input
                class="textinput"
                v-model="skinServer"
                placeholder="https://littleskin.cn/api/yggdrasil"
                spellcheck="false"
                @keyup.enter="saveSkinServer"
              />
              <button class="ghost" :disabled="skinSaving || skinServer.trim() === config.authlibServer.trim()" @click="saveSkinServer">
                {{ skinSaving ? "保存中…" : "保存" }}
              </button>
              <button class="ghost" @click="openSkinSite">去皮肤站</button>
            </div>
            <div class="skin-state">当前：{{ config.authlibServer ? "已启用 · " + config.authlibServer : "未启用" }}</div>
            <div class="hint-note">保存后下次启动游戏生效；清空地址并保存即关闭。认证会交给该皮肤站，不再连 Mojang。</div>
          </div>
        </div>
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

        <h2 class="mig-title">复制游戏数据到新目录</h2>
        <div class="card">
          <div class="row">
            <div class="row-main">
              <span class="lbl">把当前游戏目录整体复制过去</span>
              <span class="desc">复制到空目录或新目录，校验完整性后再切换；原目录不会自动删除。适合系统盘快满、想把游戏搬到其他盘。</span>
            </div>
            <button class="ghost" :disabled="migrationBusy || migrationRunning" @click="pickMigrationTarget">
              {{ migrationBusy ? "处理中…" : "选择新目录…" }}
            </button>
          </div>

          <div v-if="migrationTask" class="mig-task">
            <div class="mig-head">
              <span class="mig-phase" :class="migrationTask.phase">{{ migrationPhaseText(migrationTask) }}</span>
              <span v-if="migrationTask.totalFiles > 0" class="mig-count">{{ migrationTask.doneFiles }} / {{ migrationTask.totalFiles }} 个文件 · {{ migrationTask.percent }}%</span>
            </div>
            <div class="mig-bar"><i :style="{ width: migrationTask.percent + '%' }"></i></div>
            <div class="mig-meta"><span class="path">{{ migrationTask.sourceDir }}</span><span>→</span><span class="path">{{ migrationTask.targetDir }}</span></div>
            <div v-if="migrationTask.current" class="mig-current">{{ migrationTask.current }}</div>
            <div v-if="migrationTask.phase === 'cancelled'" class="mig-message">{{ migrationTask.message }}</div>
            <div v-if="migrationTask.error" class="mig-error">{{ migrationTask.error }}</div>
            <div class="mig-actions">
              <button v-if="migrationRunning" class="ghost danger" @click="cancelMigration">停止（保留进度）</button>
              <button v-if="migrationTask.canResume && (migrationTask.phase === 'cancelled' || migrationTask.phase === 'failed')" class="ghost" @click="resumeMigration">继续复制</button>
              <button v-if="migrationTask.phase === 'ready'" class="ghost" @click="applyMigration">切换到新目录</button>
              <template v-if="migrationTask.phase === 'cancelled' || migrationTask.phase === 'failed'">
                <button v-if="!migrationDiscardConfirm" class="ghost" @click="migrationDiscardConfirm = true">清理未完成副本</button>
                <button v-else class="ghost danger" @click="discardMigration">确认清理</button>
              </template>
            </div>
            <p v-if="migrationTask.phase === 'ready'" class="mig-note">副本已完整复制并校验，已发布到目标目录。确认无误后点「切换到新目录」。</p>
            <p v-if="migrationTask.phase === 'completed'" class="mig-note">迁移完成，原目录仍然保留。确认新环境可用后可以自行清理旧目录；两个目录之后不会自动同步。</p>
          </div>
          <div v-else class="mig-empty">还没有迁移任务。</div>
        </div>
        <p class="set-note">复制期间不能启动游戏、安装或删除版本、切换目录；建议先退出游戏和其他启动器。</p>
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

      <section v-if="settingsTab === 'appearance'" class="set-sec">
        <h2>外观</h2>
        <div class="card">
          <div v-for="t in THEMES" :key="t.key" class="row theme-row" :class="{ on: theme === t.key }">
            <div class="row-main">
              <span class="lbl">{{ t.name }}</span>
              <span class="desc">{{ t.desc }}</span>
            </div>
            <span v-if="theme === t.key" class="tag-inline">使用中</span>
            <button v-else class="ghost" @click="setTheme(t.key)">切换</button>
          </div>
        </div>
        <p class="theme-note">切换立即生效，退出重开保持选择；只换界面，不动版本、账号与游戏数据。</p>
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

    <div v-if="migrationShowPlan && migrationPlan" class="modal">
      <div class="modal-backdrop" @click="migrationShowPlan = false"></div>
      <div class="modal-card">
        <button class="modal-close" title="关闭" @click="migrationShowPlan = false">×</button>
        <h2>复制游戏数据</h2>
        <p class="mig-sub">{{ migrationPlan.sourceDir }} → {{ migrationPlan.targetDir }}</p>

        <div class="mig-cats">
          <div v-for="c in migrationPlan.categories" :key="c.key" class="mig-cat">
            <span class="mig-check" :class="{ on: migCategoryChecked(c), fixed: c.required }" @click="toggleCategory(c)">
              <svg v-if="migCategoryChecked(c)" class="px" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true"><rect x="1" y="4" width="2" height="2" fill="currentColor"/><rect x="3" y="5" width="2" height="2" fill="currentColor"/><rect x="5" y="1" width="2" height="5" fill="currentColor"/></svg>
            </span>
            <div class="mig-cat-main">
              <span class="mig-cat-name">{{ c.label }}</span>
              <span class="mig-cat-meta">{{ c.files }} 个文件 · {{ humanSize(c.bytes) }}{{ c.required ? " · 必选" : " · 默认不复制" }}</span>
            </div>
          </div>
          <div v-if="migrationPlan.unknownSummary.entries" class="mig-cat">
            <span class="mig-check" :class="{ on: migrationSelection.unknown }" @click="migrationSelection.unknown = !migrationSelection.unknown">
              <svg v-if="migrationSelection.unknown" class="px" viewBox="0 0 8 8" shape-rendering="crispEdges" aria-hidden="true"><rect x="1" y="4" width="2" height="2" fill="currentColor"/><rect x="3" y="5" width="2" height="2" fill="currentColor"/><rect x="5" y="1" width="2" height="5" fill="currentColor"/></svg>
            </span>
            <div class="mig-cat-main">
              <span class="mig-cat-name">未识别的目录或文件</span>
              <span class="mig-cat-meta">{{ migrationPlan.unknownSummary.entries }} 项 · {{ migrationPlan.unknownSummary.files }} 个文件 · {{ humanSize(migrationPlan.unknownSummary.bytes) }} · 需要你确认</span>
            </div>
          </div>
        </div>

        <ul v-if="migrationPlan.unknownSummary.entries" class="mig-unknown">
          <li v-for="u in migrationPlan.unknown" :key="u.relative"><span>{{ u.relative }}</span><span>{{ u.files }} 个文件 · {{ humanSize(u.bytes) }}</span></li>
          <li v-if="migrationPlan.unknownSummary.entries > migrationPlan.unknown.length" class="mig-more">另有 {{ migrationPlan.unknownSummary.entries - migrationPlan.unknown.length }} 项未显示</li>
        </ul>

        <div class="mig-space">
          <span>必复制 {{ humanSize(migrationPlan.totals.includeBytes) }}</span>
          <span>预计需要 {{ humanSize(migSelectedBytes()) }}</span>
          <span>目标可用 {{ humanSize(migrationPlan.target.freeBytes) }}</span>
        </div>

        <div v-if="migrationPlan.warnings.length" class="mig-warn">
          <p v-for="w in migrationPlan.warnings" :key="w">· {{ w }}</p>
        </div>
        <div v-if="migrationPlan.blockers.length" class="mig-block">
          <p v-for="b in migrationPlan.blockers" :key="b">✕ {{ b }}</p>
        </div>

        <label class="mig-auto">
          <input type="checkbox" v-model="migrationAutoSwitch" />
          <span>复制并校验完成后自动切换目录（不勾则停在「副本已就绪」）</span>
        </label>

        <div class="mig-modal-actions">
          <button class="ghost" @click="migrationShowPlan = false">取消</button>
          <button class="launch" :disabled="!migrationPlan.canProceed || migrationBusy" @click="startMigration">{{ migrationBusy ? "启动中…" : "开始复制" }}</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  settingsTab, config, configDirty, account, nameInput, gameDir, gameDirIsDefault,
  doLoginOffline, saveConfig, openModsDir, openSavesDir, go, showToast, pushLog,
  inspectGameDir, switchGameDir, openGameDir, humanSize,
  migrationTask, migrationPlan, migrationSelection, migrationAutoSwitch, migrationBusy,
  migrationShowPlan, migrationDiscardConfirm, migrationPhaseText,
  pickMigrationTarget, startMigration, cancelMigration, resumeMigration, applyMigration, discardMigration,
  loginAuthlib, normalizeAuthlibServer,
  loginMicrosoft, saveMicrosoftClientId, msLogin,
} from "../../../launcher";

import { computed, ref, watch } from "vue";
import { THEMES, theme, setTheme } from "../../../theme";

const migrationRunning = computed(
  () => !!migrationTask.value && (migrationTask.value.phase === "copying" || migrationTask.value.phase === "verifying"),
);

function migCategoryChecked(c: { key: string; required: boolean }) {
  if (c.required) return true;
  if (c.key === "logs") return migrationSelection.value.logs;
  if (c.key === "runtime") return migrationSelection.value.runtime;
  return false;
}

function toggleCategory(c: { key: string; required: boolean }) {
  if (c.required) return;
  if (c.key === "logs") migrationSelection.value.logs = !migrationSelection.value.logs;
  if (c.key === "runtime") migrationSelection.value.runtime = !migrationSelection.value.runtime;
}

function migSelectedBytes() {
  const plan = migrationPlan.value;
  if (!plan) return 0;
  let total = plan.totals.requiredBytes;
  if (migrationSelection.value.logs) total += Math.round(plan.totals.logsBytes * 1.05);
  if (migrationSelection.value.runtime) total += Math.round(plan.totals.runtimeBytes * 1.05);
  if (migrationSelection.value.unknown) total += plan.totals.unknownBytes;
  return total;
}

const switchingDir = ref(false);
const skinServer = ref(config.value.authlibServer);
const skinSaving = ref(false);
const authlibServer = ref(config.value.authlibServer);
const authlibUser = ref("");
const authlibPass = ref("");
const authlibBusy = ref(false);
const authlibMessage = ref("");
const msClientId = ref(config.value.microsoftClientId);
const msSaving = ref(false);

watch(
  () => config.value.microsoftClientId,
  (value) => {
    if (!msClientId.value) msClientId.value = value;
  },
  { immediate: true },
);

async function saveMsClientId() {
  msSaving.value = true;
  try {
    const result = await saveMicrosoftClientId(msClientId.value);
    if (!result.ok) pushLog("保存 client_id 失败: " + result.message);
  } finally {
    msSaving.value = false;
  }
}

async function doMsLogin() {
  await loginMicrosoft();
}

watch(
  () => config.value.authlibServer,
  (value) => {
    if (!authlibServer.value) authlibServer.value = value;
  },
  { immediate: true },
);

async function doAuthlibLogin() {
  authlibBusy.value = true;
  authlibMessage.value = "";
  try {
    const result = await loginAuthlib(authlibServer.value.trim(), authlibUser.value.trim(), authlibPass.value);
    authlibMessage.value = result.message;
    if (result.ok) authlibPass.value = "";
  } finally {
    authlibBusy.value = false;
  }
}

watch(
  () => config.value.authlibServer,
  (value) => {
    if (!skinSaving.value) skinServer.value = value;
  },
  { immediate: true },
);

async function saveSkinServer() {
  const value = skinServer.value.trim();
  if (value && !/^https?:\/\//i.test(value)) {
    showToast("地址要以 http:// 或 https:// 开头");
    return;
  }
  skinSaving.value = true;
  try {
    config.value.authlibServer = normalizeAuthlibServer(value);
    await saveConfig();
    showToast(value ? "皮肤站已启用，下次启动生效" : "已关闭皮肤站");
  } finally {
    skinSaving.value = false;
  }
}

async function openSkinSite() {
  let url = "https://littleskin.cn";
  const configured = skinServer.value.trim();
  if (configured) {
    try {
      url = new URL(configured).origin;
    } catch {
      // 地址还不完整时退回默认皮肤站首页
    }
  }
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("open_url", { url });
  } catch (e) {
    pushLog("打开皮肤站失败: " + String(e));
  }
}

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
  { label: "外观", value: "appearance" },
  { label: "关于", value: "about" },
];
</script>

<style scoped>
/* 方块纪元 · 像素风（布局沿用同构样式，换成硬边、零圆角、硬阴影） */
.stage { flex: 1; min-height: 0; overflow-y: auto; padding: 22px 26px 30px; }
.page-head { display: flex; align-items: baseline; gap: 12px; margin-bottom: 18px; }
.page-head h1 { font-size: 22px; font-weight: 600; letter-spacing: -0.01em; color: var(--text); }
.page-head .sub { font-size: 12px; color: var(--muted); }
.set-wrap { display: grid; grid-template-columns: 190px minmax(0, 1fr); gap: 18px; align-items: start; }
.set-nav { display: flex; flex-direction: column; gap: 3px; padding: 10px; background: var(--panel-2); border: 2px solid var(--line); border-radius: 0; box-shadow: 3px 3px 0 #232a1c; position: sticky; top: 0; }
.set-nav-title { font-size: 12px; color: var(--muted); padding: 4px 10px 8px; }
.set-nav-item { display: block; padding: 8px 11px; font-size: 12px; color: var(--muted); text-decoration: none; border-radius: 0; transition: all 0.15s var(--ease); }
.set-nav-item:hover { background: rgba(42, 49, 34, 0.08); color: var(--text); }
.set-nav-item.on { background: #fff; color: #3a5f2d; font-weight: 600; box-shadow: 3px 3px 0 #232a1c; }
.set-body { min-width: 0; }
.set-sec { margin-bottom: 22px; }
.set-sec h2 { font-size: 16px; font-weight: 600; color: var(--text); margin-bottom: 12px; }
.card { background: var(--panel); border: 2px solid var(--line); border-radius: 0; padding: 4px 18px; box-shadow: 3px 3px 0 #232a1c; }
.row { display: flex; align-items: center; gap: 14px; padding: 14px 0; border-bottom: 2px solid var(--line-soft); }
.row:last-child { border-bottom: 0; }
.row-main { flex: 1; min-width: 0; }
.lbl { display: block; font-size: 12px; font-weight: 600; color: var(--text); }
.desc { display: block; font-size: 12px; color: var(--muted); line-height: 1.6; margin-top: 3px; }
.inline { display: flex; align-items: center; gap: 8px; }
.textinput { height: 34px; padding: 0 12px; border-radius: 0; border: 2px solid var(--line); background: #fff; color: var(--text); font-size: 12px; font-family: var(--font); }
.textinput:focus { outline: none; border-color: var(--green); box-shadow: 0 0 0 3px rgba(212, 72, 31, 0.12); }
.seg { display: inline-flex; gap: 4px; padding: 3px; border-radius: 0; background: rgba(42, 49, 34, 0.08); }
.seg button, .seg .s { height: 28px; padding: 0 13px; border: 0; border-radius: 0; background: transparent; color: var(--muted); font-size: 12px; cursor: pointer; }
.seg button.on, .seg .s.on { background: #fff; color: var(--text); box-shadow: 3px 3px 0 #232a1c; }
.sw { width: 42px; height: 24px; border-radius: 0; background: rgba(42, 49, 34, 0.16); position: relative; cursor: pointer; border: 0; flex: none; transition: background 0.16s var(--ease); }
.sw::after { content: ""; position: absolute; top: 3px; left: 3px; width: 18px; height: 18px; border-radius: 50%; background: #fff; transition: transform 0.16s var(--ease); }
.sw.on { background: var(--green); }
.sw.on::after { transform: translateX(18px); }
.num { width: 96px; }
.unit { font-size: 12px; color: var(--muted); }
.tag-inline { display: inline-flex; align-items: center; height: 22px; padding: 0 9px; border-radius: 0; font-size: 12px; background: rgba(77, 124, 60, 0.16); color: #3a5f2d; }
.theme-row { align-items: center; }
.theme-row.on .lbl { color: var(--green); }
.theme-note, .hint-note, .set-note { font-size: 12px; color: var(--muted); padding: 8px 2px 0; line-height: 1.65; }
.skin-panel { display: flex; gap: 16px; align-items: flex-start; padding: 16px 0; }
.skin-avatar { width: 64px; height: 64px; flex: none; border-radius: 0; background: #eef2f7; border: 2px solid var(--line); display: grid; place-items: center; overflow: hidden; }
.skin-body { flex: 1; min-width: 0; }
.skin-title { display: block; font-size: 12px; font-weight: 600; }
.skin-desc { display: block; font-size: 12px; color: var(--muted); margin-top: 4px; line-height: 1.65; }
.skin-form { display: flex; gap: 8px; margin-top: 10px; }
.skin-state { font-size: 12px; color: var(--muted); margin-top: 8px; }
.authlib-form { flex-wrap: wrap; }
.btnrow { display: flex; gap: 8px; padding: 14px 0; }
.save-row { display: flex; align-items: center; gap: 10px; padding: 14px 0 4px; }
.save-hint { font-size: 12px; color: var(--muted); }
.about-line { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--muted); }
.about-line b { color: var(--text); font-size: 12px; }
.mig-block { padding: 14px 0; display: flex; flex-direction: column; gap: 10px; }
.mig-head { display: flex; align-items: center; gap: 10px; }
.mig-title { font-size: 12px; font-weight: 600; }
.mig-sub, .mig-note, .mig-meta, .mig-empty { font-size: 12px; color: var(--muted); line-height: 1.65; }
.mig-bar { height: 8px; border-radius: 0; background: rgba(42, 49, 34, 0.08); overflow: hidden; }
.mig-bar i { display: block; height: 100%; background: var(--green); }
.mig-cats { display: flex; flex-direction: column; gap: 8px; }
.mig-cat { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border: 2px solid var(--line); border-radius: 0; background: #fff; }
.mig-cat-name { font-size: 12px; font-weight: 600; }
.mig-cat-meta { font-size: 12px; color: var(--muted); }
.mig-actions { display: flex; gap: 8px; flex-wrap: wrap; }
.mig-warn, .mig-error { font-size: 12px; color: #9a3a1d; background: rgba(77, 124, 60, 0.12); border-radius: 0; padding: 8px 10px; }
.mig-check { width: 24px; height: 24px; flex: none; margin-top: 1px; border: 2px solid var(--line); border-radius: 0; display: grid; place-items: center; cursor: pointer; color: #fff; background: #fff; }
.mig-check.on { background: var(--green); border-color: var(--line); }
.mig-check.fixed { cursor: default; }
.mig-check svg { width: 14px; height: 14px; image-rendering: pixelated; }
.mig-modal, .modal { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
.modal-backdrop { position: absolute; inset: 0; background: rgba(18, 26, 38, 0.42); backdrop-filter: blur(3px); }
.modal-card { position: relative; width: min(520px, 92vw); background: #fff; border-radius: 0; padding: 22px; box-shadow: 0 30px 70px rgba(18, 26, 38, 0.32); }
.modal-close { position: absolute; right: 14px; top: 12px; }
.modal-actions { display: flex; gap: 8px; justify-content: flex-end; margin-top: 16px; }


</style>
