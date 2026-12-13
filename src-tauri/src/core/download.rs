//! 资源下载：并发下载 + SHA1 校验 + 已存在跳过 + 进度回调。

use futures::future::{AbortHandle, Abortable};
use futures::stream::{FuturesUnordered, StreamExt};
use sha1::{Digest, Sha1};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

// 每个版本只登记当前一次安装。下载队列由父 future 持有（没有脱离它的网络任务），
// 因而 abort 也会释放等信号量、等 HTTP 响应和处于退避中的子 future。
static INSTALLS: std::sync::LazyLock<Mutex<std::collections::HashMap<String, AbortHandle>>> =
    std::sync::LazyLock::new(|| Mutex::new(std::collections::HashMap::new()));

struct ActiveInstall<'a>(&'a str);

impl Drop for ActiveInstall<'_> {
    fn drop(&mut self) {
        INSTALLS
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(self.0);
    }
}

pub(crate) async fn run_install<T>(
    version: &str,
    work: impl std::future::Future<Output = Result<T, String>>,
) -> Result<T, String> {
    let (handle, registration) = AbortHandle::new_pair();
    {
        let mut installs = INSTALLS.lock().unwrap_or_else(|p| p.into_inner());
        if installs.contains_key(version) {
            return Err(format!("版本 {version} 正在安装"));
        }
        installs.insert(version.to_owned(), handle);
    }
    let _active = ActiveInstall(version);
    Abortable::new(work, registration)
        .await
        .map_err(|_| "安装已取消".to_owned())?
}

/// 是否有安装任务正在进行（目录切换前互斥检查用）。
pub(crate) fn has_active_install() -> bool {
    INSTALLS
        .lock()
        .map(|m| !m.is_empty())
        .unwrap_or(false)
}

pub(crate) fn cancel_install(version: &str) -> Result<(), String> {
    let handle = INSTALLS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(version)
        .cloned()
        .ok_or("该版本当前没有下载任务")?;
    handle.abort();
    Ok(())
}

/// 进度回调：(已完成数, 总数)
pub type ProgressFn = Arc<dyn Fn(usize, usize) + Send + Sync>;

#[derive(Debug, Clone)]
pub struct DownloadTask {
    pub url: String,
    pub sha1: String,
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct DownloadSummary {
    pub downloaded: usize,
    pub skipped: usize,
    pub failed: Vec<(String, String)>,
}

pub struct Downloader {
    client: reqwest::Client,
    concurrency: usize,
}

impl Downloader {
    pub fn new(concurrency: usize) -> Self {
        let client = reqwest::Client::builder()
            .user_agent("MCLauncher/0.1")
            .timeout(std::time::Duration::from_secs(120))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        Self {
            client,
            concurrency: concurrency.max(1),
        }
    }

    pub async fn run(&self, tasks: Vec<DownloadTask>) -> DownloadSummary {
        self.run_with_progress(tasks, Arc::new(|_, _| {})).await
    }

    pub async fn run_with_progress(
        &self,
        tasks: Vec<DownloadTask>,
        on_progress: ProgressFn,
    ) -> DownloadSummary {
        let total = tasks.len();
        let downloaded = Arc::new(AtomicUsize::new(0));
        let skipped = Arc::new(AtomicUsize::new(0));
        let failed: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));

        let sem = Arc::new(tokio::sync::Semaphore::new(self.concurrency));
        let mut futs = FuturesUnordered::new();

        for task in tasks {
            let client = self.client.clone();
            let sem = sem.clone();
            let downloaded = downloaded.clone();
            let skipped = skipped.clone();
            let failed = failed.clone();
            let on_progress = on_progress.clone();

            futs.push(async move {
                let permit = sem.acquire_owned().await;
                match permit {
                    Ok(permit) => {
                        match fetch_one(&client, &task).await {
                            Ok(true) => {
                                downloaded.fetch_add(1, Ordering::Relaxed);
                            }
                            Ok(false) => {
                                skipped.fetch_add(1, Ordering::Relaxed);
                            }
                            Err(e) => {
                                failed.lock().unwrap().push((task.url.clone(), e));
                            }
                        }
                        drop(permit);
                    }
                    Err(_) => {
                        failed
                            .lock()
                            .unwrap()
                            .push((task.url.clone(), "并发信号量关闭".into()));
                    }
                }

                let processed = downloaded.load(Ordering::Relaxed) + skipped.load(Ordering::Relaxed);
                on_progress(processed, total);
            });
        }

        while futs.next().await.is_some() {}

        let failed_list = failed.lock().unwrap().clone();
        DownloadSummary {
            downloaded: downloaded.load(Ordering::Relaxed),
            skipped: skipped.load(Ordering::Relaxed),
            failed: failed_list,
        }
    }
}

/// 单次下载尝试的失败：区分「值得重试」与「重试也没用」。
enum FetchError {
    /// 瞬时性故障：连接失败、超时、传输中断、HTTP 5xx / 429
    Retryable(String),
    /// 确定性故障：HTTP 4xx（429 除外）、SHA1 不匹配、本地目录/写入失败等
    Fatal(String),
}

/// reqwest 错误分类：URL/请求构造错误、重定向策略错误重试也不会恢复；
/// 其余（连接、超时、响应体读取中断等）都视为网络抖动，可重试。
fn reqwest_err_retryable(e: &reqwest::Error) -> bool {
    !(e.is_builder() || e.is_request() || e.is_redirect())
}

async fn fetch_one(client: &reqwest::Client, task: &DownloadTask) -> Result<bool, String> {
    if task.path.exists() {
        if task.sha1.is_empty() {
            // 没有 sha1 的任务（Fabric 那些纯 maven 库）只能按「非空文件」判断，
            // 否则每次启动都会把全部 Fabric 库重下一遍
            if std::fs::metadata(&task.path)
                .map(|m| m.len() > 0)
                .unwrap_or(false)
            {
                return Ok(false);
            }
        } else if let Some(actual) = sha1_file_async(&task.path).await {
            if actual.eq_ignore_ascii_case(&task.sha1) {
                return Ok(false);
            }
        }
    }

    if let Some(parent) = task.path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("创建目录失败 {parent:?}: {e}"))?;
    }

    const MAX_RETRIES: u32 = 3;
    let mut retries: u32 = 0;
    loop {
        match fetch_attempt(client, task).await {
            Ok(()) => return Ok(true),
            Err(FetchError::Fatal(msg)) => return Err(msg),
            Err(FetchError::Retryable(msg)) => {
                if retries >= MAX_RETRIES {
                    return Err(format!("重试 {MAX_RETRIES} 次后放弃，最后一次错误: {msg}"));
                }
                // 指数退避：500ms、1s、2s
                tokio::time::sleep(std::time::Duration::from_millis(500u64 << retries)).await;
                retries += 1;
            }
        }
    }
}

/// 单次下载尝试（不含重试逻辑），错误已按可重试性分类。
async fn fetch_attempt(client: &reqwest::Client, task: &DownloadTask) -> Result<(), FetchError> {
    let resp = client.get(&task.url).send().await.map_err(|e| {
        let msg = format!("请求失败: {e}");
        if reqwest_err_retryable(&e) {
            FetchError::Retryable(msg)
        } else {
            FetchError::Fatal(msg)
        }
    })?;

    let status = resp.status();
    if !status.is_success() {
        let msg = format!("HTTP {status}");
        return Err(
            if status.is_server_error() || status == reqwest::StatusCode::TOO_MANY_REQUESTS {
                FetchError::Retryable(msg)
            } else {
                FetchError::Fatal(msg)
            },
        );
    }

    let bytes = resp.bytes().await.map_err(|e| {
        let msg = format!("读取响应失败: {e}");
        if reqwest_err_retryable(&e) {
            FetchError::Retryable(msg)
        } else {
            FetchError::Fatal(msg)
        }
    })?;

    if !task.sha1.is_empty() {
        let actual = sha1_bytes(&bytes);
        if !actual.eq_ignore_ascii_case(&task.sha1) {
            return Err(FetchError::Fatal(format!(
                "SHA1 不匹配（期望 {}，实际 {}）",
                task.sha1, actual
            )));
        }
    }

    let path = task.path.clone();
    tokio::task::spawn_blocking(move || publish(&path, &bytes))
        .await
        .map_err(|e| FetchError::Fatal(format!("写入任务异常: {e}")))?
        .map_err(|e| FetchError::Fatal(format!("写入失败 {:?}: {e}", task.path)))?;

    Ok(())
}

pub fn sha1_bytes(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(bytes);
    hex(&h.finalize())
}

/// 流式计算 SHA1 时的读缓冲区大小（32KB）
const SHA1_BUF_SIZE: usize = 32 * 1024;

/// 同步版（会阻塞当前线程）：async 代码里请用 [`sha1_file_async`]
pub fn sha1_file(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    sha1_reader(std::io::BufReader::new(file)).ok()
}

/// 异步版：把整个「打开 + 循环读 + 哈希」丢进阻塞线程池，
/// 避免在 tokio worker 上同步读大文件（client.jar 20MB+）。
pub async fn sha1_file_async(path: &Path) -> Option<String> {
    // spawn_blocking 要求闭包持有 'static 数据，所以把路径 clone 一份 move 进去
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || sha1_file(&path))
        .await
        .ok() // JoinError（运行时正在关闭等）→ None，调用处会按「校验不了」处理
        .flatten()
}

/// 流式计算 SHA1：逐块读入固定缓冲区并 update，内存占用与文件大小无关。
fn sha1_reader(mut reader: impl Read) -> std::io::Result<String> {
    let mut h = Sha1::new();
    let mut buf = [0u8; SHA1_BUF_SIZE];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            return Ok(hex(&h.finalize()));
        }
        h.update(&buf[..n]);
    }
}

/// 查表法：每字节拆成两个十六进制字符，无 format!、无额外分配
fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

/// 同目录临时文件写完再替换。取消下载时，即使某次磁盘写入已经开始，
/// 阻塞线程也会完成这一次提交或清理，最终路径上不会出现半截缓存。
pub(crate) fn publish(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let (tmp, mut file) = loop {
        let tmp = path.with_file_name(format!(
            ".mc-{}-{}.part",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        match std::fs::File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    };
    let result = file.write_all(bytes);
    drop(file);
    if let Err(e) = result.and_then(|_| std::fs::rename(&tmp, path)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

fn checked_index(
    index: &super::version::AssetIndex,
    bytes: &[u8],
) -> Result<serde_json::Value, String> {
    if index.size > 0 && bytes.len() as u64 != index.size {
        return Err(format!(
            "资源索引 {} 大小不符：期望 {}，实际 {}",
            index.id,
            index.size,
            bytes.len()
        ));
    }
    let actual = sha1_bytes(bytes);
    if !actual.eq_ignore_ascii_case(&index.sha1) {
        return Err(format!(
            "资源索引 {} SHA1 不匹配：期望 {}，实际 {}",
            index.id, index.sha1, actual
        ));
    }
    let json: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("解析资源索引 {} 失败: {e}", index.id))?;
    if !json["objects"].is_object() {
        return Err(format!("资源索引 {} 缺少 objects 对象", index.id));
    }
    Ok(json)
}

fn save_asset_index(
    index: &super::version::AssetIndex,
    path: &Path,
    bytes: &[u8],
) -> Result<serde_json::Value, String> {
    let json = checked_index(index, bytes)?;
    publish(path, bytes).map_err(|e| format!("写入资源索引失败: {e}"))?;
    Ok(json)
}

impl Downloader {
    pub(crate) async fn asset_index(
        &self,
        index: &super::version::AssetIndex,
        path: &Path,
        on_download: impl FnOnce(),
    ) -> Result<serde_json::Value, String> {
        if index.sha1.len() != 40 || !index.sha1.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("资源索引 {} 缺少有效的 SHA1，无法验证", index.id));
        }
        match tokio::fs::read(path).await {
            Ok(bytes) => {
                if let Ok(json) = checked_index(index, &bytes) {
                    return Ok(json);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("读取资源索引失败: {e}")),
        }
        on_download();
        let response = self
            .client
            .get(&index.url)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|e| format!("下载资源索引失败: {e}"))?;
        let bytes = response
            .bytes()
            .await
            .map_err(|e| format!("读取资源索引失败: {e}"))?;
        save_asset_index(index, path, &bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::version::AssetIndex;

    #[tokio::test]
    async fn regression_cancel_interrupts_http_and_queue_then_allows_retry() {
        use tokio::io::AsyncReadExt;
        use tokio::time::{timeout, Duration};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("cancel-test-{}.jar", std::process::id()));
        let task = DownloadTask {
            url: format!("http://{}/large.jar", listener.local_addr().unwrap()),
            path: path.clone(),
            sha1: String::new(),
            size: 0,
        };
        let progress = Arc::new(AtomicUsize::new(0));
        let counter = progress.clone();
        let id = "cancel-test";
        let active = tokio::spawn(run_install(id, async move {
            let result = Downloader::new(1)
                .run_with_progress(
                    vec![task.clone(), task],
                    Arc::new(move |_, _| {
                        counter.fetch_add(1, Ordering::Relaxed);
                    }),
                )
                .await;
            Ok(result.downloaded)
        }));
        // 接收请求但不返回响应。取消不能等到 HTTP 的 120 秒超时。
        let limit = Duration::from_secs(3);
        let (mut socket, _) = timeout(limit, listener.accept()).await.unwrap().unwrap();
        let mut request = [0u8; 2048];
        assert!(
            timeout(limit, socket.read(&mut request))
                .await
                .unwrap()
                .unwrap()
                > 0
        );
        assert!(cancel_install("different-version").is_err());
        assert!(run_install(id, async { Ok(()) }).await.is_err());
        cancel_install(id).unwrap();
        let result = timeout(limit, active).await.unwrap().unwrap();
        assert_eq!(result.unwrap_err(), "安装已取消");
        assert_eq!(progress.load(Ordering::Relaxed), 0);
        assert!(!path.exists());
        assert!(cancel_install(id).is_err());
        assert_eq!(run_install(id, async { Ok(42) }).await.unwrap(), 42);
        assert!(cancel_install(id).is_err());
    }

    #[test]
    fn regression_bad_asset_index_must_not_replace_cache() {
        let good = br#"{"objects":{},"tag":"a"}"#;
        let corrupt = br#"{"objects":{},"tag":"b"}"#;
        let index = AssetIndex {
            id: "32".into(),
            sha1: sha1_bytes(good),
            size: good.len() as u64,
            ..Default::default()
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("index-test-{}.json", std::process::id()));
        std::fs::write(&path, good).unwrap();
        let result = save_asset_index(&index, &path, corrupt);
        let retained = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(
            result.is_err(),
            "等长、合法 JSON 但 SHA1 错误的响应居然被接受"
        );
        assert_eq!(retained, good);
    }

    #[tokio::test]
    async fn regression_bad_cache_redownloads_once_then_works_offline() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let body = r#"{"objects":{}}"#;
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/index", socket.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (mut stream, _) = socket.accept().await.unwrap();
            let mut buf = [0; 2048];
            stream.read(&mut buf).await.unwrap();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).await.unwrap();
        });
        let mut index = AssetIndex {
            id: "test".into(),
            url,
            sha1: sha1_bytes(body.as_bytes()).to_uppercase(),
            size: body.len() as u64,
        };
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("index-cache-{}.json", std::process::id()));
        std::fs::write(&path, b"broken").unwrap();
        let downloader = Downloader::new(1);
        let json = downloader.asset_index(&index, &path, || {}).await.unwrap();
        server.await.unwrap();
        let cached = downloader
            .asset_index(&index, &path, || panic!("缓存命中不应请求网络"))
            .await
            .unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(json, cached);
        index.size += 1;
        assert!(checked_index(&index, body.as_bytes()).is_err());
        index.size = 0;
        index.sha1 = sha1_bytes(b"{}");
        assert!(checked_index(&index, b"{}").is_err());
    }
}
