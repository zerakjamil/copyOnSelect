use clap::Parser;
use copy_on_select_core::hook::start_hook;
use std::process;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run as a background daemon
    #[arg(short, long)]
    daemon: bool,
}

#[cfg(unix)]
fn daemonize_process() {
    use daemonize::Daemonize;
    let daemon = Daemonize::new();
    match daemon.start() {
        Ok(_) => println!("Successfully daemonized"),
        Err(e) => {
            eprintln!("Error daemonizing: {}", e);
            process::exit(1);
        }
    }
}

#[cfg(not(unix))]
fn daemonize_process() {
    println!("Daemonization natively supported mainly on Unix. Running in foreground instead...");
}

fn main() {
    let args = Args::parse();

    if args.daemon {
        println!("Moving to background...");
        daemonize_process();
    } else {
        println!("Running in foreground...");
    }

    if let Err(e) = start_hook() {
        eprintln!("Error starting hook: {:?}", e);
        process::exit(1);
    }
}
