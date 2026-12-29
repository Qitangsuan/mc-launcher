<script setup lang="ts">
import { computed } from "vue";
import {
  applyMigration, cancelMigration, discardMigration, gameDir, gameDirIsDefault, gameRunning,
  humanSize, inspectGameDir, installingId, isTauri, launching, migrationAutoSwitch, migrationBusy,
  migrationPhaseText, migrationPlan, migrationRunning, migrationSelection, migrationShowPlan,
  migrationTask, openGameDir, openModsDir, openSavesDir, pickMigrationTarget, resumeMigration,
  selected, showToast, startMigration, switchGameDir,
} from "../../launcher";
import { confirmAction, useAction } from "./actions";
import Modal from "./Modal.vue";
import Icon from "./Icon.vue";

const { busy, run } = useAction();
const locked = computed(() => !!busy.value || migrationBusy.value || migrationRunning.value || !!installingId.value || gameRunning.value || launching.value || !isTauri);
const stopped = computed(() => migrationTask.value?.phase === "cancelled" || migrationTask.value?.phase === "failed");
const selectedBytes = computed(() => {
  const totals = migrationPlan.value?.totals;
  if (!totals) return 0;
  const { logs, runtime, unknown } = migrationSelection.value;
  return totals.requiredBytes + (logs ? Math.round(totals.logsBytes * 1.05) : 0)
    + (runtime ? Math.round(totals.runtimeBytes * 1.05) : 0) + (unknown ? totals.unknownBytes : 0);
});

async function change() {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const path = await open({ directory: true, multiple: false, title: "选择游戏目录" });
  if (!path || typeof path !== "string") return;
  const info = await inspectGameDir(path);
  if (!info) return;
  if (!info.readable || !info.writable || !info.canSwitch) {
    showToast(info.warnings.join("\n") || "该目录不可读写，无法切换");
    return;
  }
  const message = [info.resolvedPath, `识别到 ${info.versionCount} 个版本`, ...info.warnings, "切换不会移动或删除已有文件。"].join("\n");
  if (await confirmAction("切换游戏目录", message, "切换")) await switchGameDir(path);
}
async function reset() {
  if (await confirmAction("恢复默认目录", "当前自定义目录中的文件不会被删除。确定恢复默认目录？", "恢复")) await switchGameDir(null);
}
async function discard() {
  if (await confirmAction("清理未完成副本", "清理后无法从当前进度继续。原目录不受影响。", "清理")) await discardMigration();
}
async function apply() {
  if (await confirmAction("切换到已校验的副本", `${migrationTask.value?.targetDir}\n切换后，两个目录不会自动同步。`, "切换")) await applyMigration();
}
</script>

<template>
  <div class="stack">
    <div class="card">
      <div class="row">
        <div class="grow"><strong>{{ gameDirIsDefault ? '默认游戏目录' : '自定义游戏目录' }}</strong><small class="code">{{ gameDir || '%APPDATA%\\.minecraft' }}</small></div>
        <button v-if="!gameDirIsDefault" :disabled="locked" @click="run('恢复', reset)">恢复默认</button>
        <button :disabled="locked" @click="run('切换', change)">{{ busy === '切换' ? '切换中…' : '更换目录' }}</button>
      </div>
      <div class="row">
        <button @click="openGameDir"><Icon name="folder" />游戏根目录</button>
        <button :disabled="!selected" @click="openModsDir"><Icon name="folder" />模组目录</button>
        <button :disabled="!selected" @click="openSavesDir"><Icon name="folder" />存档目录</button>
      </div>
    </div>
    <h2>复制游戏数据到新目录</h2>
    <div class="card">
      <div class="row">
        <div class="grow"><strong>复制并校验</strong><small>请选择空目录。原目录会保留，两个目录不会自动同步。请先退出游戏和其他启动器。</small></div>
        <button class="primary" :disabled="locked" @click="pickMigrationTarget">{{ migrationBusy ? '处理中…' : '选择新目录' }}</button>
      </div>
      <div v-if="migrationTask" class="row">
        <div class="stack task">
          <div class="spread"><strong>{{ migrationPhaseText(migrationTask) }}</strong><span class="muted">{{ migrationTask.doneFiles }} / {{ migrationTask.totalFiles }} 个文件 · {{ migrationTask.percent }}%</span></div>
          <progress :value="migrationTask.percent" max="100" aria-label="迁移进度" />
          <div class="muted">
            <p>从 {{ migrationTask.sourceDir }}</p><p>到 {{ migrationTask.targetDir }}</p>
            <p v-if="migrationTask.current">当前文件：{{ migrationTask.current }}</p>
          </div>
          <p v-if="migrationTask.message">{{ migrationTask.message }}</p>
          <p v-if="migrationTask.error" class="error" role="alert">{{ migrationTask.error }}</p>
          <p v-if="migrationTask.phase === 'ready'">副本已校验并发布，请确认后切换到新目录。</p>
          <p v-if="migrationTask.phase === 'completed'">已切换到新目录。确认游戏可正常运行后，再考虑清理旧目录。</p>
          <div class="actions" v-if="migrationRunning || stopped || migrationTask.phase === 'ready'">
            <button v-if="migrationRunning" :disabled="!!busy" @click="run('停止', cancelMigration)">停止并保留进度</button>
            <button v-if="stopped && migrationTask.canResume" :disabled="locked" @click="run('继续', resumeMigration)">继续复制</button>
            <button v-if="stopped" :disabled="locked" @click="run('清理', discard)">清理未完成副本</button>
            <button v-if="migrationTask.phase === 'ready'" class="primary" :disabled="locked" @click="run('应用', apply)">切换到新目录</button>
          </div>
        </div>
      </div>
    </div>
    <p class="muted">复制期间不能启动游戏、安装或删除版本、切换目录。迁移后请检查指向旧目录的 JVM 参数、整合包路径和 Java 运行环境。</p>
    <Modal v-if="migrationShowPlan && migrationPlan" title="确认复制游戏数据" :locked="migrationBusy" @close="migrationShowPlan = false">
      <div class="note"><p>从 {{ migrationPlan.sourceDir }}</p><p>到 {{ migrationPlan.targetDir }}</p></div>
      <div class="categories">
        <label class="check" v-for="c in migrationPlan.categories" :key="c.key">
          <input v-if="!c.required && (c.key === 'logs' || c.key === 'runtime')" type="checkbox" v-model="migrationSelection[c.key]" :disabled="migrationBusy" />
          <input v-else type="checkbox" disabled :checked="c.required" />
          <span class="grow">{{ c.label }}{{ c.required ? '（必选）' : '' }}</span><span class="muted">{{ c.files }} 个文件 · {{ humanSize(c.bytes) }}</span>
        </label>
        <template v-if="migrationPlan.unknownSummary.entries">
          <label class="check"><input type="checkbox" v-model="migrationSelection.unknown" :disabled="migrationBusy" />包含未识别的目录或文件 · {{ migrationPlan.unknownSummary.entries }} 项 · {{ humanSize(migrationPlan.unknownSummary.bytes) }}</label>
          <div class="note">
            <div v-for="u in migrationPlan.unknown" :key="u.relative" class="spread"><span>{{ u.relative }}</span><span>{{ u.files }} 个文件 · {{ humanSize(u.bytes) }}</span></div>
            <p v-if="migrationPlan.unknownSummary.entries > migrationPlan.unknown.length">另有 {{ migrationPlan.unknownSummary.entries - migrationPlan.unknown.length }} 项未显示。</p>
          </div>
        </template>
      </div>
      <div class="spread muted"><span>必选 {{ humanSize(migrationPlan.totals.includeBytes) }}</span><strong>预计需要 {{ humanSize(selectedBytes) }}</strong><span>目标可用 {{ humanSize(migrationPlan.target.freeBytes) }}</span></div>
      <p v-for="warning in migrationPlan.warnings" :key="warning" class="note">{{ warning }}</p>
      <p v-for="blocker in migrationPlan.blockers" :key="blocker" class="error">{{ blocker }}</p>
      <label class="check"><input type="checkbox" v-model="migrationAutoSwitch" :disabled="migrationBusy" />复制并校验完成后自动切换目录</label>
      <div class="actions">
        <button class="end" :disabled="migrationBusy" @click="migrationShowPlan = false">取消</button>
        <button class="primary" :disabled="locked || !migrationPlan.canProceed" @click="startMigration">{{ migrationBusy ? '启动中…' : '开始复制' }}</button>
      </div>
    </Modal>
  </div>
</template>

<style scoped>
.task { width: 100%; gap: 12px; }
.categories { display: grid; gap: 12px; }
</style>
