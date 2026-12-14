// 主题管理层：三套外观各自独立成 CSS 文件，切换时替换 <link>，避免规则叠加
// 2026-12-13 新增：三版设计稿可切换（B 路线，每套有自己的 Shell 与页面模板）
import { ref } from "vue";

export type ThemeKey = "night" | "glass" | "voxel";

export interface ThemeMeta {
  key: ThemeKey;
  name: string;
  desc: string;
}

export const THEMES: ThemeMeta[] = [
  { key: "night", name: "深空营地", desc: "近黑底 · 琥珀主色 · 沉浸封面 · 左侧版本库" },
  { key: "glass", name: "晨雾", desc: "浅色柔光 · 毛玻璃浮层 · 熔岩橙 · 顶栏导航" },
  { key: "voxel", name: "方块纪元", desc: "体素像素 · 草绿主色 · 硬墨边 · 96 像素图标栏" },
];

const STORAGE_KEY = "mc-launcher-theme";
const DEFAULT_THEME: ThemeKey = "night";

function isThemeKey(v: unknown): v is ThemeKey {
  return v === "night" || v === "glass" || v === "voxel";
}

export function loadTheme(): ThemeKey {
  try {
    // 调试用：?theme=glass 强制某套外观，不改本地保存值
    const q = new URLSearchParams(location.search).get("theme");
    if (isThemeKey(q)) return q;
    const saved = localStorage.getItem(STORAGE_KEY);
    if (isThemeKey(saved)) return saved;
  } catch {
    /* WebView 禁用存储时退回默认 */
  }
  return DEFAULT_THEME;
}

export const theme = ref<ThemeKey>(loadTheme());

let stylesheetRevision = 0;

function swapStylesheet(key: ThemeKey): Promise<void> {
  const revision = ++stylesheetRevision;
  const previous = Array.from(document.querySelectorAll<HTMLLinkElement>("link[data-theme-css]"));
  const link = document.createElement("link");
  link.rel = "stylesheet";
  link.href = `/themes/${key}.css`;
  link.dataset.themeCss = "";

  return new Promise((resolve) => {
    const finish = () => {
      if (revision !== stylesheetRevision) {
        link.remove();
        resolve();
        return;
      }
      previous.forEach((item) => item.remove());
      resolve();
    };
    link.addEventListener("load", finish, { once: true });
    link.addEventListener("error", finish, { once: true });
    document.head.appendChild(link);
  });
}

export function applyTheme(key: ThemeKey): Promise<void> {
  document.documentElement.dataset.theme = key;
  return swapStylesheet(key);
}

export function setTheme(key: ThemeKey) {
  theme.value = key;
  try {
    localStorage.setItem(STORAGE_KEY, key);
  } catch {
    /* 存不进就只在本次会话生效 */
  }
  applyTheme(key);
}
