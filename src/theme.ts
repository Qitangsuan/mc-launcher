// 单一外观，直接打包样式；旧的本地偏好和 URL 参数不再参与渲染。
import "./tokens.css";
import "./themes/mono/base.css";

document.documentElement.dataset.theme = "mono";
