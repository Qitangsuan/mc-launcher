//! 启动器共享的服务器收藏，不改动游戏的 servers.dat。
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    net::Ipv6Addr,
    path::{Path, PathBuf},
    sync::Mutex,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Server {
    pub name: String,
    pub address: String,
}

// 同一启动器中的读、改、写必须串行，否则两个窗口同时添加会丢掉一条。
static LOCK: Mutex<()> = Mutex::new(());
const DEFAULT_PORT: u16 = 25565;

/// 不做 DNS 查询。省略默认端口；IPv6 使用方括号与端口分隔。
fn normalize_address(input: &str) -> Result<String, String> {
    let input = input.trim();
    if input.is_empty()
        || input.len() > 261
        || input.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("请输入有效的服务器地址".into());
    }
    let (host, port) = if let Some(rest) = input.strip_prefix('[') {
        let (ip, suffix) = rest.split_once(']').ok_or("IPv6 地址缺少右括号")?;
        let ip = ip.parse::<Ipv6Addr>().map_err(|_| "IPv6 地址格式不正确")?;
        let port = if suffix.is_empty() {
            None
        } else {
            Some(suffix.strip_prefix(':').ok_or("端口格式不正确")?)
        };
        (format!("[{ip}]"), port)
    } else if let Ok(ip) = input.parse::<Ipv6Addr>() {
        (format!("[{ip}]"), None)
    } else {
        let (host, port) = input
            .split_once(':')
            .map_or((input, None), |(h, p)| (h, Some(p)));
        let host = host.strip_suffix('.').unwrap_or(host);
        if host.len() > 253
            || host.split('.').any(|s| {
                s.is_empty()
                    || s.len() > 63
                    || !s
                        .chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            })
        {
            return Err("请填写主机名或 IP 地址，不含协议和路径".into());
        }
        (host.to_lowercase(), port)
    };
    let port = match port {
        None => DEFAULT_PORT,
        Some(p) => p
            .parse::<u16>()
            .ok()
            .filter(|&n| n > 0 && p.bytes().all(|b| b.is_ascii_digit()))
            .ok_or("端口必须为 1 到 65535 之间的整数")?,
    };
    Ok(if port == DEFAULT_PORT {
        host
    } else {
        format!("{host}:{port}")
    })
}

pub struct ServerStore(PathBuf);

impl ServerStore {
    pub fn launcher() -> Self {
        Self(super::paths::launcher_dir().join("servers.json"))
    }

    pub fn list(&self) -> Result<Vec<Server>, String> {
        self.access(None)
    }

    pub fn add(&self, name: &str, address: &str) -> Result<Vec<Server>, String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err("服务器名称应为 1 到 64 个可见字符".into());
        }
        self.access(Some(Change::Add(Server {
            name: name.to_owned(),
            address: normalize_address(address)?,
        })))
    }

    pub fn remove(&self, address: &str) -> Result<Vec<Server>, String> {
        self.access(Some(Change::Remove(normalize_address(address)?)))
    }

    fn access(&self, change: Option<Change>) -> Result<Vec<Server>, String> {
        let _guard = LOCK.lock().map_err(|_| "服务器列表锁异常")?;
        let (mut servers, corrupt): (Vec<Server>, bool) = match fs::read(&self.0) {
            Ok(bytes) => match serde_json::from_slice(&bytes) {
                Ok(items) => (items, false),
                Err(_) => (Vec::new(), true),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => (Vec::new(), false),
            Err(e) => return Err(format!("读取服务器列表失败：{e}")),
        };
        match change {
            None => return Ok(servers),
            Some(Change::Add(server)) => {
                if servers.iter().any(|s| s.address == server.address) {
                    return Err("该服务器地址已添加".into());
                }
                servers.push(server);
            }
            Some(Change::Remove(address)) => {
                let index = servers
                    .iter()
                    .position(|s| s.address == address)
                    .ok_or("未找到该服务器")?;
                servers.remove(index);
            }
        }
        save(&self.0, &servers, corrupt).map_err(|e| format!("保存服务器列表失败：{e}"))?;
        Ok(servers)
    }
}

enum Change {
    Add(Server),
    Remove(String),
}

fn save(path: &Path, servers: &[Server], corrupt: bool) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    // 读取损坏文件不改磁盘，首次重新保存时先留存原始字节。
    if corrupt {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        fs::copy(path, path.with_extension(format!("json.{stamp}.bak")))?;
    }
    let temp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let data = serde_json::to_vec_pretty(servers)?;
    if let Err(e) = fs::write(&temp, data).and_then(|_| fs::rename(&temp, path)) {
        let _ = fs::remove_file(temp);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_store(tag: &str, test: impl FnOnce(&ServerStore)) {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/test-temp")
            .join(format!("servers-{}-{tag}", std::process::id()));
        fs::create_dir_all(dir.parent().unwrap()).unwrap();
        fs::create_dir(&dir).unwrap();
        let store = ServerStore(dir.join("servers.json"));
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| test(&store)));
        fs::remove_dir_all(dir).unwrap();
        if let Err(e) = result {
            std::panic::resume_unwind(e);
        }
    }

    #[test]
    fn read_write_round_trip_and_remove() {
        with_store("roundtrip", |store| {
            assert!(store.list().unwrap().is_empty());
            assert!(!store.0.exists());
            let first = store.add("  生存服  ", " Play.Example.org ").unwrap();
            assert_eq!(
                first,
                vec![Server {
                    name: "生存服".into(),
                    address: "play.example.org".into()
                }]
            );
            let both = store.add("生存服", "play.example.org:25566").unwrap();
            assert_eq!(ServerStore(store.0.clone()).list().unwrap(), both);
            assert_eq!(store.remove("play.example.org:25566").unwrap(), first);
            store.remove("play.example.org:25565").unwrap();
            assert!(store.list().unwrap().is_empty());
            assert!(store.remove("play.example.org").is_err());
        });
    }

    #[test]
    fn duplicate_address_does_not_overwrite() {
        with_store("duplicate", |store| {
            let first = store.add("原名称", "example.org").unwrap();
            assert!(store.add("另一个名称", " EXAMPLE.org:25565 ").is_err());
            assert_eq!(store.list().unwrap(), first);
        });
    }

    #[test]
    fn corrupt_json_falls_back_and_preserves_original() {
        with_store("corrupt", |store| {
            let bad = b"[{broken";
            fs::write(&store.0, bad).unwrap();
            assert!(store.list().unwrap().is_empty());
            assert_eq!(fs::read(&store.0).unwrap(), bad);
            let added = store.add("本地", "localhost").unwrap();
            assert_eq!(store.list().unwrap(), added);
            let backup = fs::read_dir(store.0.parent().unwrap())
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|p| p.extension().unwrap() == "bak")
                .unwrap();
            assert_eq!(fs::read(backup).unwrap(), bad);
        });
    }

    #[test]
    fn validates_host_and_port() {
        for invalid in [
            "",
            ":25565",
            "bad host",
            "https://host",
            "host:0",
            "host:65536",
            "host:abc",
            "[::1",
        ] {
            assert!(normalize_address(invalid).is_err(), "{invalid}");
        }
        assert_eq!(normalize_address("::1").unwrap(), "[::1]");
        assert_eq!(normalize_address("[::1]:25566").unwrap(), "[::1]:25566");
    }
}
