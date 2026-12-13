//! 全链路演练：复制 → 全量校验 → 发布，验证真实大目录下的完整性检查。
//!
//! 运行：
//!   cargo run --example migration_pipeline -- <源目录> <暂存目录> <最终目标>

use std::path::PathBuf;
use std::time::Instant;

use mc_launcher_lib::core::migration::Selection;
use mc_launcher_lib::core::migration_task::{copy_into, publish, verify_into};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("用法: migration_pipeline <源目录> <暂存目录> <最终目标>");
        std::process::exit(2);
    }
    let source = PathBuf::from(&args[1]);
    let staging = PathBuf::from(&args[2]);
    let target = PathBuf::from(&args[3]);
    let cancel = || false;

    let started = Instant::now();
    let (files, bytes) = copy_into(
        &source,
        &staging,
        Selection::default(),
        &cancel,
        |_, _, _| {},
    )
    .unwrap();
    println!(
        "复制完成：{} 个文件 / {:.2} MiB，{:.1} 秒",
        files,
        bytes as f64 / 1048576.0,
        started.elapsed().as_secs_f64()
    );

    let verify_start = Instant::now();
    let mut last = 0u64;
    let report = verify_into(
        &source,
        &staging,
        Selection::default(),
        &cancel,
        &mut |done, total, _| {
            if done >= last + 2000 {
                last = done;
                println!("  校验 {done}/{total}");
            }
        },
    )
    .unwrap();
    println!(
        "校验完成：{} 个文件，重拷 {} 个，{:.1} 秒",
        report.checked,
        report.recopied,
        verify_start.elapsed().as_secs_f64()
    );

    let publish_start = Instant::now();
    publish(&staging, &target).unwrap();
    println!(
        "发布完成：{:.1} 秒，目标 = {}",
        publish_start.elapsed().as_secs_f64(),
        target.display()
    );
}
