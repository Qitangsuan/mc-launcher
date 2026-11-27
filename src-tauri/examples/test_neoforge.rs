//! 验证 NeoForge 版本号映射（含 1.20.1 的 47.1.x 特例）。
//!
//! 用法：cargo run --example test_neoforge

#[tokio::main]
async fn main() {
    let cases = ["1.20.1", "1.20.2", "1.20.4", "1.21", "1.21.1", "1.21.4"];

    for game in cases {
        match mc_launcher_lib::core::forge::list_neoforge_versions(game).await {
            Ok(data) => {
                let latest = data.latest.clone().unwrap_or_else(|| "?".into());
                let recommended = data.recommended.clone().unwrap_or_else(|| "-".into());
                println!(
                    "  {game:8} → {} 个版本，latest={latest}，recommended={recommended}",
                    data.all.len()
                );
            }
            Err(e) => println!("  {game:8} → 失败：{e}"),
        }
    }
}
