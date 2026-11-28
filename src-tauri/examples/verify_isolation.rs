//! 验证版本隔离：同一个版本，开/关隔离时 `--gameDir` 应该指向不同位置。
//!
//! 用法：cargo run --example verify_isolation

use std::path::Path;

fn main() {
    let game_dir = Path::new(r"C:\game\.minecraft");
    let version = "1.20.4";

    println!("游戏根目录: {}", game_dir.display());
    println!();

    for isolate in [true, false] {
        let work = mc_launcher_lib::core::paths::working_dir(game_dir, version, isolate);

        let vars = mc_launcher_lib::core::args::game_vars(
            version,
            &work,
            &game_dir.join("assets"),
            &game_dir.join("assets"), // legacy 版本才需要换成 resources/，这里演示现代版本
            "5",
            "Player",
            "00000000000000000000000000000000",
            "0",
            "legacy",
            "release",
        );

        println!(
            "隔离 {} → --gameDir = {}",
            if isolate { "开" } else { "关" },
            vars.get("game_directory").unwrap()
        );
        println!(
            "          assets = {}",
            vars.get("assets_root").unwrap()
        );
        println!(
            "          game_assets = {}",
            vars.get("game_assets").unwrap()
        );
        println!();
    }

    // 断言：隔离开时工作目录必须是 versions/<id>/
    let isolated = mc_launcher_lib::core::paths::working_dir(game_dir, version, true);
    assert!(isolated.ends_with("versions\\1.20.4") || isolated.ends_with("versions/1.20.4"));
    assert_eq!(
        mc_launcher_lib::core::paths::working_dir(game_dir, version, false),
        game_dir
    );

    println!("✓ 断言通过：隔离开 → versions/1.20.4/，关 → 根目录");
}
