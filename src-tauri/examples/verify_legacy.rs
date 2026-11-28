//! 验证 legacy 资源映射：用本机已装的 1.0（asset index = pre-1.6）实测。
//!
//! 用法：cargo run --example verify_legacy

use std::path::PathBuf;

use mc_launcher_lib::core::prepare;

fn main() {
    let game_dir = mc_launcher_lib::core::paths::default_game_dir();
    let assets_dir = game_dir.join("assets");
    let index_path = assets_dir.join("indexes").join("pre-1.6.json");

    println!("游戏目录: {}", game_dir.display());
    println!("索引文件: {}", index_path.display());

    if !index_path.exists() {
        println!("✗ 索引不存在，先装 1.0 或让它下载一次资源");
        return;
    }

    let text = std::fs::read_to_string(&index_path).expect("读索引失败");
    let json: serde_json::Value = serde_json::from_str(&text).expect("解析索引失败");

    let layout = prepare::detect_layout(&json);
    println!("检测到的布局: {layout:?}");

    // 用隔离目录模拟（1.0 隔离后 resources 在 versions/1.0/ 下）
    let work: PathBuf = game_dir.join("versions").join("1.0");
    let target = prepare::build_legacy_assets(&json, &assets_dir, &work, "pre-1.6")
        .expect("建立映射失败");

    match target {
        Some(dir) => {
            let count = count_files(&dir);
            println!("映射目标: {}", dir.display());
            println!("已映射文件数: {count}");
            if count > 0 {
                println!("✓ legacy 资源映射生效");
            } else {
                println!("⚠ 目标目录是空的——objects 里可能还没有对应文件");
            }
        }
        None => println!("这是现代布局（Direct），不需要映射"),
    }
}

fn count_files(dir: &std::path::Path) -> usize {
    let mut n = 0;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            n += count_files(&path);
        } else {
            n += 1;
        }
    }
    n
}
