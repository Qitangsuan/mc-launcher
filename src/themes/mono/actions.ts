import { ref } from "vue";
import { isTauri, pushLog, showToast } from "../../launcher";

// 原生确认框会阻止操作底层列表，避免误删其他版本的同名文件。
export async function confirmAction(title: string, message: string, okLabel = "删除") {
  if (!isTauri) return false;
  try {
    const { ask } = await import("@tauri-apps/plugin-dialog");
    return await ask(message, { title, kind: "warning", okLabel, cancelLabel: "取消" });
  } catch (e) {
    pushLog("无法打开确认框：" + String(e));
    showToast("未执行操作，请查看日志");
    return false;
  }
}

export function useAction() {
  const busy = ref("");
  async function run(label: string, operation: () => Promise<unknown>) {
    if (busy.value) return;
    busy.value = label;
    try { await operation(); }
    catch (e) { pushLog(label + "失败：" + String(e)); showToast("操作失败，请查看日志"); }
    finally { busy.value = ""; }
  }
  return { busy, run };
}
