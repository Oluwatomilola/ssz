use crate::encode::SszEncode;

pub struct Vector<T, const N: usize> { 
  pub elements: [T; N],
}

impl<T: SszEncode, const N: usize> SszEncode for Vector<T, N> {
  fn is_fixed_size() -> bool {
    T::is_fixed_size()
  }

  fn size_hint(&self) -> usize {
    self.elements.iter().map(|e| e.size_hint()).sum()
  }

  fn encode(&self, buf: &mut Vec<u8>) {
    for el in &self.elements {
      el.encode(buf);
    }
  }
}
