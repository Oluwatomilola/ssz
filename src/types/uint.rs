use crate::encode::SszEncode;
use crate::decode::SszDecode;
use crate::error::SszError;

macro_rules! impl_uint {
  ($type:ty, $size:expr) => {
    impl SszEncode for $type {
      fn is_fixed_size() -> bool {
        true
      }

      fn size_hint(&self) -> usize {
        $size
      }

      fn encode(&self, buf: &mut Vec<u8>) {
        buf.extend_from_slice(&self.to_le_bytes());
      }
    }

    impl SszDecode for $type {
      fn is_fixed_size() -> bool {
        true
      }

      fn decode(bytes: &[u8]) -> Result<Self, SszError> {
        if bytes.len() != $size {
          return Err(SszError::InvalidLength);
        }

        let mut array = [0u8; $size];
        array.copy_from_slice(bytes);

        Ok(<$type>::from_le_bytes(array))
      }
    }
  };
}

impl_uint!(u8, 1);
impl_uint!(u16, 2);
impl_uint!(u32, 4);
impl_uint!(u64, 8);
