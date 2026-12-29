# Norite

一个用 **Rust + Tauri 2 + Vue 3** 写的 Minecraft: Java Edition 启动器（公开版）。

启动链路自己实现（不依赖第三方启动器库）：版本 JSON 解析与 `inheritsFrom` 合并、`rules` 过滤、并发下载 + SHA1 校验、natives 解压、启动参数拼接、Java 运行时管理。

> 独立第三方启动器，不是 Minecraft 官方产品，也未经 Mojang 或 Microsoft 认可或关联。
> 公开版只支持用拥有 Minecraft: Java Edition 的 Microsoft 账号登录后启动，不提供离线登录或第三方身份认证（authlib-injector / 皮肤站）。
>
> 项目仓库与内部包名沿用 `mc-launcher`（`%APPDATA%\mc-launcher` 数据目录也保持不变，方便已有配置升级）；对外产品名为 **Norite**。

## 截图

![Norite 黑白渐变主题](docs/screenshots/mono-home.png)

## 功能

| 功能 | 状态 |
|---|---|
| 版本安装（正式版 / 快照分类、实时进度） | ✅ |
| 启动游戏（完整参数拼接、rules 过滤） | ✅ |
| Fabric / Quilt 加载器 | ✅ |
| Forge / NeoForge | ✅ |
| 微软账号登录（OAuth 2.0 Device Code Flow → Xbox Live → XSTS → Minecraft 档案，内置官方公开客户端 ID） | ✅ 需应用通过 Mojang AppID 审核（见下） |
| 多账号管理（切换 / 删除） | ✅ |
| Java 自动检测 + 自动下载（Adoptium Temurin） | ✅ |
| 游戏日志接入界面 + 落盘 | ✅ |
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
| 界面主题：黑白渐变单主题（炭黑侧栏 + 浅灰工作区） | ✅ |

## 账号与正版验证

- 登录走微软官方 OAuth 2.0 Device Code Flow：界面上显示验证地址（`https://www.microsoft.com/link`）与一次性代码，浏览器里完成授权。启动器不接触也不保存你的微软密码。
- 授权后依次经过 Xbox Live、XSTS、`api.minecraftservices.com/authentication/login_with_xbox` 与 `/minecraft/profile`；只有拿到有效 Minecraft: Java Edition 档案才会保存账号并允许启动。没买 Java 版的账号会被明确拒绝。
- 客户端 ID 是公开标识（不是密钥），已内置在程序中；用户不需要自己注册 Azure 应用或填写 client ID。
- 账号与令牌保存在本机 `%APPDATA%\mc-launcher\account.json`，只用于本机启动游戏，不上传到本启动器项目的任何服务器。
- **AppID 审核**：第三方启动器调用 Minecraft 服务前，Azure 应用需要通过 Mojang 的 App ID 审核（<https://aka.ms/mce-reviewappid>）。审核通过前登录会停在最后一步并返回 `403 Invalid app registration`，启动器会显示中文说明；审核通过后同一版本直接可用，无需更新。本项目的送审版本仅提供上述 Microsoft 正版登录这一条进游戏的路径。
- 公开版不提供离线账号、皮肤站 / authlib-injector 或其他第三方认证登录，也不在启动参数中注入认证代理。旧的本地 `account.json` 若含离线或第三方账号，公开版不会展示或使用它们；首次保存账号前会在同目录留一份 `account.json.pre-public.bak` 备份。

## 安装

### 直接使用

从 Releases 下载安装包：

- `Norite_x.y.z_x64-setup.exe` —— NSIS 安装包

安装包是 **per-machine** 模式，会装到 `C:\Program Files\Norite\`。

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
| 游戏本体 | `%APPDATA%\.minecraft`（可在设置里改） |
| 启动器配置 / 账号 / 自动下载的 Java | `%APPDATA%\mc-launcher` |
| WebView2 缓存 | `%LOCALAPPDATA%\com.qitangsuan.mclauncher` |

## 已知问题

- **Windows 11 SmartScreen 隔离**：非系统目录里的新签名 exe 会被 SmartScreen
  用 AppContainer 沙箱运行，导致无法写 `%APPDATA%` 而崩溃。
  这是把程序装进 `Program Files` 的原因。
- AppID 审核通过前，Microsoft 登录会在最后一步返回 `403 Invalid app registration`，此时无法进入游戏（界面会给出说明）。
- 原版版本安装可以取消；不支持暂停（取消后重新安装会复用已下载缓存）。
- 复制迁移第一版只支持「目标为空目录或不存在」，不支持合并 / 覆盖已有目录。
- 迁移遇到符号链接或目录联接会直接阻止；迁移完成后原目录不会自动删除，
  两个目录之间也不会自动同步。
- 迁移完成不等于新目录一定依赖旧环境：整合包硬编码绝对路径、自定义 JVM 参数、
  旧目录里的 Java runtime 都可能仍被引用，界面上有对应提示。
- 本版未内置整合包导入、光影包管理与自动更新；需要这些功能请暂时使用其他启动器或从源码扩展。

## 项目结构

```text
src/                      Vue 3 前端（单一黑白渐变主题 themes/mono）
src-tauri/src/
  core/                   核心逻辑（与 Tauri 无关，可单独测试）
    version.rs            版本 JSON 解析、inheritsFrom 合并、rules 过滤
    download.rs           并发下载、SHA1 校验、重试
    prepare.rs            下载任务生成
    args.rs               启动参数拼接
    natives.rs            natives 解压
    java.rs / java_download.rs   Java 检测与下载
    fabric.rs / forge.rs  加载器安装
    account.rs            账号存储（仅 Microsoft 正版账号）、启动前正版门槛
    microsoft.rs          微软登录、令牌续期、内置 APP_CLIENT_ID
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

覆盖 rules 过滤、classpath 组装、版本号排序、assets 路径生成、账号过滤与启动门槛等纯函数。

## 许可证

[MIT](LICENSE)
