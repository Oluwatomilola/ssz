use crate::{encode::SszEncode, decode::SszDecode, error::SszError};

impl SszEncode for bool {
  fn is_fixed_size() -> bool {
    true
  }

  fn size_hint(&self) -> usize {
    1
  }

  fn encode(&self, buf: &mut Vec<u8>) {
    buf.push(if *self { 1 } else { 0 });
  }
}

impl SszDecode for bool {
  fn is_fixed_size() -> bool {
    true
  }

  fn decode(bytes: &[u8]) -> Result<Self, SszError> {
    match bytes {
      [0] => Ok(false),
      [1] => Ok(true),
      _ => Err(SszError::InvalidData),
    }
  }
}