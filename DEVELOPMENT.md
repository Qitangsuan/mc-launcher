# 待办

## 2026-12-24 公开版整改（黑白渐变单主题 + AppID 合规）

- 目标：让启动器达到 Mojang AppID 审核口径并可公开发布。
- 合规核心（Rust）：
  - 公开版只允许「微软 OAuth 登录成功 + 拿到有效 Minecraft: Java Edition 档案」的账号启动；`launch_game` 在任何下载/解压/启动前调用 `account::launch_account()` 强制校验，不依赖前端隐藏入口。
  - 移除离线登录 / 皮肤站命令（`login_offline`、`login_authlib`、`get_client_id`、`set_client_id`）、`core/authlib.rs`、`examples/authlib_login.rs`、`md5` 依赖以及启动时的 authlib-injector 注入；`get_account` / `get_accounts` 只暴露已验证 Microsoft 账号并重映射 `current`；首次保存前若旧 `account.json` 含离线/第三方记录会留 `account.json.pre-public.bak`。
  - Microsoft 登录使用内置公开客户端 ID（`core/microsoft.rs` 的 `APP_CLIENT_ID`）。
  - `config.json` 中旧字段 `microsoftClientId` / `authlibServer` 仅保留反序列化兼容，不再参与登录或启动。
- 前端：三套主题（深空营地 / 晨雾 / 方块纪元）由单一黑白渐变主题 `themes/mono` 取代；移除离线/皮肤站/client_id 设置入口；保留既有非账号功能并补齐旧页面缺失的入口（切换/删除账号、删除版本确认、导入世界等）。
- 说明：本轮为「最小公开版」，不新增后端功能（整合包导入、光影管理、自动更新等未内置）。
- 品牌：2026-12-24 柒糖酸选定对外产品名 **Norite**（取代通用的 MC Launcher）；`tauri.conf.json` 的 `productName`/`mainBinaryName` 已改为 `Norite`/`norite`，安装包为 `Norite_0.1.0_x64-setup.exe`，安装目录 `C:\Program Files\Norite\`。内部包名、identifier `com.qitangsuan.mclauncher`、数据目录 `%APPDATA%\mc-launcher` 保持不变以兼容旧配置。

## 下载安装实测（2026-11-25 完成）

用无 GUI 的 `examples/headless_install.rs` 实测（绕开本机 Session 限制）：

| 场景 | 结果 |
|---|---|
| 装新版本 1.20.4（3878 个文件） | 下载 369 / 跳过 3509 / 失败 0，11.3 秒 |
| 重复安装 | 下载 0 / 跳过 3878，1.0 秒 |
| SHA1 校验 | 369 个新文件全过 |
| natives | 0 个（1.20.4 不需要，符合预期） |
| Java 选择 | 自动命中官方启动器的 java-runtime-beta（Java 17） |
| classpath | 65 个 jar，7766 字符 |

**断网场景不测**（评估后跳过）：核心风险已被「先收完 → SHA1 校验 → 再写盘」
和「已存在跳过」覆盖。

**不需要管理员权限**，`.minecraft` 在开发者目录。

### 已知缺口

- 无。legacy 资源映射已实现（`core/prepare.rs` 的 `build_legacy_assets`）：
  1.6 之前复制到 `<gameDir>/resources/`，1.7~1.12 复制到 `assets/virtual/<id>/`，
  按 index 里的原始路径名落地、增量跳过；三种布局都有单测。

## 已完成

- [x] 项目骨架（Vue 3 + Vite + Tauri 2，Rust 后端自己写）
- [x] 版本安装（正式版/快照分类 + 进度条）
- [x] SHA1 校验 + 8 并发下载 + 已存在跳过
- [x] 启动游戏（参数拼接、rules 过滤、inheritsFrom 合并、natives 解压）
- [ ] ~~离线登录（UUID 与 Java nameUUIDFromBytes 逐字节验证一致）~~（2026-12-24 公开版已移除）
- [x] 多账号（切换 / 删除 / 旧单账号格式自动迁移）
- [x] Java 自动下载（Adoptium Temurin JRE，按版本要求选）
- [x] Fabric 支持
- [x] **Forge / NeoForge 支持**（四个坑已修，见下）
- [x] 游戏日志接界面（管道捕获、按版本和进程独立落盘、自动滚动）
- [x] mods 文件夹按钮
- [x] 打包 exe / msi / nsis
- [x] 自定义游戏目录（预检 / 切换 / 恢复默认，双目录同版本隔离已验收）
- [x] 游戏数据复制迁移（计划 → 后台复制 → 全量 SHA-1 校验 → 发布 → 切换，含断点续传与安全清理）
- [ ] ~~皮肤站认证（设置 → 账号 → 皮肤，填 authlib-injector 地址后启动时注入）~~（2026-12-24 公开版已移除）
- [x] 2026-12-24 公开版：单一黑白渐变主题 `mono`（替代原三套主题）
- [x] 2026-12-24 公开版：内置官方 Microsoft 客户端 ID，只允许已验证正版 Microsoft 账号启动

## Forge 踩过的坑（已修，留档）

1. **查版本**：不能用 `promotions_slim.json`（只收 latest/recommended，1.20.1 没条目），
   要拉 `maven-metadata.xml` 全量清单再按 `{游戏版本}-` 前缀过滤
2. **installer 前置**：`.minecraft/launcher_profiles.json` 必须存在，否则报
   "There is no Minecraft launcher profile" 直接退出 → 安装前自动补最小文件
3. **classpath 冲突**：Forge 系不能把原版 client.jar 塞进 classpath，
   它的 patched jar 已在 libraries 里，两个都带 net.minecraft 会撞
   `Module minecraft contains package net.minecraft.server` → forge 系传 None
4. **Java 版本**：installer 的 Java 要按游戏版本 JSON 的 javaVersion 选，别写死

## 环境坑（与本项目无关但值得记）

- **DSH 在 Session 6，开发者桌面在 Session 2**：从 DSH 的 pwsh 启动的 GUI 程序
  无法创建窗口（`拒绝访问 os error 5` / `WebView2 ERROR_BUSY`）。
  绕法：开发者手动双击 exe，或先 `pnpm dev` 起前端服务再让开发者双击。
- **`& explorer.exe <路径>` 会永久阻塞**：explorer 是 GUI 程序不返回退出码，
  PowerShell 同步调用会一直挂着（踩过一次，挂了 2 小时）。
  必须用 `Start-Process explorer.exe -ArgumentList "<路径>"`。
- **`Start-Process -PassThru` 在 DSH 环境对 GUI 程序也会卡死**：
  改用 `cmd /c start "" "<exe>"`。
- **WebView2 157.0.4341.60 有崩溃 bug**（msedge_elf.dll 断点异常）。
  winget 静默安装 158 会「报成功但没装上」（Program Files 需要管理员），
  必须手动跑 installer 并点 UAC。现在是 158.0.4370.33。
- **cmd 的 `NoDefaultCurrentDirectoryInExePath=1`**：导致 `build.cmd` 不能直接写名字调，
  必须 `.\build.cmd`；且 `pnpm` 跑 `vue-tsc`/`vite` 时 node 要在 PATH 里
  （`build.cmd` / `dev.cmd` 里已显式 set PATH）。

## ★ 双击秒退的根因（2026-11-25 查了两小时）

**现象**：签名后的 release exe 双击 0.2 秒退出，`boot.log` 空；但「以管理员身份运行」
和 `runas /trustlevel:0x20000` 都正常。

**根因**：**Windows 11 的 SmartScreen 对「非系统目录里的新签名 exe」用 AppContainer
沙箱隔离运行**。AppContainer 没有访问 `%APPDATA%` / `%LOCALAPPDATA%` 的权限，于是：
1. 写 `boot.log` → ACCESS DENIED
2. 写 WebView2 数据目录 → ACCESS DENIED
3. WebView2 初始化失败 → Rust panic → **exit code 101**

**怎么确认的**：Process Monitor 捕获到进程查询
`HKLM\System\CurrentControlSet\Control\Lsa\AnonymousAppContainerImpersonationLevelCheck`
（只有 AppContainer 进程才查这个键），以及大量 `AppData\...` 的 `ACCESS DENIED`。

**解决**：把 exe 放到 `C:\Program Files\MC Launcher\`（系统目录被 SmartScreen 信任，
不套沙箱），桌面快捷方式指向它 —— 双击正常启动，无需管理员。

**教训**：以后这类「双击秒退但管理员正常」的问题，第一件事不是查代码，
是看进程是不是被 SmartScreen/AppContainer 隔离了。


## 搁置

- 微软正版登录（2026-12-24 更新：不再搁置）—— 已注册 Azure 应用并内置公开客户端 ID；当前等待 Mojang AppID 审核（提交记录见 `docs/2026-12-24-AppID审核提交记录.md`）。公开版已移除离线/第三方登录以符合审核口径。

## 2026-11-25 代码审查 + 测试补齐

子代理 `agent-tests` 补了 **37 个单元测试**（6 个文件，`cargo test` 全绿），
`agent-review` 通读了 20 个文件约 2900 行，产出问题清单。

### 已修（严重）

| 问题 | 修法 |
|---|---|
| `java::pick_for` 兜底 `all.last()`：本机只有低版本 Java 时会返回它，**跳过自动下载**，用错 Java 跑游戏崩 | 删掉兜底，低于 required 返回 None |
| `asset_summary.failed` 从不检查：资源下载失败静默跳过，显示「安装完成」但没声音没材质 | 失败即报错并列出前 3 条 |
| NeoForge 版本用字符串排序：`21.1.100` 排在 `21.1.66` 前面，选错最新版 | 改用 `version_key` 数字段排序 |
| `open_url` 命令注入：`cmd /C start "" <url>` 直接拼外部 API 返回的 URL | 只允许 http/https + 拒绝 `& \| ^ < > % "` |
| 路径穿越：`version_id` / `loader_version` 未校验就拼路径 | 新增 `paths::validate_id`，四处命令入口全部校验 |

### 已修（中等）

- `download.rs`：sha1 为空的任务永远不跳过 → Fabric 库每次启动重下；现在按「非空文件」跳过
- `java::probe`：只取 stderr 第一行，设了 `JAVA_TOOL_OPTIONS` 时全盘判失败；改为找含 `version "` 的行
- `forge::list_neoforge_versions`：两段版本号（`1.21`）被误判为格式错；按 `21.0` 处理
- `forge::install`：重装同一版本时「目录没新增」被当成失败；改为允许已存在
- `account::remove`：删掉当前账号之前的账号时，当前账号索引漂移
- `install_version`：只看 json 存在不校验可解析，半截 JSON 会永久卡死
- `fabric::install`：远程响应里的 id 直接当目录名，补 id 校验

### 后续已补修（2026-11-27 核对代码确认）

> 这三项原先挂在下面的「没修」清单里，实际早已修好，文档漏更新。
> 派活给子代理前请先看这一节，别照旧清单重复劳动。

- **下载器重试** —— `download.rs` 已有 `FetchError::{Retryable, Fatal}` 分类 +
  `fetch_attempt`，3 次指数退避（500ms / 1s / 2s）
- **sha1 不再阻塞 tokio** —— `sha1_file_async` 走 `spawn_blocking`，32KB 流式读；
  同步版 `sha1_file` 保留但标注了「async 代码里请用异步版」
- **Java 扫描不再重复** —— `java.rs` 有 `JavaCache` + 30s TTL（`OnceLock<Mutex<..>>`），
  `java_download` 装完调 `invalidate_java_cache()`；锁中毒用 `unwrap_or_else(|p| p.into_inner())` 恢复

### 启动与下载回归（2026-12-12）

- 启动器在游戏工作目录的 `logs/` 下按版本和 PID 独占创建日志；重名时追加序号。
- 原版安装可从版本行和状态栏取消。取消后保留完整缓存，不发布新版本描述，也不串联安装加载器。
- 参数只展开原模板，值中的占位符不递归处理。资源索引在缓存复用或下载发布前校验 SHA-1、声明大小及结构。
- 在 `src-tauri` 下用 `cargo test regression_` 重跑这组回归用例。

### 游戏数据复制迁移回归（2026-12-13）

- 计划器：`cargo run --example plan_migration -- <源目录> <目标目录>`，只读，不创建目标。
- 全链路：`cargo run --example migration_pipeline -- <源目录> <暂存目录> <最终目标>`。
- 只校验：`cargo run --example migration_verify -- <源目录> <副本目录>`。
- 单测：`cargo test migration`（分类、排除、空间、嵌套、同尺寸损坏修复、发布冲突、续传）。
- 界面入口：设置 → 游戏目录 → 复制游戏数据到新目录。

### 记录了但没修（评估后收益低或改动大）

- `windows_version_string` 硬编码 Win10 版本号（要加 winreg 依赖，MC 的 Windows 规则几乎不用 os.version）
- `regex` 每次 rule 都重新编译
- `java_download` 的 zip 防护可被 `a/../../b` 绕过
- 各处 `reqwest::Client::new()` 无超时
- 游戏进程无法停止（没保存 Child 句柄）
- `${clientid}` / `${auth_xuid}` 恒空（微软账号缺 xuid）
- **1.12.2 及更早的 legacy assets 未映射到 `assets/virtual/legacy/`** —— 能启动但没声音没材质
- 暂不支持暂停；原版版本安装已支持取消
- Quilt 只在 `manifest.rs` 里能被识别成 loader 类型，**没有安装实现**（README 那行写的是「Fabric / Quilt｜✅ Fabric」，别误读成 Quilt 也做了）
