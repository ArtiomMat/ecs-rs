use std::{collections::HashMap, io::BufRead};

use crate::amn::{SharedLoader, parser::LoadingParser};

use crate::sync;
use crate::sync::{
    ConcurrentVec, Mutex, OnceLock, SyncUnsafeCell,
    atomic::{AtomicU32, Ordering},
};

use crate::{
    amn::{
        StreamError,
        asset::Error,
        parser::{self},
    },
    mem::{GenBit, GenBitSet},
};

pub struct SlotState<T> {
    /// When uninitialized is in loading state.
    pub state: OnceLock<Result<T, Error>>,
    refs: AtomicU32,
    path: String,
}

pub type UnsafeSlot<T> = SyncUnsafeCell<Option<SlotState<T>>>;

pub struct Storage<T> {
    /// Validity bitset of each slot.
    ///
    /// Generational because assets may be evicted before they finish loading,
    /// leading to workers overriding new ones, even if there is one worker that
    /// sequentially loads and evicts it is better to play it safe.
    bitset: Mutex<GenBitSet>,
    /// A slot is the actual owner of asset memory, each [`Asset`] points here.
    ///
    /// Each bit index in [`Self::bitset`] refers to an index here.
    ///
    /// [`SyncVec`] only gives `&T` so [`UnsafeSlot`] gives us interior mutability.
    /// We require mutability for eviction, to reset a 0-refrence slot to `None`.
    ///
    /// # Safety
    /// Due to use of [`UnsafeSlot`] we need to ensure the following **VITAL** invariants hold:
    /// - The refcount of a slot must always mirror the count of living [`Asset`]s
    ///   indexing it. Almost all soundness relies on this invariant.
    /// - As long as the refcount is non-zero the slot **must remain `Some`**. This is because
    ///   at any given moment there may exist references to the slot that assume it's valid.
    /// - [`Storage::bitset`] must always reflect the validity of each slot.
    /// - Already partly upheld by [`SyncVec`], each valid slot must not change its memory address
    ///   from the moment of initial allocation. This includes **swapping it or moving it out**.
    slots: ConcurrentVec<UnsafeSlot<T>>,
    path_to_bit: Mutex<HashMap<String, GenBit>>,
    parser: Mutex<Box<dyn LoadingParser<Parsed = T>>>,
}

impl<T> Storage<T>
where
    T: Send + Sync + 'static,
{
    pub fn new() -> Self {
        Self {
            bitset: Mutex::new(GenBitSet::new(1)),
            slots: ConcurrentVec::new_extended(1, || Default::default()),
            path_to_bit: Mutex::new(HashMap::new()),
            parser: Mutex::new(Box::new(parser::FailingParser::<T>::new())),
        }
    }

    /// # Asserts
    /// Debug asserts that the bit exists.
    ///
    /// # Safety
    /// While this is safe it's crucial to understand implications.
    pub fn get_unsafe_slot(&self, bit: GenBit) -> Option<&UnsafeSlot<T>> {
        let bitset = self.bitset.lock().unwrap();
        debug_assert!(bitset.contains(bit));
        self.slots.get(bit.index())
    }

    pub fn replace_parser(
        &self,
        p: impl LoadingParser<Parsed = T> + 'static,
    ) -> Box<dyn LoadingParser<Parsed = T>> {
        std::mem::replace(&mut *self.parser.lock().unwrap(), Box::new(p))
    }

    unsafe fn get_slot_unchecked(&self, bit: GenBit) -> Option<&SlotState<T>> {
        unsafe { self.slots[bit.index()].with(|p| p.as_ref_unchecked().as_ref()) }
    }

    /// Returns `true` if succeeded, `false` if the bit doesn't exist.
    #[must_use]
    pub fn increment_refcount(&self, bit: GenBit) -> bool {
        let bitset = self.bitset.lock().unwrap();
        if !bitset.contains(bit) {
            return false;
        }
        let Some(slot) = (unsafe { self.get_slot_unchecked(bit) }) else {
            return false;
        };
        _ = slot.refs.fetch_add(1, Ordering::AcqRel);
        true
    }

    /// Returns `true` if succeeded, `false` if the bit doesn't exist.
    #[must_use]
    pub fn decrement_refcount(&self, bit: GenBit) -> bool {
        let mut bitset = self.bitset.lock().unwrap();
        if !bitset.contains(bit) {
            return false;
        }
        let Some(slot) = (unsafe { self.get_slot_unchecked(bit) }) else {
            return false;
        };
        if slot.refs.fetch_sub(1, Ordering::AcqRel) == 1 {
            // TODO: STALE SAFETY: We know it is valid
            unsafe { self.evict_unchecked(&mut bitset, bit) };
        }
        true
    }

    //     /// Returns `true` if succeeded, `false` if the bit doesn't exist.
    //     #[must_use]
    //     pub fn evict(&self, bit: GenBit) -> bool {
    //         let Some(slot) = self.get_slot(bit) else {
    //             return false;
    //         };
    //
    //         if slot.refs.load(Ordering::Acquire) != 0 {
    //             // We can't evict a referenced slot
    //             return false;
    //         }
    //
    //         // TODO: STALE SAFETY: We know it is valid and refs is 0
    //         unsafe { self.evict_unchecked(bit) };
    //         true
    //     }

    /// Returns the bit to which the string belongs to, otherwise `None` if the bit doesn't exist.
    pub fn find(&self, path: &String) -> Option<GenBit> {
        self.path_to_bit.lock().unwrap().get(path).cloned()
    }

    #[must_use]
    pub fn acquire(&self, path: String) -> GenBit {
        // // Acquire from evict
        // crate::sync::atomic::fence(Ordering::Acquire);

        let mut bitset = self.bitset.lock().unwrap();

        let bit = bitset.acquire();
        let bit = bit.unwrap_or_else(|| {
            let new_size = bitset.capacity() * 2;

            if let Err(size) = self.slots.resize_with(new_size, || Default::default()) {
                if size < new_size {
                    log::warn!("Another thread tried to resize the slots vector to {} but we need it to be at least {}", size, new_size);
                } else {
                    panic!("{} {}", size, new_size);
                }
            }
            bitset.grow(new_size);

            bitset.acquire().unwrap()
        });

        self.path_to_bit.lock().unwrap().insert(path.clone(), bit);

        // TODO: STALE SAFETY: 18446744073709551615
        *unsafe { self.slots[bit.index()].with_mut(|p| p.as_mut_unchecked()) } = Some(SlotState {
            state: OnceLock::new(),
            refs: AtomicU32::new(1),
            path: path,
        });

        bit
    }

    /// Returns `true` if succeded, otherwise `false` if the bit doesn't exist.
    #[must_use]
    fn store(&self, bit: GenBit, result: Result<T, Error>) -> bool {
        let bitset = self.bitset.lock().unwrap();
        if bitset.contains(bit) {
            // TODO: STALE SAFETY: We know it is valid
            unsafe { self.store_unchecked(bit.index(), result) };
            true
        } else {
            false
        }
    }

    /// Returns `true` if succeded, otherwise `false` if the bit doesn't exist.
    #[must_use]
    pub fn parse_and_store(
        &self,
        shared_loader: &SharedLoader,
        stream_result: &mut Result<Box<dyn BufRead>, StreamError>,
        bit: GenBit,
    ) -> bool {
        match stream_result {
            Ok(r) => {
                let result = self
                    .parser
                    .lock()
                    .unwrap()
                    .parse(r, shared_loader)
                    .map_err(|e| Error::Parse(e));
                self.store(bit, result)
            }
            Err(e) => self.store(bit, Err(Error::Stream(e.clone()))),
        }
    }

    /// # Panics
    /// If the slot is `None`.
    ///
    /// # Safety
    /// Ensure that `contains()` or `get()` or `get_mut()` succeeded.
    unsafe fn store_unchecked(&self, bit: usize, result: Result<T, Error>) -> bool {
        // TODO: STALE SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe { self.slots.get_unchecked(bit).with(|p| p.as_ref_unchecked()) }
            .as_ref()
            .unwrap();
        slot.state.set(result).is_ok()
    }

    /// # Asserts
    /// Debug asserts at some point that the bit exists.
    ///
    /// # Safety
    /// - Ensure that `contains()` or `get()` or `get_mut()` succeeded.
    /// - Ensure that the reference counter is 0.
    unsafe fn evict_unchecked(&self, bitset: &mut GenBitSet, bit: GenBit) {
        // TODO: STALE SAFETY: Guaranteed by caller that the index is valid
        let slot = unsafe {
            self.slots
                .get_unchecked(bit.index())
                .with_mut(|p| p.as_mut_unchecked())
        };

        let path = std::mem::take(&mut slot.as_mut().unwrap().path);
        self.path_to_bit.lock().unwrap().remove(&path);

        *slot = None;

        let release_result = bitset.release(bit);
        debug_assert!(release_result.is_ok());
    }
}
