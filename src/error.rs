use thiserror::Error;

#[derive(Error, Debug)]
pub enum KikiError {
    #[error("the folder '{0}' does not exist")]
    NoSuchFolder(String),

    #[error("could not start cargo in '{path}': {source}")]
    CargoStart {
        path: String,
        source: std::io::Error,
    },

    #[error("cargo could not check this folder: {0}")]
    CargoFailed(String),

    #[error("Kiki's built-in data is broken: {0}")]
    Data(#[from] serde_json::Error),

    #[error("could not read or write Kiki's notebook: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, KikiError>;
