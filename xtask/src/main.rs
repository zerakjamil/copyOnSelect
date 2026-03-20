use std::env;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: xtask <command>");
        std::process::exit(1);
    }

    match args[1].as_str() {
        "build" => {
            println!("Running custom build task...");
            let status = Command::new("cargo")
                .args(["build", "--release"])
                .status()
                .expect("Failed to build");
            if !status.success() {
                std::process::exit(status.code().unwrap_or(1));
            }
        }
        _ => {
            eprintln!("Unknown command");
            std::process::exit(1);
        }
    }
}
