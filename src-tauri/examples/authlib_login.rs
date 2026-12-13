//! 皮肤站登录联调：直接调用后端 authenticate，验证地址、网络与错误提示。
//!
//! 运行：
//!   cargo run --example authlib_login -- <server> <username> <password>

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("用法: authlib_login <server> <username> <password>");
        std::process::exit(2);
    }
    match mc_launcher_lib::core::authlib::authenticate(&args[1], &args[2], &args[3]).await {
        Ok(profile) => println!("登录成功：{} ({})", profile.name, profile.uuid),
        Err(err) => {
            eprintln!("登录失败：{err}");
            std::process::exit(1);
        }
    }
}
