//! 真实复制演练：把一套游戏目录复制到目标暂存目录，验证文件数与耗时。
//!
//! 运行：
//!   cargo run --example migration_copy -- <源目录> <暂存目标> [logs=1] [runtime=1] [unknown=1]

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("用法: migration_copy <源目录> <暂存目标> [logs] [runtime] [unknown]");
        std::process::exit(2);
    }
    let source = PathBuf::from(&args[1]);
    let staging = PathBuf::from(&args[2]);
    let flag = |i: usize| args.get(i).map(|v| v == "1").unwrap_or(false);
    let selection = mc_launcher_lib::core::migration::Selection {
        logs: flag(3),
        runtime: flag(4),
        unknown: flag(5),
    };

    let started = Instant::now();
    let mut last_print = Instant::now();
    let mut printed = 0u64;
    let cancel = || false;
    let result = mc_launcher_lib::core::migration_task::copy_into(
        &source,
        &staging,
        selection,
        &cancel,
        |files, bytes, current| {
            if last_print.elapsed().as_millis() >= 5000 || files >= printed + 2000 {
                printed = files;
                last_print = Instant::now();
                println!(
                    "{} 个文件 / {:.1} MiB  当前: {}",
                    files,
                    bytes as f64 / 1048576.0,
                    current
                );
            }
        },
    );

    match result {
        Ok((files, bytes)) => println!(
            "完成：{} 个文件 / {:.2} MiB，耗时 {:.1} 秒",
            files,
            bytes as f64 / 1048576.0,
            started.elapsed().as_secs_f64()
        ),
        Err(err) => {
            eprintln!("复制失败：{err}");
            std::process::exit(1);
        }
    }
}
