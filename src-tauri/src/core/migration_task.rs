//! 游戏数据复制迁移：后台复制任务（提交二）。
//!
//! 复制到目标卷上的独立暂存目录 .mc-migration-<id>，完成后由提交三负责校验、
//! 发布正式目录并切换。任务状态持久化在启动器目录，异常退出后可以恢复。
//!
//! 第一版用单线程顺序复制：机械硬盘上 2 个线程以上反而更慢，而且进度、取消、
//! 空间检查都简单可控。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::core::migration::{self, Selection};
use crate::core::paths;

const STAGING_PREFIX: &str = ".mc-migration-";
const EVENT: &str = "migration-progress";
/// 分块大小：1 MiB，取消检查挂在块边界上。
const CHUNK: usize = 1024 * 1024;
const PROGRESS_EVERY_MS: u128 = 200;
const PERSIST_EVERY_MS: u128 = 2000;
const PERSIST_EVERY_FILES: u64 = 64;
/// 复制过程中每写这么多字节复核一次剩余空间。
const SPACE_RECHECK_BYTES: u64 = 256 * 1024 * 1024;
/// 复制期间给目标盘留的最低余量。
const SPACE_FLOOR_BYTES: u64 = 128 * 1024 * 1024;

static SEQ: AtomicU64 = AtomicU64::new(1);
static ACTIVE: Mutex<Option<Arc<TaskHandle>>> = Mutex::new(None);

/* ── 状态 ── */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Copying,
    /// 校验中（复制已完成，正在比对源与副本内容）。
    Verifying,
    /// 副本已校验并发布，等待切换；切换失败也停在这里，可重试。
    Ready,
    /// 已切换到新目录。
    Completed,
    /// 旧版本状态，兼容历史任务记录。
    Copied,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskStatus {
    pub id: String,
    pub phase: Phase,
    pub source_dir: String,
    pub target_dir: String,
    pub staging_dir: String,
    pub total_files: u64,
    pub done_files: u64,
    pub total_bytes: u64,
    pub done_bytes: u64,
    pub percent: u32,
    pub current: String,
    pub message: String,
    pub error: Option<String>,
    pub can_resume: bool,
    /// 复制校验完成后是否自动切换目录。
    pub auto_switch: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationSelection {
    pub logs: bool,
    pub runtime: bool,
    pub unknown: bool,
}

impl From<MigrationSelection> for Selection {
    fn from(value: MigrationSelection) -> Self {
        Selection {
            logs: value.logs,
            runtime: value.runtime,
            unknown: value.unknown,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PersistedTask {
    id: String,
    phase: Phase,
    source_dir: String,
    target_dir: String,
    staging_dir: String,
    selection: MigrationSelection,
    total_files: u64,
    done_files: u64,
    total_bytes: u64,
    done_bytes: u64,
    started_at: u64,
    message: String,
    #[serde(default)]
    auto_switch: bool,
}

struct TaskHandle {
    status: Mutex<TaskStatus>,
    cancel: AtomicBool,
}

impl TaskHandle {
    fn snapshot(&self) -> TaskStatus {
        self.status
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn update<F: FnOnce(&mut TaskStatus)>(&self, f: F) {
        let mut guard = self.status.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut guard);
        guard.percent = match guard.phase {
            Phase::Verifying => {
                if guard.total_files == 0 {
                    0
                } else {
                    ((guard.done_files as u128 * 100) / guard.total_files as u128).min(100) as u32
                }
            }
            _ => {
                if guard.total_bytes == 0 {
                    0
                } else {
                    ((guard.done_bytes as u128 * 100) / guard.total_bytes as u128).min(100) as u32
                }
            }
        };
    }
}

fn active() -> Option<Arc<TaskHandle>> {
    ACTIVE.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn set_active(handle: Option<Arc<TaskHandle>>) {
    *ACTIVE.lock().unwrap_or_else(|e| e.into_inner()) = handle;
}

/* ── 命令入口 ── */

pub fn start(
    app: AppHandle,
    target: &str,
    selection: MigrationSelection,
    auto_switch: bool,
) -> Result<TaskStatus, String> {
    if active().is_some() {
        return Err("已有迁移任务在进行".into());
    }
    let source = paths::game_dir();
    if !source.exists() {
        return Err(format!("当前游戏目录不存在：{}", source.display()));
    }

    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("请选择目标目录".into());
    }
    let target_path = PathBuf::from(trimmed);
    if !target_path.is_absolute() {
        return Err("目标目录必须是绝对路径".into());
    }
    let Some(parent) = target_path.parent() else {
        return Err("目标目录无效".into());
    };
    if !parent.exists() {
        return Err("目标目录的上级目录不存在".into());
    }
    if target_path.exists() {
        let empty = std::fs::read_dir(&target_path)
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);
        if !empty {
            return Err("目标目录不是空的（第一版不支持合并或覆盖）".into());
        }
    }

    let source_str = migration::strip_verbatim(migration::comparable(&source))
        .display()
        .to_string();
    let target_str = migration::strip_verbatim(migration::comparable(&target_path))
        .display()
        .to_string();
    if migration::is_within(&target_str, &source_str)
        || migration::is_within(&source_str, &target_str)
    {
        return Err("目标目录不能与当前游戏目录互相包含".into());
    }

    let collect = migration::collect_files(&source, selection.into())?;
    if collect.files.is_empty() {
        return Err("当前游戏目录没有可复制的文件".into());
    }
    let free = migration::free_bytes(&target_path);
    if free > 0 && collect.total_bytes + SPACE_FLOOR_BYTES > free {
        return Err(format!(
            "目标磁盘空间不足：需要约 {}，可用 {}",
            human_bytes(collect.total_bytes + SPACE_FLOOR_BYTES),
            human_bytes(free)
        ));
    }

    let id = new_id();
    let staging = parent.join(format!("{STAGING_PREFIX}{id}"));
    std::fs::create_dir_all(&staging).map_err(|e| format!("创建暂存目录失败：{e}"))?;

    let status = TaskStatus {
        id: id.clone(),
        phase: Phase::Copying,
        source_dir: source_str,
        target_dir: target_str,
        staging_dir: staging.display().to_string(),
        total_files: collect.files.len() as u64,
        done_files: 0,
        total_bytes: collect.total_bytes,
        done_bytes: 0,
        percent: 0,
        current: String::new(),
        message: "复制中".into(),
        error: None,
        can_resume: false,
        auto_switch,
    };

    let handle = Arc::new(TaskHandle {
        status: Mutex::new(status.clone()),
        cancel: AtomicBool::new(false),
    });
    set_active(Some(handle.clone()));
    persist(&status, selection)?;

    spawn_copy(app, handle, source, target_path, staging, selection, auto_switch);
    Ok(status)
}

pub fn status() -> Option<TaskStatus> {
    if let Some(handle) = active() {
        return Some(handle.snapshot());
    }
    load_latest().map(|task| {
        // 磁盘上记录的任务停在复制/校验阶段，说明上次是异常退出（强关、崩溃）：
        // 内存里已经没有工作线程了，不能继续显示「复制中」，要提示可恢复。
        let interrupted = matches!(task.phase, Phase::Copying | Phase::Verifying);
        let phase = if interrupted {
            Phase::Cancelled
        } else {
            task.phase
        };
        let message = if interrupted {
            "上次迁移未完成，可继续或清理".to_string()
        } else {
            task.message.clone()
        };
        TaskStatus {
        id: task.id,
        phase,
        source_dir: task.source_dir,
        target_dir: task.target_dir,
        staging_dir: task.staging_dir,
        total_files: task.total_files,
        done_files: task.done_files,
        total_bytes: task.total_bytes,
        done_bytes: task.done_bytes,
        percent: if task.total_bytes == 0 {
            0
        } else {
            ((task.done_bytes as u128 * 100) / task.total_bytes as u128).min(100) as u32
        },
        current: String::new(),
        message,
        error: None,
        can_resume: matches!(
            phase,
            Phase::Copying | Phase::Verifying | Phase::Cancelled | Phase::Failed
        ),
        auto_switch: task.auto_switch,
        }
    })
}

pub fn cancel() -> Result<TaskStatus, String> {
    let Some(handle) = active() else {
        return Err("没有正在进行的迁移任务".into());
    };
    handle.cancel.store(true, Ordering::Relaxed);
    handle.update(|s| s.message = "正在停止…".into());
    Ok(handle.snapshot())
}

pub fn resume(app: AppHandle) -> Result<TaskStatus, String> {
    if active().is_some() {
        return Err("已有迁移任务在进行".into());
    }
    let Some(task) = load_latest() else {
        return Err("没有可恢复的迁移任务".into());
    };
    if !matches!(
        task.phase,
        Phase::Copying | Phase::Cancelled | Phase::Failed
    ) {
        return Err("上次任务已经完成，不需要恢复".into());
    }

    let source = paths::game_dir();
    let source_str = migration::strip_verbatim(migration::comparable(&source))
        .display()
        .to_string();
    if source_str != task.source_dir {
        return Err("当前游戏目录与任务记录不一致，请重新开始迁移".into());
    }
    let staging = PathBuf::from(&task.staging_dir);
    if !staging.exists() {
        return Err("暂存目录已不存在，无法恢复，请重新开始迁移".into());
    }
    let target = PathBuf::from(&task.target_dir);
    if target.exists() {
        let empty = std::fs::read_dir(&target)
            .map(|mut entries| entries.next().is_none())
            .unwrap_or(false);
        if !empty {
            return Err("目标目录已被占用，请先确认后重新开始".into());
        }
    }

    let status = TaskStatus {
        id: task.id.clone(),
        phase: Phase::Copying,
        source_dir: task.source_dir.clone(),
        target_dir: task.target_dir.clone(),
        staging_dir: task.staging_dir.clone(),
        total_files: task.total_files,
        done_files: task.done_files,
        total_bytes: task.total_bytes,
        done_bytes: task.done_bytes,
        percent: 0,
        current: String::new(),
        message: "继续复制".into(),
        error: None,
        can_resume: false,
        auto_switch: task.auto_switch,
    };

    let handle = Arc::new(TaskHandle {
        status: Mutex::new(status.clone()),
        cancel: AtomicBool::new(false),
    });
    set_active(Some(handle.clone()));
    persist(&status, task.selection)?;

    spawn_copy(app, handle, source, target, staging, task.selection, task.auto_switch);
    Ok(status)
}

/// 用户确认后清理本次任务创建的未完成副本。条件严格，宁可拒绝也不误删。
pub fn discard() -> Result<(), String> {
    if active().is_some() {
        return Err("任务还在进行，先停止再清理".into());
    }
    let Some(task) = load_latest() else {
        return Err("没有可清理的迁移任务".into());
    };
    if !matches!(
        task.phase,
        Phase::Copying | Phase::Cancelled | Phase::Failed
    ) {
        return Err("任务已完成，不需要清理未完成副本".into());
    }
    let staging = PathBuf::from(&task.staging_dir);
    let target = PathBuf::from(&task.target_dir);
    let Some(parent) = target.parent() else {
        return Err("任务记录里的目标目录无效".into());
    };
    let expected = parent.join(format!("{STAGING_PREFIX}{}", task.id));
    if staging != expected {
        return Err("暂存目录与任务记录不一致，拒绝自动清理".into());
    }
    let current = migration::comparable(&paths::game_dir()).display().to_string();
    if migration::is_within(&staging.display().to_string(), &current) {
        return Err("暂存目录位于当前游戏目录内，拒绝自动清理".into());
    }
    let task_dir = task_dir(&task.id);
    if staging.exists() {
        std::fs::remove_dir_all(&staging).map_err(|e| format!("清理暂存目录失败：{e}"))?;
    }
    let _ = std::fs::remove_dir_all(task_dir);
    Ok(())
}

/* ── 复制执行 ── */

fn spawn_copy(
    app: AppHandle,
    handle: Arc<TaskHandle>,
    source: PathBuf,
    target: PathBuf,
    staging: PathBuf,
    selection: MigrationSelection,
    auto_switch: bool,
) {
    std::thread::spawn(move || {
        let cancel_handle = handle.clone();
        let cancel = move || cancel_handle.cancel.load(Ordering::Relaxed);
        run_pipeline(
            &app, &handle, &source, &target, &staging, selection, auto_switch, &cancel,
        );
        set_active(None);
    });
}

/// 复制 → 校验 → 发布 →（可选）切换，整条链都在后台线程里跑。
fn run_pipeline(
    app: &AppHandle,
    handle: &Arc<TaskHandle>,
    source: &Path,
    target: &Path,
    staging: &Path,
    selection: MigrationSelection,
    auto_switch: bool,
    cancel: &dyn Fn() -> bool,
) {
    // 1) 复制
    let copy_result = {
        let progress_handle = handle.clone();
        let progress_app = app.clone();
        let mut last_persist = Instant::now();
        let callback = move |done_files: u64, done_bytes: u64, current: &str| {
            progress_handle.update(|s| {
                s.done_files = done_files;
                s.done_bytes = done_bytes;
                s.current = current.to_string();
            });
            emit(&progress_app, &progress_handle);
            if last_persist.elapsed().as_millis() >= PERSIST_EVERY_MS
                || (done_files > 0 && done_files % PERSIST_EVERY_FILES == 0)
            {
                let _ = persist_current(&progress_handle, selection);
                last_persist = Instant::now();
            }
        };
        copy_into(source, staging, selection.into(), cancel, callback)
    };
    let (copied_files, copied_bytes) = match copy_result {
        Ok(value) => value,
        Err(err) => return finish_failure(app, handle, selection, "复制失败", err),
    };
    handle.update(|s| {
        s.done_files = copied_files;
        s.done_bytes = copied_bytes;
        s.phase = Phase::Verifying;
        s.message = "完整性校验中".into();
        s.current = String::new();
    });
    emit(app, handle);
    let _ = persist_current(handle, selection);

    // 2) 校验
    let verify_result = {
        let progress_handle = handle.clone();
        let progress_app = app.clone();
        let mut last_persist = Instant::now();
        let mut callback = move |done: u64, total: u64, current: &str| {
            progress_handle.update(|s| {
                s.done_files = done;
                s.total_files = total;
                s.current = current.to_string();
            });
            emit(&progress_app, &progress_handle);
            if last_persist.elapsed().as_millis() >= PERSIST_EVERY_MS {
                let _ = persist_current(&progress_handle, selection);
                last_persist = Instant::now();
            }
        };
        verify_into(source, staging, selection.into(), cancel, &mut callback)
    };
    let report = match verify_result {
        Ok(report) => report,
        Err(err) => return finish_failure(app, handle, selection, "校验失败", err),
    };
    handle.update(|s| {
        s.done_files = report.checked;
        s.message = if report.recopied > 0 {
            format!("校验完成（重拷 {} 个文件），正在发布", report.recopied)
        } else {
            "校验完成，正在发布".into()
        };
        s.current = String::new();
    });
    emit(app, handle);

    // 3) 发布
    if let Err(err) = publish(staging, target) {
        return finish_failure(app, handle, selection, "发布失败", err);
    }

    // 4) 切换
    if auto_switch {
        match crate::commands::game_dir::switch_inner(Some(target.to_string_lossy().to_string())) {
            Ok(_) => handle.update(|s| {
                s.phase = Phase::Completed;
                s.message = "迁移完成".into();
                s.can_resume = false;
                s.error = None;
            }),
            Err(err) => {
                let detail = format!("副本已就绪，但切换失败：{err}");
                handle.update(|s| {
                    s.phase = Phase::Ready;
                    s.message = detail;
                    s.error = Some(err);
                    s.can_resume = true;
                });
            }
        }
    } else {
        handle.update(|s| {
            s.phase = Phase::Ready;
            s.message = "副本已就绪，可以切换".into();
            s.can_resume = true;
            s.error = None;
        });
    }
    let _ = persist_current(handle, selection);
    emit(app, handle);
}

fn finish_failure(
    app: &AppHandle,
    handle: &TaskHandle,
    selection: MigrationSelection,
    stage: &str,
    err: String,
) {
    let cancelled = err == "cancelled";
    let detail = err.clone();
    handle.update(|s| {
        if cancelled {
            s.phase = Phase::Cancelled;
            s.message = "已停止，可继续".into();
            s.can_resume = true;
            s.error = None;
        } else {
            s.phase = Phase::Failed;
            s.message = format!("{stage}：{detail}");
            s.can_resume = true;
            s.error = Some(detail);
        }
    });
    let _ = persist_current(handle, selection);
    emit(app, handle);
}

/// 复制主体：可测试（不依赖 AppHandle）。
pub fn copy_into<F>(
    source: &Path,
    staging: &Path,
    selection: Selection,
    cancel: &dyn Fn() -> bool,
    mut on_progress: F,
) -> Result<(u64, u64), String>
where
    F: FnMut(u64, u64, &str),
{
    let collect = migration::collect_files(source, selection)?;
    for dir in &collect.dirs {
        std::fs::create_dir_all(staging.join(dir))
            .map_err(|e| format!("创建目录失败 {}：{e}", dir))?;
    }

    let total = collect.files.len() as u64;
    let mut done_files = 0u64;
    let mut done_bytes = 0u64;
    let mut last_emit = Instant::now();
    let mut checked_bytes = 0u64;

    for file in &collect.files {
        if cancel() {
            return Err("cancelled".into());
        }
        let dst = staging.join(&file.rel);
        if let Ok(meta) = std::fs::metadata(&dst) {
            if meta.len() == file.size {
                // 已复制且大小一致：直接复用（提交三会再做内容校验）
                done_files += 1;
                done_bytes += file.size;
                continue;
            }
            let _ = std::fs::remove_file(&dst);
        }
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("创建目录失败 {}：{e}", parent.display()))?;
        }
        copy_file(&source.join(&file.rel), &dst, cancel)?;
        done_files += 1;
        done_bytes += file.size;

        if done_bytes.saturating_sub(checked_bytes) >= SPACE_RECHECK_BYTES {
            checked_bytes = done_bytes;
            let now_free = migration::free_bytes(staging);
            if now_free > 0 && now_free < SPACE_FLOOR_BYTES {
                return Err(format!(
                    "目标磁盘空间不足（剩余 {}），已停止写入",
                    human_bytes(now_free)
                ));
            }
        }

        if last_emit.elapsed().as_millis() >= PROGRESS_EVERY_MS || file.size >= 4 * CHUNK as u64 {
            on_progress(done_files, done_bytes, &file.rel);
            last_emit = Instant::now();
        }
    }
    on_progress(done_files, done_bytes, "");
    let _ = total;
    Ok((done_files, done_bytes))
}

/* ── 校验、发布与切换重试 ── */

#[derive(Debug, Default)]
pub struct VerifyReport {
    pub checked: u64,
    pub recopied: u64,
}

/// 全量内容校验：源与副本逐文件比 SHA-1，不一致就重拷一次再比。
///
/// 只比大小不够——同尺寸损坏（断电、坏扇区）在复制阶段看不出来。
pub fn verify_into<F>(
    source: &Path,
    staging: &Path,
    selection: Selection,
    cancel: &dyn Fn() -> bool,
    on_progress: &mut F,
) -> Result<VerifyReport, String>
where
    F: FnMut(u64, u64, &str),
{
    let collect = migration::collect_files(source, selection)?;
    let total = collect.files.len() as u64;
    let mut report = VerifyReport::default();
    let mut last_emit = Instant::now();
    for file in &collect.files {
        if cancel() {
            return Err("cancelled".into());
        }
        let src = source.join(&file.rel);
        let dst = staging.join(&file.rel);
        let src_hash = crate::core::download::sha1_file(&src)
            .ok_or_else(|| format!("读取源文件失败：{}", file.rel))?;
        let dst_hash = if dst.exists() {
            crate::core::download::sha1_file(&dst)
        } else {
            None
        };
        if dst_hash.as_deref() != Some(src_hash.as_str()) {
            if let Some(parent) = dst.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("创建目录失败 {}：{e}", parent.display()))?;
            }
            copy_file(&src, &dst, cancel)?;
            let again = crate::core::download::sha1_file(&dst)
                .ok_or_else(|| format!("读取副本失败：{}", file.rel))?;
            if again != src_hash {
                return Err(format!("文件校验失败（重拷后仍不一致）：{}", file.rel));
            }
            report.recopied += 1;
        }
        report.checked += 1;
        if last_emit.elapsed().as_millis() >= PROGRESS_EVERY_MS || report.checked == total {
            on_progress(report.checked, total, &file.rel);
            last_emit = Instant::now();
        }
    }
    Ok(report)
}

/// 发布：暂存目录变成正式目标目录。
///
/// 目标不存在就直接改名；目标已存在且为空就逐项移动（Windows 不允许 rename 到已存在目录）。
pub fn publish(staging: &Path, target: &Path) -> Result<(), String> {
    if !staging.exists() {
        return Err("暂存目录不存在，无法发布".into());
    }
    if !target.exists() {
        return std::fs::rename(staging, target).map_err(|e| format!("发布目录失败：{e}"));
    }
    let entries = std::fs::read_dir(staging).map_err(|e| format!("读取暂存目录失败：{e}"))?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let to = target.join(&name);
        if to.exists() {
            return Err(format!(
                "目标目录已有同名内容：{}",
                name.to_string_lossy()
            ));
        }
        std::fs::rename(entry.path(), &to)
            .map_err(|e| format!("发布 {} 失败：{e}", name.to_string_lossy()))?;
    }
    let _ = std::fs::remove_dir(staging);
    Ok(())
}

/// 副本已就绪但上次切换失败：重试切换。
pub fn apply() -> Result<TaskStatus, String> {
    if active().is_some() {
        return Err("迁移任务还在进行".into());
    }
    let Some(task) = load_latest() else {
        return Err("没有迁移任务记录".into());
    };
    if task.phase != Phase::Ready {
        return Err("当前没有已就绪、等待切换的副本".into());
    }
    let target = task.target_dir.clone();
    crate::commands::game_dir::switch_inner(Some(target))
        .map_err(|e| format!("切换目录失败：{e}"))?;
    let status = TaskStatus {
        id: task.id.clone(),
        phase: Phase::Completed,
        source_dir: task.source_dir.clone(),
        target_dir: task.target_dir.clone(),
        staging_dir: task.staging_dir.clone(),
        total_files: task.total_files,
        done_files: task.total_files,
        total_bytes: task.total_bytes,
        done_bytes: task.total_bytes,
        percent: 100,
        current: String::new(),
        message: "迁移完成".into(),
        error: None,
        can_resume: false,
        auto_switch: task.auto_switch,
    };
    persist(&status, task.selection)?;
    Ok(status)
}

/// 迁移进行中时，禁止启动、安装、切换目录等会改动当前环境的操作。
pub fn is_running() -> bool {
    active().is_some()
}

pub fn ensure_not_running() -> Result<(), String> {
    if is_running() {
        Err("游戏数据迁移正在进行，等它完成或停止后再操作".into())
    } else {
        Ok(())
    }
}

fn copy_file(src: &Path, dst: &Path, cancel: &dyn Fn() -> bool) -> Result<(), String> {
    use std::io::{Read, Write};

    let mut input =
        std::fs::File::open(src).map_err(|e| format!("打开失败 {}：{e}", src.display()))?;
    let part = part_path(dst);
    let _ = std::fs::remove_file(&part);
    let mut output =
        std::fs::File::create(&part).map_err(|e| format!("创建失败 {}：{e}", part.display()))?;
    let mut buffer = vec![0u8; CHUNK];
    loop {
        if cancel() {
            drop(output);
            let _ = std::fs::remove_file(&part);
            return Err("cancelled".into());
        }
        let read = input
            .read(&mut buffer)
            .map_err(|e| format!("读取失败 {}：{e}", src.display()))?;
        if read == 0 {
            break;
        }
        output
            .write_all(&buffer[..read])
            .map_err(|e| format!("写入失败 {}：{e}", part.display()))?;
    }
    output
        .sync_all()
        .map_err(|e| format!("落盘失败 {}：{e}", part.display()))?;
    drop(output);
    std::fs::rename(&part, dst).map_err(|e| format!("发布文件失败 {}：{e}", dst.display()))?;
    Ok(())
}

fn part_path(dst: &Path) -> PathBuf {
    let name = dst
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    dst.with_file_name(format!("{name}.mc-part"))
}

/* ── 持久化 ── */

fn task_dir(id: &str) -> PathBuf {
    paths::launcher_dir().join("migrations").join(id)
}

fn persist(status: &TaskStatus, selection: MigrationSelection) -> Result<(), String> {
    let dir = task_dir(&status.id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建任务目录失败：{e}"))?;
    let task = PersistedTask {
        id: status.id.clone(),
        phase: status.phase,
        source_dir: status.source_dir.clone(),
        target_dir: status.target_dir.clone(),
        staging_dir: status.staging_dir.clone(),
        selection,
        total_files: status.total_files,
        done_files: status.done_files,
        total_bytes: status.total_bytes,
        done_bytes: status.done_bytes,
        started_at: now_ms(),
        message: status.message.clone(),
        auto_switch: status.auto_switch,
    };
    let text = serde_json::to_string_pretty(&task).map_err(|e| format!("序列化任务失败：{e}"))?;
    let tmp = dir.join("task.json.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("写入任务失败：{e}"))?;
    std::fs::rename(&tmp, dir.join("task.json")).map_err(|e| format!("提交任务失败：{e}"))?;
    Ok(())
}

fn persist_current(handle: &TaskHandle, selection: MigrationSelection) -> Result<(), String> {
    let status = handle.snapshot();
    persist(&status, selection)
}

fn load_latest() -> Option<PersistedTask> {
    let root = paths::launcher_dir().join("migrations");
    let entries = std::fs::read_dir(root).ok()?;
    let mut best: Option<(std::time::SystemTime, PersistedTask)> = None;
    for entry in entries.flatten() {
        let path = entry.path().join("task.json");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(task) = serde_json::from_str::<PersistedTask>(&text) else {
            continue;
        };
        let Ok(mtime) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
            continue;
        };
        if best.as_ref().map(|(t, _)| mtime > *t).unwrap_or(true) {
            best = Some((mtime, task));
        }
    }
    best.map(|(_, task)| task)
}

fn emit(app: &AppHandle, handle: &TaskHandle) {
    let snapshot = handle.snapshot();
    let _ = app.emit(EVENT, snapshot);
}

fn new_id() -> String {
    format!("mig-{}-{}", now_ms(), SEQ.fetch_add(1, Ordering::Relaxed))
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn human_bytes(bytes: u64) -> String {
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GiB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    } else {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let mut dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        dir.push("target");
        dir.push("test-temp");
        dir.push(format!("migration_task_{}_{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_file(root: &Path, rel: &str, bytes: &[u8]) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, bytes).unwrap();
    }

    fn no_cancel() -> impl Fn() -> bool {
        || false
    }

    #[test]
    fn copy_into_copies_files_and_keeps_empty_dirs() {
        let src = temp_dir("copy_src");
        let staging = temp_dir("copy_dst");
        fs::create_dir_all(src.join("saves").join("empty_world")).unwrap();
        write_file(&src, "options.txt", &vec![7u8; 5000]);
        write_file(&src, "saves/world.dat", b"hello");
        write_file(&src, "session.lock", b"");

        let (files, bytes) = copy_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(files, 2);
        assert_eq!(bytes, 5005);
        assert!(staging.join("options.txt").exists());
        assert_eq!(fs::read(staging.join("options.txt")).unwrap().len(), 5000);
        assert!(staging.join("saves").join("empty_world").is_dir());
        assert!(!staging.join("session.lock").exists());
        // 不留下半截临时文件
        assert!(!staging.join("options.txt.mc-part").exists());
    }

    #[test]
    fn copy_into_stops_on_cancel_and_leaves_no_partial_file() {
        let src = temp_dir("cancel_src");
        let staging = temp_dir("cancel_dst");
        write_file(&src, "saves/big.bin", &vec![1u8; 64 * 1024]);

        let cancel = || true;
        let err = copy_into(
            &src,
            &staging,
            Selection::default(),
            &cancel,
            |_, _, _| {},
        )
        .unwrap_err();
        assert_eq!(err, "cancelled");
        assert!(!staging.join("saves").join("big.bin").exists());
        assert!(!staging.join("saves").join("big.bin.mc-part").exists());
    }

    #[test]
    fn resume_reuses_completed_files_and_recopies_changed_size() {
        let src = temp_dir("resume_src");
        let staging = temp_dir("resume_dst");
        write_file(&src, "saves/keep.bin", &vec![2u8; 100]);
        write_file(&src, "saves/change.bin", &vec![3u8; 100]);

        copy_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(
            fs::read(staging.join("saves").join("change.bin")).unwrap()[0],
            3
        );

        // keep.bin 原样保留，change.bin 变化且大小不同
        write_file(&src, "saves/change.bin", &vec![9u8; 300]);
        let (files, bytes) = copy_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(files, 2);
        assert_eq!(bytes, 400);
        assert_eq!(
            fs::read(staging.join("saves").join("change.bin"))
                .unwrap()
                .len(),
            300
        );
        assert_eq!(
            fs::read(staging.join("saves").join("change.bin")).unwrap()[0],
            9
        );
    }

    #[test]
    fn resume_trusts_same_size_and_leaves_content_check_to_verify_stage() {
        // 有意设计：文件级恢复只看大小，同尺寸损坏由提交三的全量哈希兜底。
        let src = temp_dir("same_size_src");
        let staging = temp_dir("same_size_dst");
        write_file(&src, "saves/same.bin", &vec![4u8; 100]);
        copy_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            |_, _, _| {},
        )
        .unwrap();
        write_file(&src, "saves/same.bin", &vec![5u8; 100]);
        copy_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            |_, _, _| {},
        )
        .unwrap();
        assert_eq!(fs::read(staging.join("saves").join("same.bin")).unwrap()[0], 4);
    }

    #[test]
    fn part_path_keeps_original_extension_visible() {
        let p = part_path(Path::new("C:\\Games\\x\\a.jar"));
        assert_eq!(p.file_name().unwrap().to_string_lossy(), "a.jar.mc-part");
    }

    #[test]
    fn verify_repairs_same_size_corruption() {
        let src = temp_dir("verify_src");
        let staging = temp_dir("verify_dst");
        write_file(&src, "saves/world.dat", &vec![1u8; 200]);
        copy_into(&src, &staging, Selection::default(), &no_cancel(), |_, _, _| {}).unwrap();
        // 同尺寸破坏副本：只比大小的话发现不了
        write_file(&staging, "saves/world.dat", &vec![2u8; 200]);
        let mut seen = 0u64;
        let report = verify_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            &mut |done, total, _| {
                seen = done;
                assert_eq!(total, 1);
            },
        )
        .unwrap();
        assert_eq!(report.checked, 1);
        assert_eq!(report.recopied, 1);
        assert_eq!(seen, 1);
        assert_eq!(fs::read(staging.join("saves").join("world.dat")).unwrap()[0], 1);
    }

    #[test]
    fn verify_restores_missing_file() {
        let src = temp_dir("verify_missing_src");
        let staging = temp_dir("verify_missing_dst");
        write_file(&src, "mods/a.jar", &vec![3u8; 64]);
        copy_into(&src, &staging, Selection::default(), &no_cancel(), |_, _, _| {}).unwrap();
        fs::remove_file(staging.join("mods").join("a.jar")).unwrap();
        let report = verify_into(
            &src,
            &staging,
            Selection::default(),
            &no_cancel(),
            &mut |_, _, _| {},
        )
        .unwrap();
        assert_eq!(report.recopied, 1);
        assert!(staging.join("mods").join("a.jar").exists());
    }

    #[test]
    fn publish_renames_into_absent_target_and_moves_into_empty_one() {
        // 目标不存在：直接改名
        let staging = temp_dir("publish_absent_src");
        let target = temp_dir("publish_absent_target");
        fs::remove_dir_all(&target).unwrap();
        write_file(&staging, "a.txt", b"x");
        publish(&staging, &target).unwrap();
        assert!(target.join("a.txt").exists());
        assert!(!staging.exists());

        // 目标已存在且为空：逐项移动，空目录也搬
        let staging2 = temp_dir("publish_empty_src");
        let target2 = temp_dir("publish_empty_target");
        write_file(&staging2, "b.txt", b"y");
        fs::create_dir_all(staging2.join("empty")).unwrap();
        publish(&staging2, &target2).unwrap();
        assert!(target2.join("b.txt").exists());
        assert!(target2.join("empty").is_dir());
        assert!(!staging2.exists());
    }

    #[test]
    fn publish_refuses_to_overwrite() {
        let staging = temp_dir("publish_conflict_src");
        let target = temp_dir("publish_conflict_target");
        write_file(&staging, "a.txt", b"x");
        write_file(&target, "a.txt", b"y");
        let err = publish(&staging, &target).unwrap_err();
        assert!(err.contains("同名"), "err = {err}");
        // 冲突时不能动目标已有文件
        assert_eq!(fs::read(target.join("a.txt")).unwrap(), b"y");
    }
}