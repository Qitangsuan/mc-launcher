//! 游戏数据复制迁移：计划器（提交一）。
//!
//! 迁移 = 把当前游戏根目录完整复制到新目录，校验后切换。本模块只做第一步：
//! 枚举当前目录、按规则分类（必复制 / 可选 / 排除 / 未识别）、估算空间、
//! 检查目标目录与阻塞风险。这里不复制、不切换，也不修改任何配置。
//!
//! 设计依据（Astra 方案）：文件清单从实际文件系统枚举，不从版本扫描结果生成——
//! 即使某个版本 JSON 损坏、启动器识别不了，里面的存档仍然要保留。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;

use crate::core::paths;

/// NTFS 默认分配单元，用来把逻辑大小换算成更接近实际占用。
const ALLOC_UNIT: u64 = 4096;
/// 空间安全余量：预计占用的 5%，最低 512 MiB。
const SPACE_MARGIN_PCT: u64 = 5;
const SPACE_MARGIN_MIN: u64 = 512 * 1024 * 1024;
/// 未识别条目最多回传多少条明细（其余计入汇总）。
const UNKNOWN_PREVIEW: usize = 50;
/// 递归深度上限，防止异常目录结构把栈打穿。
const MAX_DEPTH: usize = 64;
/// 每个分类最多带几条示例路径给前端展示。
const EXAMPLES_PER_BUCKET: usize = 6;

static PLAN_SEQ: AtomicU64 = AtomicU64::new(1);

/* ── 分类 ── */

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Bucket {
    /// 游戏版本、依赖与资源。
    GameCore,
    /// 模组、存档、资源包与配置。
    Content,
    /// 用户备份。
    Backups,
    /// 历史日志与崩溃报告（默认不复制，可选保留）。
    Logs,
    /// 游戏目录自带的 Java 运行时（默认不复制，可选保留，不自动信任）。
    Runtime,
    /// 已确认可重建的下载缓存（结构识别，不提供复制）。
    Cache,
    /// 未识别的目录或文件（必须让用户确认，不能静默丢弃）。
    Unknown,
    /// 启动器 / 账号 / 认证数据：不属于游戏环境，永不复制。
    Exclude,
}

impl Bucket {
    fn key(self) -> &'static str {
        match self {
            Bucket::GameCore => "gameCore",
            Bucket::Content => "content",
            Bucket::Backups => "backups",
            Bucket::Logs => "logs",
            Bucket::Runtime => "runtime",
            Bucket::Cache => "cache",
            Bucket::Unknown => "unknown",
            Bucket::Exclude => "exclude",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Bucket::GameCore => "游戏版本、依赖与资源",
            Bucket::Content => "模组、存档、资源包与配置",
            Bucket::Backups => "用户备份",
            Bucket::Logs => "历史日志与崩溃报告",
            Bucket::Runtime => "游戏目录附带的 Java 运行时",
            Bucket::Cache => "可重建的下载缓存",
            Bucket::Unknown => "未识别的目录或文件",
            Bucket::Exclude => "启动器或账号数据",
        }
    }

    fn required(self) -> bool {
        matches!(self, Bucket::GameCore | Bucket::Content | Bucket::Backups)
    }
}

/// 顶层条目分类。名字在 Windows 上不区分大小写，统一转小写后匹配。
///
/// 注意这里只认「明确的已知位置」，不能按名字随便排除 cache/temp 之类——
/// 模组完全可能把地图或配置放进叫 cache 的目录。
fn top_bucket(name: &str) -> Bucket {
    let n = name.to_ascii_lowercase();
    match n.as_str() {
        "versions" | "libraries" | "assets" => Bucket::GameCore,
        "mods" | "saves" | "resourcepacks" | "shaderpacks" | "config" | "defaultconfigs"
        | "screenshots" | "schematics" | "kubejs" | "scripts" | "resources"
        | "options.txt" | "optionsof.txt" | "servers.dat" | "servers.dat_old"
        | "banned-ips.json" | "banned-players.json" | "ops.json" | "whitelist.json" => {
            Bucket::Content
        }
        "backups" => Bucket::Backups,
        "logs" | "crash-reports" => Bucket::Logs,
        "runtime" => Bucket::Runtime,
        // 启动器 / 账号 / 认证数据：不属于游戏环境，永不复制。
        "launcher_accounts.json" | "launcher_profiles.json"
        | "launcher_profiles_microsoft_store.json" | "launcher_entitlements.json"
        | "launcher_msa_credentials.bin" | "usercache.json" | "usernamecache.json" => {
            Bucket::Exclude
        }
        _ => Bucket::Unknown,
    }
}

/// 永不复制的东西：运行锁和启动时重建的 natives。
///
/// 只认明确位置，不做全局按名排除。
fn is_never_copied(rel: &str) -> bool {
    let lower = rel.to_ascii_lowercase();
    if lower.ends_with("session.lock") {
        return true;
    }
    if let Some(rest) = lower.strip_prefix("versions/") {
        let parts: Vec<&str> = rest.split('/').collect();
        // versions/<id>/natives/...
        if parts.len() >= 2 && parts[1] == "natives" {
            return true;
        }
    }
    false
}

/// 版本隔离目录里的日志和崩溃报告单独归到「可选」，不跟着版本一起必复制。
fn bucket_for_rel(rel: &str, default: Bucket) -> Bucket {
    let lower = rel.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("versions/") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() >= 2 && (parts[1] == "logs" || parts[1] == "crash-reports") {
            return Bucket::Logs;
        }
    }
    default
}

/* ── 计划结构 ── */

#[derive(Debug, Default, Clone)]
struct Acc {
    files: u64,
    bytes: u64,
    alloc: u64,
    examples: Vec<String>,
}

impl Acc {
    fn add(&mut self, rel: &str, size: u64) {
        self.files += 1;
        self.bytes += size;
        self.alloc += alloc_size(size);
        if self.examples.len() < EXAMPLES_PER_BUCKET {
            self.examples.push(rel.replace('\\', "/"));
        }
    }
}

#[derive(Debug, Default)]
struct Totals {
    core: Acc,
    content: Acc,
    backups: Acc,
    logs: Acc,
    runtime: Acc,
    cache: Acc,
}

impl Totals {
    fn bucket(&mut self, bucket: Bucket) -> &mut Acc {
        match bucket {
            Bucket::GameCore => &mut self.core,
            Bucket::Content => &mut self.content,
            Bucket::Backups => &mut self.backups,
            Bucket::Logs => &mut self.logs,
            Bucket::Runtime => &mut self.runtime,
            Bucket::Cache => &mut self.cache,
            Bucket::Unknown | Bucket::Exclude => unreachable!("未识别与排除项单独统计"),
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanCategory {
    pub key: String,
    pub label: String,
    /// include：默认勾选；optional：默认不勾。
    pub mode: String,
    pub required: bool,
    pub files: u64,
    pub bytes: u64,
    pub estimated_bytes: u64,
    pub examples: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnknownEntry {
    pub relative: String,
    pub kind: String,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnknownSummary {
    pub entries: u64,
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanTotals {
    pub include_files: u64,
    pub include_bytes: u64,
    pub include_estimated_bytes: u64,
    pub logs_files: u64,
    pub logs_bytes: u64,
    pub runtime_files: u64,
    pub runtime_bytes: u64,
    pub unknown_files: u64,
    pub unknown_bytes: u64,
    /// 把可选内容（日志、自带 Java、未识别）全部勾选时，额外需要的空间。
    pub optional_extra_bytes: u64,
    /// 必复制内容的预计实际占用（已含 5% / 512 MiB 余量）。
    pub required_bytes: u64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetInfo {
    pub path: String,
    pub exists: bool,
    pub empty: bool,
    pub writable: bool,
    pub free_bytes: u64,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcludedInfo {
    pub files: u64,
    pub bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationPlan {
    pub plan_id: String,
    pub source_dir: String,
    pub target_dir: String,
    pub source_revision: u64,
    pub can_proceed: bool,
    pub blockers: Vec<String>,
    pub warnings: Vec<String>,
    pub categories: Vec<PlanCategory>,
    pub unknown: Vec<UnknownEntry>,
    pub unknown_summary: UnknownSummary,
    pub cache_excluded: ExcludedInfo,
    pub totals: PlanTotals,
    pub target: TargetInfo,
}

/* ── 工具 ── */

fn alloc_size(size: u64) -> u64 {
    ((size + ALLOC_UNIT - 1) / ALLOC_UNIT) * ALLOC_UNIT
}

fn new_plan_id() -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("mig-{ms:x}-{:x}", PLAN_SEQ.fetch_add(1, Ordering::Relaxed))
}

/// 路径规范化：存在的部分取真实路径，不存在的部分按原样拼回去，
/// 这样「目标还没创建」也能和源目录做父子关系比较。
pub fn comparable(path: &Path) -> PathBuf {
    if let Ok(c) = path.canonicalize() {
        return c;
    }
    let mut rest: Vec<std::ffi::OsString> = Vec::new();
    let mut cur = path;
    loop {
        if let Ok(c) = cur.canonicalize() {
            let mut out = c;
            for name in rest.iter().rev() {
                out.push(name);
            }
            return out;
        }
        let Some(parent) = cur.parent() else {
            return path.to_path_buf();
        };
        if let Some(name) = cur.file_name() {
            rest.push(name.to_os_string());
        }
        cur = parent;
    }
}

/// Windows 的 canonicalize 会返回 \\?\ 开头的 verbatim 路径，显示给用户很怪。
/// 去掉前缀；UNC 路径还原成 \\\\server\\share 形式。
#[cfg(windows)]
pub fn strip_verbatim(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy().to_string();
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        if rest.len() >= 2 && rest.as_bytes()[1] == b':' {
            return PathBuf::from(rest);
        }
        if let Some(unc) = rest.strip_prefix("UNC\\") {
            return PathBuf::from(format!("\\\\{unc}"));
        }
    }
    path
}

#[cfg(not(windows))]
pub fn strip_verbatim(path: PathBuf) -> PathBuf {
    path
}

/// child 是否等于 parent 或位于 parent 之下（Windows 路径不区分大小写）。
pub fn is_within(child: &str, parent: &str) -> bool {
    let c = child.trim_end_matches('\\').to_ascii_lowercase();
    let p = parent.trim_end_matches('\\').to_ascii_lowercase();
    c == p || c.starts_with(&format!("{p}\\"))
}

fn is_reparse(meta: &std::fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // FILE_ATTRIBUTE_REPARSE_POINT：目录联接和符号链接都会命中。
        return meta.file_attributes() & 0x400 != 0;
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        meta.file_type().is_symlink()
    }
}

fn existing_ancestor(path: &Path) -> Option<&Path> {
    let mut cur = path;
    loop {
        if cur.exists() {
            return Some(cur);
        }
        cur = cur.parent()?;
    }
}

fn probe_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".mc-launcher-write-probe-{}", std::process::id()));
    match std::fs::write(&probe, b"probe") {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// 目标卷剩余空间（字节）。取最近的存在祖先，避免目标尚未创建时取不到。
pub fn free_bytes(path: &Path) -> u64 {
    free_bytes_impl(path)
}

#[cfg(windows)]
fn free_bytes_impl(path: &Path) -> u64 {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            lp_directory_name: *const u16,
            lp_free_bytes_available_to_caller: *mut u64,
            lp_total_number_of_bytes: *mut u64,
            lp_total_number_of_free_bytes: *mut u64,
        ) -> i32;
    }

    let Some(ancestor) = existing_ancestor(path) else {
        return 0;
    };
    let wide: Vec<u16> = ancestor
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut available: u64 = 0;
    let mut total: u64 = 0;
    let mut free: u64 = 0;
    // SAFETY: 指针都指向本函数栈上的 u64，宽字符串以 0 结尾。
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, &mut total, &mut free) };
    if ok != 0 {
        available
    } else {
        0
    }
}

#[cfg(not(windows))]
fn free_bytes_impl(_path: &Path) -> u64 {
    0
}

/// 识别 HMCL 一类启动器的下载缓存：cache/SHA-1/ 加 index.json 或 etag.json。
/// 按结构识别而不是按名字，避免误伤模组自己建的 cache 目录。
fn is_known_download_cache(path: &Path) -> bool {
    if !path.is_dir() {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(path) else {
        return false;
    };
    let mut has_objects = false;
    let mut has_index = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if entry.path().is_dir() && matches!(name.as_str(), "sha-1" | "sha1" | "objects") {
            has_objects = true;
        }
        if !entry.path().is_dir() && matches!(name.as_str(), "index.json" | "etag.json") {
            has_index = true;
        }
    }
    has_objects && has_index
}

/* ── 扫描 ── */

fn scan_bucket(
    root: &Path,
    rel: &str,
    bucket: Bucket,
    totals: &mut Totals,
    blockers: &mut Vec<String>,
    warnings: &mut Vec<String>,
    depth: usize,
) {
    if depth > MAX_DEPTH {
        blockers.push(format!(
            "目录层级过深（超过 {MAX_DEPTH} 层），已停止扫描：{rel}"
        ));
        return;
    }
    let entries = match std::fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) => {
            warnings.push(format!("目录读取失败，已跳过：{rel}（{err}）"));
            return;
        }
    };
    let mut items: Vec<_> = entries.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        let name = entry.file_name().to_string_lossy().to_string();
        let child_rel = format!("{rel}/{name}");
        let meta = match std::fs::symlink_metadata(entry.path()) {
            Ok(meta) => meta,
            Err(err) => {
                warnings.push(format!("无法读取文件信息，已跳过：{child_rel}（{err}）"));
                continue;
            }
        };
        if is_reparse(&meta) {
            blockers.push(format!(
                "发现目录联接或符号链接：{child_rel}（第一版不支持迁移，请先处理）"
            ));
            continue;
        }
        if meta.is_dir() {
            if is_never_copied(&child_rel) {
                continue;
            }
            scan_bucket(
                &entry.path(),
                &child_rel,
                bucket,
                totals,
                blockers,
                warnings,
                depth + 1,
            );
        } else if !is_never_copied(&child_rel) {
            let target_bucket = bucket_for_rel(&child_rel, bucket);
            totals.bucket(target_bucket).add(&child_rel, meta.len());
        }
    }
}

/// 未识别目录只量体积，不往下分类（用户确认后才决定迁不迁）。
fn measure_tree(root: &Path, depth: usize) -> (u64, u64) {
    if depth > MAX_DEPTH {
        return (0, 0);
    }
    let mut files = 0u64;
    let mut bytes = 0u64;
    let Ok(entries) = std::fs::read_dir(root) else {
        return (0, 0);
    };
    for entry in entries.flatten() {
        let Ok(meta) = std::fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.is_dir() {
            let (sub_files, sub_bytes) = measure_tree(&entry.path(), depth + 1);
            files += sub_files;
            bytes += sub_bytes;
        } else {
            files += 1;
            bytes += meta.len();
        }
    }
    (files, bytes)
}

/* ── 入口 ── */

/// 对「当前配置的游戏目录」生成迁移计划。
pub fn plan(target: &str, source_revision: u64) -> Result<MigrationPlan, String> {
    let source = paths::game_dir();
    plan_with_source(&source, target, source_revision)
}

/// 计划核心：测试和后续任务都走这里，不依赖全局配置。
pub fn plan_with_source(
    source: &Path,
    target: &str,
    source_revision: u64,
) -> Result<MigrationPlan, String> {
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

    let source_cmp = strip_verbatim(comparable(source));
    let target_cmp = strip_verbatim(comparable(&target_path));
    let source_str = source_cmp.display().to_string();
    let target_str = target_cmp.display().to_string();

    let mut blockers = Vec::new();
    let mut warnings = Vec::new();

    // 源与目标相同 / 互相嵌套：直接拒绝，避免复制进自己。
    if is_within(&target_str, &source_str) {
        blockers.push("目标目录不能是当前游戏目录，也不能在它里面".into());
    } else if is_within(&source_str, &target_str) {
        blockers.push("目标目录不能是当前游戏目录的上级目录".into());
    }

    // 目标目录状态
    let target_exists = target_path.exists();
    let mut target_empty = false;
    if target_exists {
        if !target_path.is_dir() {
            blockers.push("目标路径已存在且不是文件夹".into());
        } else {
            target_empty = std::fs::read_dir(&target_path)
                .map(|mut entries| entries.next().is_none())
                .unwrap_or(false);
            if !target_empty {
                blockers.push("目标目录不是空的（第一版不支持合并或覆盖已有文件）".into());
            }
        }
    }

    let probe_root = if target_exists {
        target_path.clone()
    } else {
        match target_path.parent() {
            Some(parent) if parent.exists() => parent.to_path_buf(),
            _ => {
                blockers.push("目标目录的上级目录不存在".into());
                PathBuf::new()
            }
        }
    };
    let writable = !probe_root.as_os_str().is_empty() && probe_writable(&probe_root);
    if !writable && !probe_root.as_os_str().is_empty() {
        blockers.push("目标目录不可写".into());
    }

    // 扫描源目录
    let mut totals = Totals::default();
    let mut unknown_entries: Vec<UnknownEntry> = Vec::new();
    let mut unknown_summary = UnknownSummary::default();

    let entries = std::fs::read_dir(source).map_err(|e| format!("读取当前游戏目录失败：{e}"))?;
    let mut items: Vec<_> = entries.flatten().collect();
    items.sort_by_key(|e| e.file_name());

    for entry in items {
        let name = entry.file_name().to_string_lossy().to_string();
        let rel = name.clone();
        let meta = match std::fs::symlink_metadata(entry.path()) {
            Ok(meta) => meta,
            Err(err) => {
                warnings.push(format!("无法读取文件信息，已跳过：{rel}（{err}）"));
                continue;
            }
        };
        if is_reparse(&meta) {
            blockers.push(format!(
                "发现目录联接或符号链接：{rel}（第一版不支持迁移，请先处理）"
            ));
            continue;
        }

        let bucket = if meta.is_dir() && name.eq_ignore_ascii_case("cache") {
            if is_known_download_cache(&entry.path()) {
                warnings.push(format!(
                    "已识别下载缓存 {rel}（结构确认可重建），默认不复制"
                ));
                Bucket::Cache
            } else {
                warnings.push(format!(
                    "无法确认 {rel} 是否可重建，已归入未识别，需要你确认"
                ));
                Bucket::Unknown
            }
        } else {
            top_bucket(&name)
        };

        match bucket {
            Bucket::Exclude => {
                warnings.push(format!("启动器或账号数据，不参与迁移：{rel}"));
            }
            Bucket::Cache => {
                if meta.is_dir() {
                    let (files, bytes) = measure_tree(&entry.path(), 0);
                    totals.cache.files += files;
                    totals.cache.bytes += bytes;
                } else {
                    totals.cache.files += 1;
                    totals.cache.bytes += meta.len();
                }
            }
            Bucket::Unknown => {
                if meta.is_dir() {
                    let (files, bytes) = measure_tree(&entry.path(), 0);
                    unknown_entries.push(UnknownEntry {
                        relative: rel,
                        kind: "dir".into(),
                        files,
                        bytes,
                    });
                } else {
                    unknown_entries.push(UnknownEntry {
                        relative: rel,
                        kind: "file".into(),
                        files: 1,
                        bytes: meta.len(),
                    });
                }
            }
            _ => {
                if meta.is_dir() {
                    scan_bucket(
                        &entry.path(),
                        &rel,
                        bucket,
                        &mut totals,
                        &mut blockers,
                        &mut warnings,
                        0,
                    );
                } else {
                    totals.bucket(bucket).add(&rel, meta.len());
                }
            }
        }
    }

    for entry in &unknown_entries {
        unknown_summary.entries += 1;
        unknown_summary.files += entry.files;
        unknown_summary.bytes += entry.bytes;
    }
    unknown_entries.sort_by(|a, b| b.bytes.cmp(&a.bytes));
    unknown_entries.truncate(UNKNOWN_PREVIEW);

    // 分类明细
    let mut categories = Vec::new();
    for (bucket, acc) in [
        (Bucket::GameCore, &totals.core),
        (Bucket::Content, &totals.content),
        (Bucket::Backups, &totals.backups),
        (Bucket::Logs, &totals.logs),
        (Bucket::Runtime, &totals.runtime),
    ] {
        categories.push(PlanCategory {
            key: bucket.key().into(),
            label: bucket.label().into(),
            mode: if bucket.required() { "include" } else { "optional" }.into(),
            required: bucket.required(),
            files: acc.files,
            bytes: acc.bytes,
            estimated_bytes: acc.alloc,
            examples: acc.examples.clone(),
        });
    }

    let include_alloc = totals.core.alloc + totals.content.alloc + totals.backups.alloc;
    let margin = ((include_alloc * SPACE_MARGIN_PCT) / 100).max(SPACE_MARGIN_MIN);
    let required_bytes = include_alloc + margin;

    let free = free_bytes(&target_path);
    if free > 0 && required_bytes > free {
        blockers.push(format!(
            "目标磁盘空间不足：需要约 {}，可用 {}",
            human_mib(required_bytes),
            human_mib(free)
        ));
    }

    if unknown_summary.entries > 0 {
        warnings.push(format!(
            "发现 {} 个未识别条目（共 {}），默认不复制，需要你确认",
            unknown_summary.entries,
            human_mib(unknown_summary.bytes)
        ));
    }
    if totals.logs.files > 0 || totals.runtime.files > 0 {
        warnings.push(format!(
            "日志与崩溃报告 {} 个文件、游戏自带 Java {} 个文件，默认不复制",
            totals.logs.files, totals.runtime.files
        ));
    }
    if totals.cache.files > 0 {
        warnings.push(format!(
            "已识别下载缓存 {} 个文件 / {}，结构确认可重建，不提供复制",
            totals.cache.files,
            human_mib(totals.cache.bytes)
        ));
    }

    let optional_extra = totals.logs.alloc + totals.runtime.alloc + unknown_summary.bytes;
    let totals_out = PlanTotals {
        include_files: totals.core.files + totals.content.files + totals.backups.files,
        include_bytes: totals.core.bytes + totals.content.bytes + totals.backups.bytes,
        include_estimated_bytes: include_alloc,
        logs_files: totals.logs.files,
        logs_bytes: totals.logs.bytes,
        runtime_files: totals.runtime.files,
        runtime_bytes: totals.runtime.bytes,
        unknown_files: unknown_summary.files,
        unknown_bytes: unknown_summary.bytes,
        optional_extra_bytes: optional_extra,
        required_bytes,
    };

    Ok(MigrationPlan {
        plan_id: new_plan_id(),
        source_dir: source_str,
        target_dir: target_str.clone(),
        source_revision,
        can_proceed: blockers.is_empty(),
        blockers,
        warnings,
        categories,
        unknown: unknown_entries,
        unknown_summary,
        cache_excluded: ExcludedInfo {
            files: totals.cache.files,
            bytes: totals.cache.bytes,
        },
        totals: totals_out,
        target: TargetInfo {
            path: target_str,
            exists: target_exists,
            empty: target_empty,
            writable,
            free_bytes: free,
        },
    })
}

/* ── 复制清单 ── */

/// 复制任务用：勾选哪些可选内容。
#[derive(Debug, Clone, Copy, Default)]
pub struct Selection {
    pub logs: bool,
    pub runtime: bool,
    pub unknown: bool,
}

#[derive(Debug, Clone)]
pub struct PlannedFile {
    pub rel: String,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct CollectResult {
    pub files: Vec<PlannedFile>,
    pub dirs: Vec<String>,
    pub total_bytes: u64,
}

/// 按选择枚举要复制的文件与目录（含空目录）。
///
/// 计划阶段只统计数量，复制阶段再用这里拿完整清单；两个阶段走同一套分类规则，
/// 避免出现「预览说 9000 个文件、实际复制 9000+」。
pub fn collect_files(source: &Path, selection: Selection) -> Result<CollectResult, String> {
    let mut out = CollectResult::default();
    let entries = std::fs::read_dir(source).map_err(|e| format!("读取当前游戏目录失败：{e}"))?;
    let mut items: Vec<_> = entries.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        let name = entry.file_name().to_string_lossy().to_string();
        let meta = std::fs::symlink_metadata(entry.path())
            .map_err(|e| format!("无法读取 {name}：{e}"))?;
        if is_reparse(&meta) {
            return Err(format!("发现目录联接或符号链接：{name}，第一版不支持迁移"));
        }
        let bucket = if meta.is_dir() && name.eq_ignore_ascii_case("cache") {
            if is_known_download_cache(&entry.path()) {
                Bucket::Cache
            } else {
                Bucket::Unknown
            }
        } else {
            top_bucket(&name)
        };
        let wanted = match bucket {
            Bucket::GameCore | Bucket::Content | Bucket::Backups => true,
            Bucket::Logs => selection.logs,
            Bucket::Runtime => selection.runtime,
            Bucket::Cache | Bucket::Exclude => false,
            Bucket::Unknown => selection.unknown,
        };
        if !wanted {
            continue;
        }
        if meta.is_dir() {
            collect_walk(&entry.path(), &name, bucket, selection, &mut out)?;
        } else if !is_never_copied(&name) {
            out.total_bytes += meta.len();
            out.files.push(PlannedFile {
                rel: name,
                size: meta.len(),
            });
        }
    }
    Ok(out)
}

fn collect_walk(
    root: &Path,
    rel: &str,
    default: Bucket,
    selection: Selection,
    out: &mut CollectResult,
) -> Result<(), String> {
    out.dirs.push(rel.to_string());
    let entries = std::fs::read_dir(root).map_err(|e| format!("读取目录失败 {rel}：{e}"))?;
    let mut items: Vec<_> = entries.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for entry in items {
        let name = entry.file_name().to_string_lossy().to_string();
        let child_rel = format!("{rel}/{name}");
        let meta = std::fs::symlink_metadata(entry.path())
            .map_err(|e| format!("无法读取 {child_rel}：{e}"))?;
        if is_reparse(&meta) {
            return Err(format!(
                "发现目录联接或符号链接：{child_rel}，第一版不支持迁移"
            ));
        }
        // 版本目录里的 logs / crash-reports 要按文件级规则降级到「可选」，
        // 不能因为顶层 versions/ 被选中就顺带复制。
        let bucket = bucket_for_rel(&child_rel, default);
        let wanted = match bucket {
            Bucket::GameCore | Bucket::Content | Bucket::Backups => true,
            Bucket::Logs => selection.logs,
            Bucket::Runtime => selection.runtime,
            Bucket::Unknown => selection.unknown,
            Bucket::Cache | Bucket::Exclude => false,
        };
        if meta.is_dir() {
            if is_never_copied(&child_rel) || !wanted {
                continue;
            }
            collect_walk(&entry.path(), &child_rel, default, selection, out)?;
        } else if !is_never_copied(&child_rel) && wanted {
            out.total_bytes += meta.len();
            out.files.push(PlannedFile {
                rel: child_rel,
                size: meta.len(),
            });
        }
    }
    Ok(())
}

fn human_mib(bytes: u64) -> String {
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
        dir.push(format!("migration_{}_{}", std::process::id(), tag));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_file(root: &Path, rel: &str, bytes: usize) {
        let path = root.join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, vec![b'x'; bytes]).unwrap();
    }

    /// 造一套有代表性的游戏目录：必复制、可选、排除、未识别各有样本。
    fn build_source(root: &Path) {
        write_file(root, "versions/26.2/26.2.json", 1000);
        write_file(root, "versions/26.2/26.2.jar", 2000);
        write_file(root, "versions/26.2/natives/lwjgl.dll", 3000);
        write_file(root, "versions/26.2/mods/a.jar", 1000);
        write_file(root, "versions/26.2/logs/latest.log", 1000);
        write_file(root, "libraries/org/example/x.jar", 1000);
        write_file(root, "assets/indexes/26.2.json", 1000);
        write_file(root, "saves/world/level.dat", 1000);
        write_file(root, "saves/world/session.lock", 0);
        write_file(root, "options.txt", 10);
        write_file(root, "launcher_profiles.json", 10);
        write_file(root, "logs/latest.log", 1000);
        write_file(root, "mystery/foo.bin", 3000);
        write_file(root, "runtime/bin/java.exe", 1000);
        write_file(root, "cache/SHA-1/ab/cdef", 2000);
        write_file(root, "cache/index.json", 10);
        write_file(root, "backups/world-1.zip", 500);
    }

    fn category<'a>(plan: &'a MigrationPlan, key: &str) -> &'a PlanCategory {
        plan.categories.iter().find(|c| c.key == key).unwrap()
    }

    #[test]
    fn top_bucket_classifies_known_entries() {
        assert_eq!(top_bucket("versions"), Bucket::GameCore);
        assert_eq!(top_bucket("ASSETS"), Bucket::GameCore);
        assert_eq!(top_bucket("mods"), Bucket::Content);
        assert_eq!(top_bucket("saves"), Bucket::Content);
        assert_eq!(top_bucket("options.txt"), Bucket::Content);
        assert_eq!(top_bucket("backups"), Bucket::Backups);
        assert_eq!(top_bucket("logs"), Bucket::Logs);
        assert_eq!(top_bucket("runtime"), Bucket::Runtime);
        assert_eq!(top_bucket("launcher_profiles.json"), Bucket::Exclude);
        assert_eq!(top_bucket("weird_dir"), Bucket::Unknown);
    }

    #[test]
    fn never_copied_handles_session_lock_and_natives() {
        assert!(is_never_copied("saves/world/session.lock"));
        assert!(is_never_copied("versions/26.2/natives/lwjgl.dll"));
        assert!(!is_never_copied("versions/26.2/logs/latest.log"));
        assert!(!is_never_copied("saves/world/level.dat"));
    }

    #[test]
    fn version_logs_are_optional_not_required() {
        assert_eq!(
            bucket_for_rel("versions/26.2/logs/latest.log", Bucket::GameCore),
            Bucket::Logs
        );
        assert_eq!(
            bucket_for_rel("versions/26.2/crash-reports/crash.txt", Bucket::GameCore),
            Bucket::Logs
        );
        assert_eq!(
            bucket_for_rel("versions/26.2/mods/a.jar", Bucket::GameCore),
            Bucket::GameCore
        );
    }

    #[test]
    fn alloc_size_rounds_up_to_4k() {
        assert_eq!(alloc_size(0), 0);
        assert_eq!(alloc_size(1), 4096);
        assert_eq!(alloc_size(4096), 4096);
        assert_eq!(alloc_size(4097), 8192);
    }

    #[test]
    fn is_within_detects_nesting_and_case() {
        assert!(is_within("C:\\Games\\MC", "C:\\games\\mc"));
        assert!(is_within("C:\\Games\\MC\\versions", "C:\\Games\\MC"));
        // 前缀相同但不是同一层，不能误判成子目录
        assert!(!is_within("C:\\Games\\MC2", "C:\\Games\\MC"));
        assert!(!is_within("C:\\Games", "C:\\Games\\MC"));
    }

    #[test]
    fn plan_rejects_relative_and_inside_targets() {
        let src = temp_dir("relative");
        build_source(&src);

        let err = plan_with_source(&src, "target", 0).unwrap_err();
        assert!(err.contains("绝对路径"));

        let inside = src.join("nested-target").display().to_string();
        let plan = plan_with_source(&src, &inside, 0).unwrap();
        assert!(!plan.can_proceed);
        assert!(plan.blockers.iter().any(|b| b.contains("不能是当前游戏目录")));
    }

    #[test]
    fn plan_blocks_non_empty_target() {
        let src = temp_dir("nonempty_src");
        build_source(&src);
        let target = temp_dir("nonempty_target");
        write_file(&target, "existing.txt", 10);

        let plan = plan_with_source(&src, &target.display().to_string(), 0).unwrap();
        assert!(!plan.can_proceed);
        assert!(plan.blockers.iter().any(|b| b.contains("不是空的")));
    }

    #[test]
    fn plan_classifies_source_and_reports_unknown() {
        let src = temp_dir("classify");
        build_source(&src);
        let target = temp_dir("classify_target");

        let plan = plan_with_source(&src, &target.display().to_string(), 7).unwrap();
        assert!(plan.can_proceed, "blockers: {:?}", plan.blockers);
        assert_eq!(plan.source_revision, 7);

        // 必复制：versions 里 26.2.json / 26.2.jar / mods/a.jar，加 libraries 和 assets
        assert_eq!(category(&plan, "gameCore").files, 5);
        // 内容：saves/level.dat + options.txt
        assert_eq!(category(&plan, "content").files, 2);
        assert_eq!(category(&plan, "backups").files, 1);

        // 可选：根 logs、版本内 logs；游戏自带 Java 单独一类
        assert_eq!(category(&plan, "logs").files, 2);
        assert_eq!(category(&plan, "runtime").files, 1);
        assert!(!category(&plan, "logs").required);
        assert!(!category(&plan, "runtime").required);
        // 结构识别出的下载缓存不提供复制
        assert_eq!(plan.cache_excluded.files, 2);

        // 未识别：mystery 目录
        assert_eq!(plan.unknown_summary.entries, 1);
        assert_eq!(plan.unknown[0].relative, "mystery");
        assert_eq!(plan.unknown[0].bytes, 3000);

        // session.lock 与 natives 不参与统计
        assert_eq!(plan.totals.include_files, 8);
        let all_examples = plan
            .categories
            .iter()
            .flat_map(|c| c.examples.clone())
            .collect::<Vec<_>>()
            .join(",");
        assert!(!all_examples.contains("session.lock"));
        assert!(!all_examples.contains("natives"));

        // 排除项有提示
        assert!(plan
            .warnings
            .iter()
            .any(|w| w.contains("launcher_profiles.json")));
        assert!(plan.warnings.iter().any(|w| w.contains("下载缓存")));
        assert!(plan
            .warnings
            .iter()
            .any(|w| w.contains("日志与崩溃报告")));
    }

    #[test]
    fn plan_accepts_existing_empty_target_and_reports_space() {
        let src = temp_dir("empty_ok");
        build_source(&src);
        let target = temp_dir("empty_ok_target");

        let plan = plan_with_source(&src, &target.display().to_string(), 1).unwrap();
        assert!(plan.can_proceed, "blockers: {:?}", plan.blockers);
        assert!(plan.target.exists);
        assert!(plan.target.empty);
        assert!(plan.target.writable);
        // 安全余量至少 512 MiB，所以需求一定大于文件本身
        assert!(plan.totals.required_bytes >= plan.totals.include_estimated_bytes);
        assert!(plan.totals.required_bytes >= 512 * 1024 * 1024);
        assert!(plan.target.free_bytes > 0);
    }

    #[test]
    fn plan_blocks_missing_parent() {
        let src = temp_dir("missing_parent");
        build_source(&src);
        let target = src.parent().unwrap().join("no-such-parent").join("target");
        let plan = plan_with_source(&src, &target.display().to_string(), 0).unwrap();
        assert!(!plan.can_proceed);
        assert!(plan.blockers.iter().any(|b| b.contains("上级目录不存在")));
    }

    #[test]
    fn collect_files_respects_selection_and_keeps_empty_dirs() {
        let src = temp_dir("collect");
        build_source(&src);
        // 空目录必须保留：部分游戏和模组按目录是否存在决定行为
        fs::create_dir_all(src.join("saves").join("empty_world")).unwrap();

        let all = collect_files(
            &src,
            Selection {
                logs: true,
                runtime: true,
                unknown: true,
            },
        )
        .unwrap();
        // 必复制 8 + logs 2 + runtime 1 + 未识别 1
        assert_eq!(all.files.len(), 12);
        assert!(all.dirs.iter().any(|d| d == "saves/empty_world"));
        assert!(all.files.iter().any(|f| f.rel == "mystery/foo.bin"));

        let bare = collect_files(&src, Selection::default()).unwrap();
        assert_eq!(bare.files.len(), 8);
        assert!(!bare.files.iter().any(|f| f.rel.starts_with("mystery/")));
        assert!(!bare.files.iter().any(|f| f.rel.ends_with("latest.log")));
        assert!(!bare.files.iter().any(|f| f.rel.contains("session.lock")));
    }

    #[cfg(windows)]
    #[test]
    fn plan_flags_reparse_points() {
        use std::os::windows::fs::symlink_dir;

        let src = temp_dir("reparse_src");
        build_source(&src);
        let target = temp_dir("reparse_target");
        let link = src.join("linked-mods");
        // 创建符号链接需要开发者模式或管理员；没权限就跳过这条，不让测试假绿。
        if symlink_dir(src.join("mods"), &link).is_err() {
            return;
        }
        let plan = plan_with_source(&src, &target.display().to_string(), 0).unwrap();
        assert!(!plan.can_proceed);
        assert!(plan.blockers.iter().any(|b| b.contains("目录联接或符号链接")));
    }
}
