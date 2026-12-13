//! 只做全量校验：比对源目录与副本，报告需要重拷的文件数。
//!
//! 运行：
//!   cargo run --example migration_verify -- <源目录> <副本目录>

use std::path::PathBuf;
use std::time::Instant;

use mc_launcher_lib::core::migration::Selection;
use mc_launcher_lib::core::migration_task::verify_into;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("用法: migration_verify <源目录> <副本目录>");
        std::process::exit(2);
    }
    let source = PathBuf::from(&args[1]);
    let staging = PathBuf::from(&args[2]);
    let cancel = || false;
    let started = Instant::now();
    let report = verify_into(
        &source,
        &staging,
        Selection::default(),
        &cancel,
        &mut |_, _, _| {},
    )
    .unwrap();
    println!(
        "校验：{} 个文件，重拷 {} 个，{:.1} 秒",
        report.checked,
        report.recopied,
        started.elapsed().as_secs_f64()
    );
}
