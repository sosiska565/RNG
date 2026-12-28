use std::path::PathBuf;

use clap::Parser;
use nix;
use rng_core::error::AppError;

#[derive(Parser)]
#[command(name = "rchown", about = "GNU chown rewritten in Rust")]
struct Cli {
    owner: String,
    #[arg(required = true)]
    path: Vec<PathBuf>,
}

fn main() -> Result<(), AppError> {
    let cli = Cli::parse();
    let mut has_errors = false;

    let (owner_str, group_str) = match cli.owner.split_once(':') {
        Some((o, g)) => (o, Some(g)),
        None => (cli.owner.as_str(), None),
    };

    let uid = if !owner_str.is_empty() {
        match nix::unistd::User::from_name(owner_str)? {
            Some(user) => Some(user.uid.as_raw()),
            None => {
                eprintln!("User {} not found.", owner_str);
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    let gid = match group_str {
        Some(g) if !g.is_empty() => match nix::unistd::Group::from_name(g)? {
            Some(group) => Some(group.gid.as_raw()),
            None => {
                eprintln!("Group {} not found.", g);
                std::process::exit(1);
            }
        },
        _ => None,
    };

    for file_path in cli.path {
        if let Err(e) = std::os::unix::fs::chown(&file_path, uid, gid) {
            eprintln!("{}: {}", file_path.display(), e);
            has_errors = true;
        }
    }

    if has_errors {
        std::process::exit(1);
    }

    Ok(())
}
