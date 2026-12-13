//! 只读预检：对指定游戏目录生成迁移计划并打印摘要，不复制任何文件。
//!
//! 运行：
//!   cargo run --example plan_migration -- <源目录> <目标目录>
//!
//! 目标目录可以不存在——计划器只在它的上级目录做一次可写探针。

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("用法: plan_migration <源目录> <目标目录>");
        std::process::exit(2);
    }
    let source = PathBuf::from(&args[1]);
    let target = &args[2];

    match mc_launcher_lib::core::migration::plan_with_source(&source, target, 0) {
        Ok(plan) => {
            println!("plan_id        : {}", plan.plan_id);
            println!("源目录         : {}", plan.source_dir);
            println!("目标目录       : {}", plan.target_dir);
            println!("可以开始       : {}", plan.can_proceed);
            println!(
                "目标状态       : 存在={} 空={} 可写={} 可用={:.2} GiB",
                plan.target.exists,
                plan.target.empty,
                plan.target.writable,
                plan.target.free_bytes as f64 / 1024.0 / 1024.0 / 1024.0
            );
            println!(
                "必复制         : {} 个文件 / {:.2} MiB（实际占用估算 {:.2} MiB）",
                plan.totals.include_files,
                plan.totals.include_bytes as f64 / 1048576.0,
                plan.totals.include_estimated_bytes as f64 / 1048576.0
            );
            println!(
                "所需空间       : {:.2} MiB（含 5% / 512 MiB 余量）",
                plan.totals.required_bytes as f64 / 1048576.0
            );
            println!(
                "日志与崩溃报告 : {} 个文件 / {:.2} MiB",
                plan.totals.logs_files,
                plan.totals.logs_bytes as f64 / 1048576.0
            );
            println!(
                "游戏自带 Java  : {} 个文件 / {:.2} MiB",
                plan.totals.runtime_files,
                plan.totals.runtime_bytes as f64 / 1048576.0
            );
            println!(
                "可选额外空间   : {:.2} MiB（全部勾选时）",
                plan.totals.optional_extra_bytes as f64 / 1048576.0
            );
            println!(
                "未识别         : {} 项 / {} 个文件 / {:.2} MiB",
                plan.unknown_summary.entries,
                plan.unknown_summary.files,
                plan.unknown_summary.bytes as f64 / 1048576.0
            );
            println!();
            println!("分类：");
            for c in &plan.categories {
                println!(
                    "  [{}] {} — {} 个文件 / {:.2} MiB{}",
                    c.mode,
                    c.label,
                    c.files,
                    c.bytes as f64 / 1048576.0,
                    if c.required { "" } else { "（默认不复制）" }
                );
                for e in c.examples.iter().take(3) {
                    println!("      例: {e}");
                }
            }
            if !plan.unknown.is_empty() {
                println!();
                println!("未识别条目：");
                for u in &plan.unknown {
                    println!(
                        "  {}  ({} 个文件 / {:.2} MiB)",
                        u.relative,
                        u.files,
                        u.bytes as f64 / 1048576.0
                    );
                }
            }
            if !plan.blockers.is_empty() {
                println!();
                println!("阻塞项：");
                for b in &plan.blockers {
                    println!("  ! {b}");
                }
            }
            if !plan.warnings.is_empty() {
                println!();
                println!("提示：");
                for w in &plan.warnings {
                    println!("  - {w}");
                }
            }
        }
        Err(err) => {
            eprintln!("生成计划失败：{err}");
            std::process::exit(1);
        }
    }
}
