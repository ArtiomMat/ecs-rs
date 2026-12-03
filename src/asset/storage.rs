use std::{
    any::Any,
    collections::HashMap,
    io::BufRead,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
};

use crate::{
    asset::{
        ParseError, StreamError,
        parser::{self, Parser},
    }, mem::{BitSet, GenBit, GenBitSet, sync_vec::SyncVec},
};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Failed to stream")]
    Stream(StreamError),
    #[error("Failed to parse")]
    Parse(ParseError),
}

struct Slot<T> {
    /// When uninitialized is in loading state.
    state: OnceLock<Result<T, Error>>,
    refs: AtomicU32,
    path: String,
}

pub struct Storage<T> {
    /// Validity bitset of each slot.
    /// Not generational because it's impossible to have stale asset handles due to ref-counting.
    bitset: BitSet,
    /// Each bit index in [`Self::bitset`] refers to an index here.
    slots: Vec<Option<Slot<T>>>,
    path_to_gen_bit: HashMap<String, usize>,
    parser: Box<dyn Parser<Parsed = T>>,
}

pub trait AnyStorage: Any + Send + Sync {
    fn find(&self, path: &String) -> Option<usize>;
    fn parse_and_store(
        &mut self,
        stream_result: &mut Result<Box<dyn BufRead>, StreamError>,
        bit: usize,
    ) -> bool;
}

impl<T> Storage<T>
where
    T: Send + Sync + 'static,
{
    pub fn new() -> Self {
        let mut slots = Vec::with_capacity(1);
        slots.resize_with(1, || None);
        Self {
            bitset: BitSet::with_capacity(1),
            slots,
            path_to_gen_bit: HashMap::new(),
            parser: Box::new(parser::FailingParser::<T>::new()),
        }
    }

    pub fn get_slot(&self, bit: usize) -> Option<&Slot<T>> {
        if self.bitset.contains(bit) {
            self.slots[bit].as_ref()
        } else {
            None
        }
    }

    pub fn deref(&mut self, bit: usize) -> bool {
        let Some(slot) = self.get_slot(bit) else {
            return false;
        };
        if slot.refs.fetch_sub(1, Ordering::AcqRel) == 0 {
            // SAFETY: We know it is valid
            unsafe { self.evict_unchecked(bit) };
        }
        true
    }

    pub fn evict(&mut self, bit: usize) -> bool {
        if self.get_slot(bit).is_none() {
            return false;
        }
        // SAFETY: We know it is valid
        unsafe { self.evict_unchecked(bit) };
        true
    }

    pub fn find(&self, path: &String) -> Option<usize> {
        self.path_to_gen_bit.get(path).cloned()
    }

    pub fn acquire(&mut self, path: String) -> usize {
        let bit = self.bitset.zeroes().next();
        let bit = bit.unwrap_or_else(|| {
            let bit = self.bitset.capacity();
            let new_size = self.bitset.capacity() * 2;

            self.slots.resize_with(new_size, || None);
            self.bitset.grow(self.bitset.capacity() * 2);

            bit
        });

        self.bitset.insert(bit);
        self.path_to_gen_bit.insert(path.clone(), bit);

        self.slots[bit] = Some(Slot {
            state: OnceLock::new(),
            refs: AtomicU32::new(1),
            path: path,
        });

        bit
    }

    pub fn store(&mut self, bit: usize, result: Result<T, Error>) -> bool {
        if self.get_slot(bit).is_none() {
            return false;
        }
        // SAFETY: We know it is valid
        unsafe { self.store_unchecked(bit, result) };
        true
    }

    fn parse_and_store(&mut self, r: &mut dyn BufRead, bit: usize) -> bool {
        let result = self.parser.parse(r).map_err(|e| Error::Parse(e));
        self.store(bit, result)
    }

    // TODO: Useless because accessing the storage would deadlock anyway, because the worker needs it to actually make the wait stop(by loading into it).
    // fn wait(&self, bit: usize) -> bool {
    //     if self.get_slot(gen_bit).is_none() {
    //         return false;
    //     }
    //     self.slots[gen_bit.index() as usize]
    //         .as_ref()
    //         .expect("Must exist")
    //         .state
    //         .wait();
    //     true
    // }

    /// # Panics
    /// If the slot is `None`.
    ///
    /// # Safety
    /// Ensure that `get()` or `get_mut()` succeeded.
    unsafe fn store_unchecked(&mut self, bit: usize, result: Result<T, Error>) -> bool {
        // SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe { self.slots.get_unchecked_mut(bit) }
            .as_mut()
            .unwrap();
        slot.state.set(result).is_ok()
    }

    /// # Safety
    /// Ensure that `get()` or `get_mut()` succeeded.
    unsafe fn evict_unchecked(&mut self, bit: usize) {
        // SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe { self.slots.get_unchecked_mut(bit) };

        let path = std::mem::take(&mut slot.as_mut().unwrap().path);
        self.path_to_gen_bit.remove(&path);

        *slot = None;
    }
}

impl<T> AnyStorage for Storage<T>
where
    T: Send + Sync + 'static,
{
    fn find(&self, path: &String) -> Option<usize> {
        self.find(path)
    }

    fn parse_and_store(
        &mut self,
        stream_result: &mut Result<Box<dyn BufRead>, StreamError>,
        bit: usize,
    ) -> bool {
        match stream_result {
            Ok(r) => self.parse_and_store(r, bit),
            Err(e) => self.store(bit, Err(Error::Stream(e.clone()))),
        }
    }
}
