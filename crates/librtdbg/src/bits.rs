use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone)]
pub struct Bits {
    inner: Vec<bool>,
}

#[derive(Debug, Copy, Clone)]
pub struct FixedBits<const SIZE: usize> {
    inner: [bool; SIZE],
}

impl Deref for Bits {
    type Target = Vec<bool>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for Bits {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl<const SIZE: usize> Deref for FixedBits<SIZE> {
    type Target = [bool; SIZE];

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<const SIZE: usize> DerefMut for FixedBits<SIZE> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

impl Bits {
    pub fn new() -> Bits {
        Bits { inner: Vec::new() }
    }

    pub fn new_with_size(size: usize) -> Bits {
        Bits {
            inner: vec![false; size],
        }
    }
}

impl<const SIZE: usize> FixedBits<SIZE> {
    pub fn to_bits(self) -> Bits {
        Bits {
            inner: self.inner.to_vec(),
        }
    }
}

macro_rules! impl_fixed {
    ($($t:ty),*) => {$(
        impl From<$t> for FixedBits<{ <$t>::BITS as usize }> {
            fn from(x: $t) -> Self {
                Self {inner: std::array::from_fn(|i| (x >> i) & 1 == 1) }
            }
        }

        impl From<FixedBits<{ <$t>::BITS as usize }>> for $t {
            fn from(b: FixedBits<{ <$t>::BITS as usize }>) -> Self {
                b.inner.iter().rev().fold(0, |acc, &bit| (acc << 1) | <$t>::from(bit))
            }
        }
    )*};
}

impl_fixed!(u8, u16, u32, u64, u128);
