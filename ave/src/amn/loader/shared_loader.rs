use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

use crate::sync::{Arc, Mutex, atomic::AtomicBool, mpsc::Sender};

use crate::amn::{
    Asset, Streamer, asset,
    loader::shared_loader::PrepareLoadResult::{Acquired, Existed},
    storage::Storage,
    worker::WorkerJob,
};

enum PrepareLoadResult<T>
where
    T: Send + Sync + 'static,
{
    Existed(Asset<T>),
    Acquired(Asset<T>),
}

/// Part of [`Loader`] that is shared with all workers.
///
/// Workers need to access all fields here to do their job.
pub struct SharedLoader {
    pub worker_canceled: AtomicBool,
    pub storages: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
    pub streamers: Mutex<Vec<Box<dyn Streamer>>>,
    pub worker_jobs: Sender<WorkerJob>,
}

impl SharedLoader {
    pub(super) fn new(worker_jobs: Sender<WorkerJob>) -> Self {
        Self {
            worker_canceled: AtomicBool::new(false),
            storages: Mutex::new(HashMap::new()),
            streamers: Mutex::new(Vec::new()),
            worker_jobs,
        }
    }

    fn prepare_load<T>(&self, path: String) -> PrepareLoadResult<T>
    where
        T: Send + Sync + 'static,
    {
        // TODO: In theory this check is not atomic, if someone calls load() from another thread
        // then between the gen_bit acquire and the existed/found check we may have another load.
        //
        // !!! Now it's a lot more relevant because parsers can also load !!!
        //
        // Extremely unlikely, and the worst case is the worker thread would perform a reload.

        let path: String = path.into();

        let storage = self.storage::<T>();

        let (bit, existed) = {
            if let Some(gen_bit) = storage.find(&path) {
                (gen_bit, true)
            } else {
                (storage.acquire(path.clone()), false)
            }
        };
        let asset = Asset::new(bit, &storage);

        if existed {
            Existed(asset)
        } else {
            Acquired(asset)
        }
    }

    pub fn load<T>(&self, path: impl Into<String>) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {

        let path = path.into();

        match self.prepare_load(path.clone()) {
            Existed(asset) => asset,
            Acquired(asset) => {
                self.worker_jobs
                    .send(WorkerJob::new_load::<T>(asset.bit, path.into()))
                    .unwrap();
                asset
            }
        }
    }

    pub fn load_sync<T>(&self, path: impl Into<String>) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {
        let path = path.into();

        match self.prepare_load(path.clone()) {
            Existed(asset) => asset,
            Acquired(asset) => {
                // Construct the job and run it inline
                WorkerJob::new_load::<T>(asset.bit, path).run(self);

                debug_assert!(
                    asset
                        .get()
                        .map_or_else(|e| { !matches!(e, asset::Error::Loading) }, |_| true),
                    "We just ran the job here and it finished"
                );

                asset
            }
        }
    }

    /// Returns the storage.
    pub(crate) fn storage<T>(&self) -> Arc<Storage<T>>
    where
        T: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();

        let mut storages = self.storages.lock().unwrap();

        let any_storage = storages
            .entry(type_id)
            .or_insert(Arc::new(Storage::<T>::new()))
            .clone();

        any_storage.downcast::<Storage<T>>().unwrap()
    }
}
