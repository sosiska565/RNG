use std::{fs::Permissions, os::unix::fs::PermissionsExt, path::PathBuf};

use clap::Parser;
use nix;
use rng_core::error::AppError;

fn parse_octal_mode(s: &str) -> Result<u32, String> {
    u32::from_str_radix(s, 8).map_err(|e| format!("{}", e))
}

#[derive(Parser)]
#[command(name = "rchmod", about = "GNU chmod rewritten in Rust")]
struct Cli {
    #[arg(value_parser=parse_octal_mode)]
    rights: u32,
    #[arg(required = true)]
    file: Vec<PathBuf>,
}

fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    let mut has_errors = false;

    let perm = Permissions::from_mode(cli.rights);

    for file in cli.file {
        if let Err(e) = std::fs::set_permissions(&file, perm.clone()) {
            eprintln!("{}", e);
            has_errors = true;
        }
    }

    if has_errors {
        std::process::exit(1);
    }

    Ok(())
}
