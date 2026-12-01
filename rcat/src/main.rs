use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
};

use clap::Parser;

#[derive(Parser)]
#[command(name = "rcat", about = "GNU cat rewritten in Rust")]
struct Cli {
    #[arg(short, long)]
    number: bool,

    files: Vec<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut line_num = 1;
    let mut has_error = false;
    let mut out = io::stdout().lock(); // Захватываем вывод один раз

    if cli.files.is_empty() {
        let mut stdin = io::stdin().lock();
        let mut buff = String::new();
        loop {
            buff.clear();
            if stdin.read_line(&mut buff)? == 0 {
                break;
            }
            if cli.number {
                write!(out, "{:6}\t{}", line_num, buff)?;
                line_num += 1;
            } else {
                write!(out, "{}", buff)?;
            }
            out.flush()?;
        }
        return Ok(());
    }

    for path in cli.files {
        match std::fs::read(&path) {
            Ok(result) => {
                let text = String::from_utf8_lossy(&result);
                if cli.number {
                    for line in text.split_inclusive('\n') {
                        write!(out, "{:6}\t{}", line_num, line)?;
                        line_num += 1;
                    }
                } else {
                    write!(out, "{}", text)?;
                }
            }
            Err(e) => {
                eprintln!("rcat: {}: {}", path.display(), e);
                has_error = true;
            }
        }
    }

    if has_error {
        std::process::exit(1);
    }

    Ok(())
}
