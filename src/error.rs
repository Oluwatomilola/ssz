use thiserror::Error;

#[derive(Debug, Error)]
pub enum SszError {
  #[error("Invalid length")]
  InvalidLength,

  #[error("Invalid data")]
  InvalidData,

  #[error("Out of bounds")]
    OutOfBounds,
}