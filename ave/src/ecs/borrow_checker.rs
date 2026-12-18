use std::{any::TypeId, collections::HashSet};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Need write, but already write elsewhere")]
    WriteButWrite,
    #[error("Need write, but already read elsewhere")]
    WriteButRead,
    #[error("Need read, but already write elsewhere")]
    ReadButWrite,
}

/// Used by the system trait, and passed down to the system parameters.
/// Holds sets that do a subset of the borrow-checker at runtime, specialized
/// to the ECS.
///
/// Should be only used during system registry.
pub struct BorrowChecker {
    write_set: HashSet<BorrowType>,
    read_set: HashSet<BorrowType>,
}

/// Which storage needs to be accessed?
#[derive(Hash, PartialEq, Eq)]
pub enum BorrowStorage {
    Component,
    Resource,
    Event,
}

/// The full information to validate access to the world.
#[derive(Hash, PartialEq, Eq)]
struct BorrowType {
    pub type_id: TypeId,
    pub storage: BorrowStorage,
}

impl BorrowType {
    fn new<T: 'static>(storage: BorrowStorage) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            storage,
        }
    }
}

impl BorrowChecker {
    pub fn new() -> Self {
        Self {
            write_set: HashSet::new(),
            read_set: HashSet::new(),
        }
    }

    pub fn write<T: 'static>(&mut self, storage: BorrowStorage) -> Result<(), Error> {
        let borrow = BorrowType::new::<T>(storage);
        if self.read_set.contains(&borrow) {
            Err(Error::WriteButRead)
        } else if self.write_set.contains(&borrow) {
            Err(Error::WriteButWrite)
        } else {
            self.write_set.insert(borrow);
            Ok(())
        }
    }

    pub fn read<T: 'static>(&mut self, storage: BorrowStorage) -> Result<(), Error> {
        let borrow = BorrowType::new::<T>(storage);
        if self.write_set.contains(&borrow) {
            Err(Error::ReadButWrite)
        } else {
            self.read_set.insert(borrow);
            Ok(())
        }
    }
}
