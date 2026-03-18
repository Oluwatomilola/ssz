pub trait SszEncode {
  fn is_fixed_size() -> bool;
  fn size_hint(&self) -> usize;
  fn encode(&self, buf: &mut Vec<u8>);
}
