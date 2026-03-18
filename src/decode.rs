use crate::error::SszError;

pub trait SszDecode: Sized {
  fn is_fixed_size() -> bool;
  fn decode(bytes: &[u8]) -> Result<Self, SszError>;
}
