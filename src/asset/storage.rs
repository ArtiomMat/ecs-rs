use std::{
    any::Any, collections::HashMap, mem::MaybeUninit, sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use crate::{
    asset::{asset::Asset, parser::Parser}, mem::{GenBit, GenBitSet},
};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Failed to stream")]
    Stream,
    #[error("Failed to parse")]
    Parse,
}

struct Slot<T> {
    /// When uninitialized is in loading state.
    state: OnceLock<Result<T, Error>>,
    loads: AtomicU32,
    path: String,
}

pub struct Storage<T> {
    /// Validity bitset of each slot.
    bitset: GenBitSet,
    /// Each bit index in [`Self::bitset`] refers to an index here.
    slots: Vec<Option<Slot<T>>>,
    path_to_gen_bit: HashMap<String, GenBit>,
    parser: Box<dyn Parser<Parsed = T>>,
}

pub trait AnyStorage: Any {
    fn find(&self, path: &String) -> Option<GenBit>;
}

impl<T> Storage<T> {
    pub fn get_slot(&self, gen_bit: GenBit) -> Option<&Slot<T>> {
        self.bitset
            .downgrade(gen_bit)
            .ok()
            .and_then(|index| self.slots[index as usize].as_ref())
    }

    pub fn get_slot_mut(&mut self, gen_bit: GenBit) -> Option<&mut Slot<T>> {
        self.bitset
            .downgrade(gen_bit)
            .ok()
            .and_then(|index| self.slots[index as usize].as_mut())
    }

    pub fn deref(&mut self, gen_bit: GenBit) -> bool {
        let Some(slot) = self.get_slot_mut(gen_bit) else {
            return false;
        };
        if slot.loads.fetch_sub(1, Ordering::AcqRel) == 0 {
            self.path_to_gen_bit.remove(&slot.path);

            // SAFETY: We know it is valid
            unsafe { self.reset_slot_unchecked(gen_bit) };
        }
        true
    }

    pub fn find(&self, path: &String) -> Option<GenBit> {
        self.path_to_gen_bit.get(&path).cloned()
    }

    pub fn acquire(&mut self, path: &String) -> GenBit {
        let gen_bit = self.bitset.acquire().or_else(|| {
            let new_size = self.bitset.capacity() * 2;

            self.slots.resize_with(new_size, None);
            self.bitset.grow(self.bitset.capacity() * 2);

            self.bitset.acquire()
        }).unwrap();

        self.path_to_gen_bit(path, gen_bit);

        gen_bit
    }

    /// # Safety
    /// Ensure that `get()` or `get_mut()` succeeded.
    unsafe fn reset_slot_unchecked(&mut self, gen_bit: GenBit) {
        unsafe { *self.slots.get_unchecked_mut(gen_bit.index() as usize) = None };
    }
}
