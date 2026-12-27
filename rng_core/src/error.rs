use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Input/Output error")]
    IO(#[from] std::io::Error),
    #[error("Nix Errno")]
    NixErrno(#[from] nix::errno::Errno),
    #[error("Exit with error")]
    ExitError(#[from] Box<dyn std::error::Error>),
}
