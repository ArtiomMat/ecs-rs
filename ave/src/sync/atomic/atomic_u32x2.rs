use crate::sync::atomic::{AtomicU64, Ordering};

#[repr(transparent)]
pub struct AtomicU32x2(AtomicU64);

type Type = [u32; 2];

impl AtomicU32x2 {
    fn to_u64(x: Type) -> u64 {
        (x[0] as u64) | (x[1] as u64) << 32
    }

    fn from_u64(x: u64) -> Type {
        [x as u32, (x >> 32) as u32]
    }

    pub fn new(x: Type) -> Self {
        Self(AtomicU64::new(Self::to_u64(x)))
    }

    pub fn load(&self, order: Ordering) -> Type {
        Self::from_u64(self.0.load(order))
    }

    pub fn compare_exchange(&self, current: Type, new: Type, success: Ordering, failure: Ordering) -> Result<Type, Type> {
        match self.0.compare_exchange(Self::to_u64(current), Self::to_u64(new), success, failure) {
            Ok(x) => Ok(Self::from_u64(x)),
            Err(x) => Err(Self::from_u64(x)),
        }
    }

    pub fn swap(&self, x: Type, order: Ordering) -> Type {
        Self::from_u64(self.0.swap(Self::to_u64(x), order))
    }
}
