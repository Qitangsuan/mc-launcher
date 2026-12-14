# MC Launcher

一个用 **Rust + Tauri 2 + Vue 3** 写的 Minecraft 启动器。

启动链路自己实现（不依赖第三方启动器库）：版本 JSON 解析与 `inheritsFrom` 合并、
`rules` 过滤、并发下载 + SHA1 校验、natives 解压、启动参数拼接、Java 运行时管理。

## 功能

| 功能 | 状态 |
|---|---|
| 版本安装（正式版 / 快照分类、实时进度） | ✅ |
| 启动游戏（完整参数拼接、rules 过滤） | ✅ |
| Fabric / Quilt 加载器 | ✅ |
| Forge / NeoForge | ✅ |
| 离线登录（UUID 与 Java `nameUUIDFromBytes` 逐字节一致） | ✅ |
| 多账号管理（切换 / 删除） | ✅ |
| Java 自动检测 + 自动下载（Adoptium Temurin） | ✅ |
| 游戏日志接入界面 + 落盘 | ✅ |
| 微软正版登录 | ⚠️ 代码完成，需自备 Azure `client_id`（见下） |
| 下载断点续传（SHA1 命中跳过） | ✅ |
| 下载失败重试（3 次指数退避） | ✅ |
| 自定义游戏目录（预检 / 切换 / 恢复默认） | ✅ |
| 游戏数据复制迁移（计划 → 后台复制 → 全量 SHA-1 校验 → 发布 → 切换） | ✅ |
| 迁移断点续传与安全清理 | ✅ |
| 版本隔离（按版本独立 mods / saves / config） | ✅ |
| 模组管理（启停 / 删除 / Modrinth 搜索安装 / 更新检查） | ✅ |
| 存档管理（备份 / 跨版本复制 / 共享目录） | ✅ |
| 资源包管理（导入 / 删除） | ✅ |
| 服务器列表 + 一键进服 | ✅ |
| 皮肤站认证（authlib-injector，设置里填地址） | ✅ |
| 界面主题（深空营地 / 晨雾 / 方块纪元，设置里切换，退出保持） | ✅ |

## 截图

三套主题，设置 → 外观 里切换，退出重开保持：

| 深空营地（默认） | 晨雾 | 方块纪元 |
|---|---|---|
| ![深空营地](docs/screenshots/night-home.jpg) | ![晨雾](docs/screenshots/glass-home.jpg) | ![方块纪元](docs/screenshots/voxel-home.jpg) |

## 安装

### 直接使用

从 Releases 下载安装包：

- `MC Launcher_x.y.z_x64-setup.exe` —— NSIS 安装包（推荐）
- `MC Launcher_x.y.z_x64_en-US.msi` —— MSI

安装包是 **per-machine** 模式，会装到 `C:\Program Files\MC Launcher\`。

### 从源码构建

环境要求：

- **Rust**（MSVC 工具链）
- **Visual Studio Build Tools**（勾选「使用 C++ 的桌面开发」）
- **Node.js 20+ / pnpm**
- **WebView2 Runtime**（Win11 自带）

```bash
pnpm install
pnpm tauri build
```

产物在 `src-tauri/target/release/bundle/`。

### 开发

```bash
pnpm install
pnpm tauri dev
```

## 数据位置

| 内容 | 路径 |
|---|---|
| 游戏本体 | `%APPDATA%\.minecraft` |
| 启动器配置 / 账号 / 自动下载的 Java | `%APPDATA%\mc-launcher` |
| WebView2 缓存 | `%LOCALAPPDATA%\com.qitangsuan.mclauncher` |

## 微软正版登录（默认隐藏）

代码已完整实现（Device Code Flow → Xbox Live → XSTS → Minecraft Token → Profile，
含 refresh token 续期与 XSTS 错误码翻译），但前端入口默认关闭：

```ts
// src/App.vue
const MS_LOGIN_ENABLED = false;   // 改成 true 才显示入口
```

**为什么关掉**：注册 Azure 应用需要一个 Entra 目录，个人微软账号目前无法创建
（微软已弃用「在目录外创建应用」）。

要用的话，需要先拿到 `client_id`：

1. 在 [Azure Portal](https://portal.azure.com) 注册应用
2. 受支持的账户类型选「任何组织目录中的账户和个人 Microsoft 账户」
3. 「身份验证」→ 允许公共客户端流 → 是
4. 复制「应用程序(客户端) ID」，填进 `%APPDATA%\mc-launcher\config.json` 的
   `microsoftClientId`，或把 `MS_LOGIN_ENABLED` 改成 `true` 后在界面里填

## 已知问题

- **Windows 11 SmartScreen 隔离**：非系统目录里的新签名 exe 会被 SmartScreen
  用 AppContainer 沙箱运行，导致无法写 `%APPDATA%` 而崩溃。
  这是把程序装进 `Program Files` 的原因。
- 原版版本安装可以取消；不支持暂停（取消后重新安装会复用已下载缓存）。
- 复制迁移第一版只支持「目标为空目录或不存在」，不支持合并 / 覆盖已有目录。
- 迁移遇到符号链接或目录联接会直接阻止；迁移完成后原目录不会自动删除，
  两个目录之间也不会自动同步。
- 迁移完成不等于新目录一定依赖旧环境：整合包硬编码绝对路径、自定义 JVM 参数、
  旧目录里的 Java runtime 都可能仍被引用，界面上有对应提示。

## 项目结构

```
src/                      Vue 3 前端
src-tauri/src/
  core/                   核心逻辑（与 Tauri 无关，可单独测试）
    version.rs            版本 JSON 解析、inheritsFrom 合并、rules 过滤
    download.rs           并发下载、SHA1 校验、重试
    prepare.rs            下载任务生成
    args.rs               启动参数拼接
    natives.rs            natives 解压
    java.rs / java_download.rs   Java 检测与下载
    fabric.rs / forge.rs  加载器安装
    account.rs            账号存储、离线 UUID
    microsoft.rs          微软登录
    migration.rs          迁移计划：文件分类、空间估算、目标预检
    migration_task.rs     迁移任务：后台复制、SHA-1 校验、发布、切换与恢复
  commands/               Tauri 命令
examples/                 无 GUI 的安装实测
```

## 测试

```bash
cd src-tauri
cargo test
```

覆盖 rules 过滤、classpath 组装、离线 UUID（与 Java 逐字节对齐）、
版本号排序、assets 路径生成等纯函数。

## 许可证

[MIT](LICENSE)
