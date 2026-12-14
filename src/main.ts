import { createApp } from "vue";
import App from "./App.vue";
import { applyTheme, loadTheme } from "./theme";

// 等主题样式表加载后再挂载，避免首屏被检查或看到浏览器默认文字色
const app = createApp(App);
void applyTheme(loadTheme()).then(() => app.mount("#app"));
