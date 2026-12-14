use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// 当前运行中的游戏进程 PID。
///
/// Java 进程一旦 spawn 就会交给等待线程，句柄拿不回来，所以只存 PID，
/// 停止时用 `taskkill /T` 连子进程一起收。
static RUNNING_PID: Mutex<Option<u32>> = Mutex::new(None);

/// 后端记录的游戏进程是否仍在运行（目录切换前互斥检查用）。
pub(crate) fn game_running() -> bool {
    RUNNING_PID
        .lock()
        .map(|p| p.is_some())
        .unwrap_or(false)
}

use crate::core::args;
use crate::core::download::{DownloadSummary, DownloadTask, Downloader};
use crate::core::forge;
use crate::core::java_download;
use crate::core::manifest;
use crate::core::natives;
use crate::core::paths;
use crate::core::prepare;
use crate::core::version;

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub stage: String,
    pub done: usize,
    pub total: usize,
}

fn emit_progress(app: &AppHandle, stage: &str, done: usize, total: usize) {
    let _ = app.emit(
        "download-progress",
        DownloadProgress {
            stage: stage.to_string(),
            done,
            total,
        },
    );
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub game_dir: String,
    pub is_default: bool,
    pub directory_revision: u64,
    pub versions: Vec<manifest::VersionInfo>,
}

#[tauri::command]
pub async fn scan_versions() -> Result<ScanResult, String> {
    let dir = paths::game_dir();
    let versions = manifest::scan_installed(&dir);
    let is_default = crate::core::config::load().game_dir.trim().is_empty();
    Ok(ScanResult {
        game_dir: dir.display().to_string(),
        is_default,
        directory_revision: crate::commands::game_dir::revision(),
        versions,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteVersion {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub release_time: String,
}

#[tauri::command]
pub async fn list_remote_versions() -> Result<Vec<RemoteVersion>, String> {
    let client = reqwest::Client::new();
    let resp = client
        .get(MANIFEST_URL)
        .send()
        .await
        .map_err(|e| format!("获取版本清单失败: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("获取版本清单失败: HTTP {}", resp.status()));
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("解析版本清单失败: {e}"))?;

    let mut out = Vec::new();
    if let Some(list) = json.get("versions").and_then(|v| v.as_array()) {
        for item in list {
            let id = item.get("id").and_then(|v| v.as_str()).unwrap_or_default();
            if id.is_empty() {
                continue;
            }
            out.push(RemoteVersion {
                id: id.to_string(),
                version_type: item
                    .get("type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("release")
                    .to_string(),
                release_time: item
                    .get("releaseTime")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
            });
        }
    }
    Ok(out)
}

async fn download_with_progress(
    app: &AppHandle,
    downloader: &Downloader,
    tasks: Vec<DownloadTask>,
    stage: &'static str,
) -> DownloadSummary {
    if tasks.is_empty() {
        return DownloadSummary::default();
    }
    emit_progress(app, stage, 0, tasks.len());

    let app_handle = app.clone();
    let last_emit = Arc::new(AtomicUsize::new(0));
    downloader
        .run_with_progress(
            tasks,
            Arc::new(move |done, total| {
                let prev = last_emit.load(Ordering::Relaxed);
                if done == total || done.saturating_sub(prev) >= 20 {
                    last_emit.store(done, Ordering::Relaxed);
                    emit_progress(&app_handle, stage, done, total);
                }
            }),
        )
        .await
}

async fn ensure_files(
    app: &AppHandle,
    game_dir: &Path,
    version_id: &str,
    version: &version::VersionJson,
) -> Result<(DownloadSummary, DownloadSummary, std::path::PathBuf), String> {
    let features: HashMap<String, bool> = HashMap::new();

    // 隔离开时 legacy 资源要落到版本目录下（resources/ 在 gameDir 里）
    let cfg = crate::core::config::load();
    let working_dir = paths::working_dir(game_dir, version_id, cfg.isolate_versions);

    let libraries_dir = game_dir.join("libraries");
    let assets_dir = game_dir.join("assets");
    let version_dir = game_dir.join("versions").join(version_id);
    let client_jar = version_dir.join(format!("{version_id}.jar"));

    let mut tasks = prepare::library_tasks(&version.libraries, &libraries_dir, &features);

    // Forge/NeoForge 不需要原版 client.jar（patched jar 已在 libraries 里），
    // 下载了反而会在 classpath 上造成 module 冲突
    let is_forge_like = version_id.to_ascii_lowercase().contains("forge");
    if !is_forge_like {
        if let Some(client) = version.downloads.as_ref().and_then(|d| d.client.as_ref()) {
            if !client.url.is_empty() {
                tasks.push(DownloadTask {
                    url: client.url.clone(),
                    sha1: client.sha1.clone(),
                    path: client_jar.clone(),
                    size: client.size,
                });
            }
        }
    }

    let downloader = Downloader::new(
        crate::core::config::load()
            .download_concurrency
            .clamp(1, 16) as usize,
    );
    let lib_summary = download_with_progress(app, &downloader, tasks, "下载库文件").await;

    if !lib_summary.failed.is_empty() {
        let detail = lib_summary
            .failed
            .iter()
            .take(3)
            .map(|(url, err)| format!("{url} -> {err}"))
            .collect::<Vec<_>>()
            .join(" | ");
        return Err(format!(
            "{} 个文件下载失败：{}",
            lib_summary.failed.len(),
            detail
        ));
    }

    let mut asset_summary = DownloadSummary::default();
    let mut game_assets = assets_dir.clone();
    if let Some(index) = &version.asset_index {
        paths::validate_id(&index.id)?;
        let index_dir = assets_dir.join("indexes");
        tokio::fs::create_dir_all(&index_dir)
            .await
            .map_err(|e| format!("创建索引目录失败: {e}"))?;
        let index_path = index_dir.join(format!("{}.json", index.id));

        let json = downloader
            .asset_index(index, &index_path, || {
                emit_progress(app, "下载资源索引", 0, 1)
            })
            .await?;
        emit_progress(app, "资源索引校验完成", 1, 1);
        let asset_tasks = prepare::asset_tasks(&json, &assets_dir);
        asset_summary = download_with_progress(app, &downloader, asset_tasks, "下载资源文件").await;

        // 1.6 之前（map_to_resources）和 1.7~1.12 的 virtual，
        // 光下 objects 是不够的——游戏按 index 里的原始路径名找文件，
        // 必须把它们复制成 resources/xxx 或 assets/virtual/<id>/xxx。
        match prepare::build_legacy_assets(&json, &assets_dir, &working_dir, &index.id) {
            Ok(Some(target)) => {
                push_log(
                    app,
                    &format!("已建立 legacy 资源映射：{}", target.display()),
                );
                game_assets = target;
            }
            Ok(None) => {}
            Err(e) => {
                push_log(app, &format!("建立 legacy 资源映射失败: {e}"));
            }
        }

        // 库下载失败会直接报错，资源下载失败以前是静默跳过的，
        // 结果就是「安装完成」但进游戏没声音没材质
        if !asset_summary.failed.is_empty() {
            let detail = asset_summary
                .failed
                .iter()
                .take(3)
                .map(|(url, err)| format!("{url} -> {err}"))
                .collect::<Vec<_>>()
                .join(" | ");
            return Err(format!(
                "{} 个资源文件下载失败（游戏可能缺声音或材质）：{}",
                asset_summary.failed.len(),
                detail
            ));
        }
    }

    Ok((lib_summary, asset_summary, game_assets))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchReport {
    pub java_path: String,
    pub java_major: u32,
    pub downloaded: usize,
    pub skipped: usize,
    pub natives_extracted: usize,
}

#[tauri::command]
pub async fn install_version(app: AppHandle, version_id: String) -> Result<usize, String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&version_id)?;
    crate::core::download::run_install(&version_id, install_files(&app, &version_id)).await
}

async fn install_files(app: &AppHandle, version_id: &str) -> Result<usize, String> {
    let game_dir = paths::game_dir();
    let version_dir = game_dir.join("versions").join(version_id);
    tokio::fs::create_dir_all(&version_dir)
        .await
        .map_err(|e| format!("创建版本目录失败: {e}"))?;

    let json_path = version_dir.join(format!("{version_id}.json"));
    // 不能只看文件在不在：上次中断可能留下半截 JSON，
    // 那种情况之后每次解析都失败，重装也修不好，所以这里必须试解析
    let need_json = match std::fs::read_to_string(&json_path) {
        Ok(text) => serde_json::from_str::<serde_json::Value>(&text).is_err(),
        Err(_) => true,
    };
    let new_json = if need_json {
        emit_progress(app, "获取版本信息", 0, 1);
        let client = reqwest::Client::new();
        let manifest: serde_json::Value = client
            .get(MANIFEST_URL)
            .send()
            .await
            .map_err(|e| format!("获取版本清单失败: {e}"))?
            .json()
            .await
            .map_err(|e| format!("解析版本清单失败: {e}"))?;

        let url = manifest
            .get("versions")
            .and_then(|v| v.as_array())
            .and_then(|arr| {
                arr.iter()
                    .find(|item| item.get("id").and_then(|i| i.as_str()) == Some(version_id))
            })
            .and_then(|item| item.get("url"))
            .and_then(|u| u.as_str())
            .ok_or_else(|| format!("版本清单里找不到 {version_id}"))?
            .to_string();

        let bytes = client
            .get(&url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| format!("下载版本 JSON 失败: {e}"))?
            .bytes()
            .await
            .map_err(|e| format!("读取版本 JSON 失败: {e}"))?;
        emit_progress(app, "获取版本信息", 1, 1);
        Some(bytes)
    } else {
        None
    };

    let version = if let Some(bytes) = &new_json {
        let meta = serde_json::from_slice(bytes).map_err(|e| format!("解析版本 JSON 失败: {e}"))?;
        version::resolve_parents(&game_dir, version_id, meta)?
    } else {
        version::load_resolved(&game_dir, version_id)?
    };
    let (lib_summary, asset_summary, _) = ensure_files(app, &game_dir, version_id, &version).await?;
    // 同步处理 legacy 资源期间也可能收到取消；在最后一次提交之前交还执行权。
    tokio::task::yield_now().await;
    // 扫描器以版本 JSON 为已安装标志。取消时保留已校验的缓存，但不发布新版本。
    if let Some(bytes) = new_json {
        crate::core::download::publish(&json_path, &bytes)
            .map_err(|e| format!("写入版本 JSON 失败: {e}"))?;
    }
    emit_progress(app, "安装完成", 1, 1);
    Ok(lib_summary.downloaded + asset_summary.downloaded)
}

#[tauri::command]
pub async fn install_fabric(app: AppHandle, game_version: String) -> Result<String, String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&game_version)?;
    let game_dir = paths::game_dir();

    emit_progress(&app, "获取 Fabric 版本", 0, 1);
    let loaders = crate::core::fabric::list_loaders(&game_version).await?;
    let loader = loaders
        .iter()
        .find(|l| l.stable)
        .or_else(|| loaders.first())
        .ok_or_else(|| format!("{game_version} 没有可用的 Fabric 加载器"))?
        .clone();
    emit_progress(&app, "获取 Fabric 版本", 1, 1);

    push_log(&app, &format!("准备安装 Fabric {}（{game_version}）", loader.version));

    let id = crate::core::fabric::install(&game_dir, &game_version, &loader.version).await?;
    push_log(&app, &format!("Fabric 配置已写好：{id}"));
    Ok(id)
}

#[tauri::command]
pub async fn install_quilt(app: AppHandle, game_version: String) -> Result<String, String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&game_version)?;
    let game_dir = paths::game_dir();

    emit_progress(&app, "获取 Quilt 版本", 0, 1);
    let loaders = crate::core::quilt::list_loaders(&game_version).await?;
    let loader = loaders
        .iter()
        .find(|l| l.stable)
        .or_else(|| loaders.first())
        .ok_or_else(|| format!("{game_version} 没有可用的 Quilt 加载器"))?
        .clone();
    emit_progress(&app, "获取 Quilt 版本", 1, 1);

    push_log(
        &app,
        &format!("准备安装 Quilt {}（{game_version}）", loader.version),
    );

    let id = crate::core::quilt::install(&game_dir, &game_version, &loader.version).await?;
    push_log(&app, &format!("Quilt 配置已写好：{id}"));
    Ok(id)
}

fn push_log(app: &AppHandle, message: &str) {
    let _ = app.emit(
        "launcher-log",
        serde_json::json!({ "message": message }),
    );
}

#[tauri::command]
pub async fn list_forge_versions(game_version: String) -> Result<forge::LoaderVersions, String> {
    forge::list_forge_versions(&game_version).await
}

#[tauri::command]
pub async fn list_neoforge_versions(
    game_version: String,
) -> Result<forge::LoaderVersions, String> {
    forge::list_neoforge_versions(&game_version).await
}

#[tauri::command]
pub async fn install_forge(
    app: AppHandle,
    game_version: String,
    loader_version: String,
    neoforge: bool,
) -> Result<String, String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&game_version)?;
    paths::validate_id(&loader_version)?;
    let game_dir = paths::game_dir();
    forge::install(&app, &game_dir, &game_version, &loader_version, neoforge).await
}

#[tauri::command]
pub async fn launch_game(
    app: AppHandle,
    version_id: String,
    server: Option<String>,
) -> Result<LaunchReport, String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&version_id)?;
    let game_dir = paths::game_dir();
    let version = version::load_resolved(&game_dir, &version_id)?;
    // Java 8 的 classpath/native 路径在含非 ASCII 的路径下会失效（ANSI 编码坑），
    // 游戏目录在中文用户名下时用 ASCII junction 指向它，后面的下载/参数都用 junction 路径。
    let required_java = version
        .java_version
        .as_ref()
        .and_then(|j| j.major_version)
        .unwrap_or(8);
    let game_dir = if required_java <= 8 {
        crate::core::paths::ensure_ascii_game_link(&game_dir)?
    } else {
        game_dir
    };
    let (lib_summary, asset_summary, game_assets_dir) =
        ensure_files(&app, &game_dir, &version_id, &version).await?;
    let features: HashMap<String, bool> = HashMap::new();

    let libraries_dir = game_dir.join("libraries");
    let assets_dir = game_dir.join("assets");
    let version_dir = game_dir.join("versions").join(&version_id);

    // 版本隔离：开着就把 --gameDir 指到 versions/<id>/，mods/saves/config 各版本独立
    let config = crate::core::config::load();
    let working_dir = paths::working_dir(&game_dir, &version_id, config.isolate_versions);
    if config.isolate_versions {
        if let Err(e) = paths::ensure_isolated_dirs(&working_dir) {
            push_log(
                &app,
                &format!("创建隔离目录失败（{e}），退回全局目录"),
            );
        }
    }
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    let is_forge_like = version_id.to_ascii_lowercase().contains("forge");

    emit_progress(&app, "解压 natives", 0, 1);
    let natives_dir = version_dir.join("natives");
    let natives_extracted =
        natives::extract_natives(&version.libraries, &libraries_dir, &natives_dir)?;
    emit_progress(&app, "解压 natives", 1, 1);

    emit_progress(&app, "检测 Java", 0, 1);
    let required = version
        .java_version
        .as_ref()
        .and_then(|j| j.major_version)
        .unwrap_or(8);

    let java_info = match java_download::select_java(required) {
        Some(found) => found,
        None => {
            // 本地没有匹配的版本（老版本必须精确匹配），自动下一个
            emit_progress(&app, &format!("准备 Java {required}"), 0, 0);
            java_download::ensure_java(&app, required).await?
        }
    };
    emit_progress(&app, "检测 Java", 1, 1);

    let classpath = args::build_classpath(
        &version,
        &libraries_dir,
        if is_forge_like {
            None
        } else {
            Some(client_jar.as_path())
        },
        &features,
    );
    let cp = args::classpath_string(&classpath);

    let mut jvm_args = version
        .arguments
        .as_ref()
        .map(|a| args::collect_args(&a.jvm, &features))
        .unwrap_or_default();
    jvm_args.push("-Djava.library.path=${natives_directory}".into());

    // 第三方验证（authlib-injector）：注入 javaagent，拦截认证请求转发到私服/皮肤站
    if !config.authlib_server.trim().is_empty() {
        let server = config.authlib_server.trim();
        crate::core::authlib::validate_server(server)?;
        emit_progress(&app, "准备 authlib-injector", 0, 1);
        let jar = crate::core::authlib::ensure_jar(&app).await?;
        jvm_args.push(format!("-javaagent:{}={}", jar.display(), server));
        push_log(&app, &format!("已注入第三方验证：{server}"));
        emit_progress(&app, "准备 authlib-injector", 1, 1);
    }

    let mut final_jvm = {
        let vars = args::jvm_vars(&natives_dir, &libraries_dir, &cp);
        args::expand(&jvm_args, &vars)
    };
    if !final_jvm.iter().any(|a| a == "-cp" || a == "-classpath") {
        final_jvm.push("-cp".into());
        final_jvm.push(cp.clone());
    }

    let raw_game_args = version
        .arguments
        .as_ref()
        .map(|a| args::collect_args(&a.game, &features))
        .unwrap_or_else(|| args::split_legacy(version.legacy_arguments.as_deref().unwrap_or("")));

    let index_id = version
        .asset_index
        .as_ref()
        .map(|i| i.id.clone())
        .or_else(|| version.assets.clone())
        .unwrap_or_else(|| "legacy".into());

    let account = crate::core::account::current_account();
    let (username, uuid, access_token, user_type) = match &account {
        Some(a) => (
            a.username.clone(),
            a.uuid.clone(),
            a.access_token.clone(),
            a.user_type.clone(),
        ),
        None => (
            "Player".to_string(),
            "00000000000000000000000000000000".to_string(),
            "0".to_string(),
            "legacy".to_string(),
        ),
    };

    // 快照/旧版要把自己的 type 传下去，别一律当 release
    let version_type = if version.version_type.is_empty() {
        "release".to_string()
    } else {
        version.version_type.clone()
    };

    // 有索引时复用已验证的映射结果，不再从磁盘读第二份未经验证的 JSON。
    // 只有旧版描述未附 assetIndex 时才尝试从本地 assets 名称恢复映射。
    let game_assets_dir = if version.asset_index.is_some() {
        game_assets_dir
    } else {
        let index_path = assets_dir.join("indexes").join(format!("{index_id}.json"));
        let legacy = std::fs::read_to_string(&index_path)
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|j| {
                prepare::build_legacy_assets(&j, &assets_dir, &working_dir, &index_id)
                    .ok()
                    .flatten()
            });
        legacy.unwrap_or_else(|| assets_dir.clone())
    };

    let game_vars = args::game_vars(
        &version_id,
        &working_dir,
        &assets_dir,
        &game_assets_dir,
        &index_id,
        &username,
        &uuid,
        &access_token,
        &user_type,
        &version_type,
    );
    let mut game_args = args::expand(&raw_game_args, &game_vars);
    if let Some(addr) = server.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let (host, port) = crate::core::args::parse_server_address(addr)?;
        game_args.push("--server".into());
        game_args.push(host.clone());
        game_args.push("--port".into());
        game_args.push(port.to_string());
        push_log(&app, &format!("直连服务器：{host}:{port}"));
    }

    emit_progress(&app, "启动游戏", 0, 1);

    // 强制 UTF-8 输出，否则 Windows 控制台编码会让中文日志变成乱码。
    // Java 8~18 认 sun.stdout.encoding，Java 19+ 认 stdout.encoding，两个都塞。
    if !final_jvm.iter().any(|a| a.starts_with("-Dfile.encoding")) {
        final_jvm.push("-Dfile.encoding=UTF-8".into());
        final_jvm.push("-Dsun.stdout.encoding=UTF-8".into());
        final_jvm.push("-Dsun.stderr.encoding=UTF-8".into());
        final_jvm.push("-Dstdout.encoding=UTF-8".into());
        final_jvm.push("-Dstderr.encoding=UTF-8".into());
    }

    let mut cmd = std::process::Command::new(&java_info.path);
    cmd.args(&final_jvm);
    cmd.arg(&version.main_class);
    cmd.args(&game_args);
    cmd.current_dir(&working_dir);
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // 不弹黑窗，日志走管道进启动器
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|e| format!("启动 Java 失败: {e}"))?;
    emit_progress(&app, "启动游戏", 1, 1);

    // 记下 PID，前端才能「停止游戏」。child 会被 move 进下面的等待线程，
    // 所以这里先把 id 提出来存进全局。
    let game_pid = child.id();
    if let Ok(mut guard) = RUNNING_PID.lock() {
        *guard = Some(game_pid);
    }

    // stdout 和 stderr 共用同一把锁，防止一行内容被另一条流截断。
    let log_file = match open_game_log(&working_dir, &version_id, game_pid) {
        Ok((path, file)) => {
            push_log(&app, &format!("游戏日志：{}", path.display()));
            Some(Arc::new(Mutex::new(file)))
        }
        Err(e) => {
            push_log(&app, &format!("创建游戏日志失败，仅显示实时日志：{e}"));
            None
        }
    };

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    if let Some(stdout) = stdout {
        let app_handle = app.clone();
        let log_file = log_file.clone();
        std::thread::spawn(move || {
            pump_stream(app_handle, stdout, log_file);
        });
    }
    if let Some(stderr) = stderr {
        let app_handle = app.clone();
        let log_file = log_file.clone();
        std::thread::spawn(move || {
            pump_stream(app_handle, stderr, log_file);
        });
    }

    // 等游戏退出，把退出码告诉前端
    let app_handle = app.clone();
    let version_name = version_id.clone();
    std::thread::spawn(move || {
        let status = child.wait();
        let code = match status {
            Ok(s) => s.code().unwrap_or(-1),
            Err(_) => -1,
        };
        // 进程没了就把全局记录清掉，否则「停止游戏」会打一个不存在的 PID
        if let Ok(mut guard) = RUNNING_PID.lock() {
            if *guard == Some(game_pid) {
                *guard = None;
            }
        }
        let _ = app_handle.emit(
            "game-exit",
            serde_json::json!({ "version": version_name, "code": code }),
        );
    });

    Ok(LaunchReport {
        java_path: java_info.path.clone(),
        java_major: java_info.major,
        downloaded: lib_summary.downloaded + asset_summary.downloaded,
        skipped: lib_summary.skipped + asset_summary.skipped,
        natives_extracted,
    })
}

fn open_game_log(
    working_dir: &Path,
    version: &str,
    pid: u32,
) -> std::io::Result<(std::path::PathBuf, std::fs::File)> {
    let dir = working_dir.join("logs");
    std::fs::create_dir_all(&dir)?;
    // version 已由 launch_game 校验。PID 可能复用，独占创建防止覆盖历史记录。
    let base = format!("launcher-{version}-{pid}");
    let mut path = dir.join(format!("{base}.log"));
    let mut suffix = 0u64;
    loop {
        match std::fs::File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                suffix += 1;
                path = dir.join(format!("{base}-{suffix}.log"));
            }
            Err(e) => return Err(e),
        }
    }
}

/// 逐行读子进程输出，推给前端并写文件
fn pump_stream<R: std::io::Read + Send + 'static>(
    app: AppHandle,
    stream: R,
    file: Option<Arc<Mutex<std::fs::File>>>,
) {
    use std::io::Write;

    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        if let Some(file) = &file {
            let mut f = file.lock().unwrap_or_else(|e| e.into_inner());
            let _ = writeln!(f, "{line}");
        }
        let _ = app.emit("game-log", serde_json::json!({ "line": line }));
    }
}

// ── 游戏进程控制 ──

/// 当前有没有游戏在跑（前端用来决定按钮显示"启动"还是"停止"）
#[tauri::command]
pub fn running_game_pid() -> Option<u32> {
    RUNNING_PID.lock().ok().and_then(|g| *g)
}

/// 停止正在运行的游戏。
///
/// 用 	askkill /T 连子进程一起杀——Java 本身通常不派生子进程，
/// 但某些模组（比如带独立进程的辅助工具）会，/T 更稳。
#[tauri::command]
pub fn stop_game() -> Result<(), String> {
    let pid = RUNNING_PID
        .lock()
        .ok()
        .and_then(|g| *g)
        .ok_or_else(|| "当前没有运行中的游戏".to_string())?;

    let output = std::process::Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .output()
        .map_err(|e| format!("调用 taskkill 失败: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "停止游戏失败：{}",
            if stderr.trim().is_empty() { stdout.trim() } else { stderr.trim() }
        ));
    }

    // 进程已经是死的了，先清掉记录；等待线程稍后也会再清一次（幂等）
    if let Ok(mut guard) = RUNNING_PID.lock() {
        *guard = None;
    }
    Ok(())
}

// ── 版本删除 ──

/// 删除一个版本。
///
/// 隔离模式下 `versions/<id>/` 里可能有 mods、saves、配置，
/// 这些会**一起删掉**——前端必须先弹确认框说清楚。
#[tauri::command]
pub fn delete_version(app: AppHandle, version_id: String) -> Result<(), String> {
    crate::core::migration_task::ensure_not_running()?;
    paths::validate_id(&version_id)?;

    // 有游戏在跑就一律不许删，避免删到正在读的文件
    if running_game_pid().is_some() {
        return Err("有游戏正在运行，先停止再删除版本".into());
    }

    let game_dir = paths::game_dir();
    let dir = game_dir.join("versions").join(&version_id);
    if !dir.exists() {
        return Err(format!("版本 {version_id} 不存在"));
    }

    // 兜底：解析成真实路径后必须仍在 versions 目录**里面**
    let canonical = dir
        .canonicalize()
        .map_err(|e| format!("解析版本目录失败: {e}"))?;
    let versions_root = game_dir
        .join("versions")
        .canonicalize()
        .map_err(|e| format!("解析 versions 目录失败: {e}"))?;
    if canonical == versions_root || !canonical.starts_with(&versions_root) {
        return Err("拒绝删除：目标不在 versions 目录内".into());
    }

    std::fs::remove_dir_all(&canonical).map_err(|e| format!("删除版本目录失败: {e}"))?;
    push_log(&app, &format!("已删除版本 {version_id}"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn regression_shared_log_dir_preserves_parallel_runs() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/test-temp")
            .join(format!("parallel-logs-{}", std::process::id()));
        let (a, mut first) = open_game_log(&root, "1.21", 101).unwrap();
        first.write_all(b"first").unwrap();
        let (b, mut second) = open_game_log(&root, "26.2", 102).unwrap();
        second.write_all(b"second").unwrap();
        first.write_all(b" still running").unwrap();
        drop((first, second));
        let (c, third) = open_game_log(&root, "1.21", 101).unwrap();
        drop(third);
        let contents = (
            std::fs::read_to_string(&a).unwrap(),
            std::fs::read_to_string(&b).unwrap(),
        );
        std::fs::remove_dir_all(&root).unwrap();
        assert_ne!(a, b);
        assert_ne!(a, c, "PID 复用不能截断旧日志");
        assert_eq!(contents, ("first still running".into(), "second".into()));
    }
}
