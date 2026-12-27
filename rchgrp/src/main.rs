use std::path::PathBuf;

use clap::Parser;
use nix;
use rng_core::error::AppError;

#[derive(Parser)]
#[command(name = "rchgrp", about = "GNU chgrp rewritten in Rust")]
struct Cli {
    group: String,
    #[arg(required = true)]
    path: Vec<PathBuf>,
}

fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    let mut has_errors = false;

    let res = nix::unistd::Group::from_name(&cli.group)?;

    if res.is_none() {
        eprintln!("Group {} not found.", cli.group);
        std::process::exit(1);
    }

    for file_path in cli.path {
        let res =
            std::os::unix::fs::chown(&file_path, None, Some(res.clone().unwrap().gid.as_raw()));
        if let Err(e) = res {
            eprintln!("{}", e);
            has_errors = true;
        }
    }

    if has_errors {
        std::process::exit(1);
    }

    Ok(())
}
