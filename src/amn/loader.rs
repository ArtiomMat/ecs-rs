use std::{
    any::{Any, TypeId},
    collections::HashMap,
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Release},
        mpsc::{Sender, channel},
    },
    thread,
};

use crate::amn::{
    Streamer,
    asset::Asset,
    storage::{AnyStorage, Storage},
    worker::{self, Worker, WorkerJob},
};

#[derive(thiserror::Error, Debug)]
pub enum NewError {
    #[error("Failed spawning a worker")]
    WorkerSpawn(#[from] io::Error),
}

/// Part of [`Loader`] that is shared with all workers.
///
/// Workers need to access all fields here to do their job.
#[derive(Default)]
pub(super) struct SharedLoader {
    pub worker_canceled: AtomicBool,
    pub storages: Mutex<HashMap<TypeId, Arc<dyn AnyStorage>>>,
    pub streamers: Mutex<Vec<Box<dyn Streamer>>>,
}

impl SharedLoader {
    /// Returns the storage.
    pub(super) fn storage<T>(&self) -> Arc<Storage<T>>
    where
        T: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();

        let mut storages = self.storages.lock().unwrap();

        let any_storage = storages
            .entry(type_id)
            .or_insert(Arc::new(Storage::<T>::new())).clone();

        any_storage
            .as_any_arc()
            .downcast::<Storage<T>>()
            .unwrap()
    }

    /// Lets you do stuff with the storage in a closure as long as the lock is alive.
    ///
    /// Returns `None` if the storage does not exist yet. It must be added by calling [`Self::storage`]
    pub(super) fn with_any_storage<R>(
        &self,
        type_id: TypeId,
        mut f: impl FnMut(&dyn AnyStorage) -> R,
    ) -> Option<R> {
        let storages = self.storages.lock().unwrap();
        let type_erased: &dyn AnyStorage = &**storages.get(&type_id)?;
        Some(f(type_erased))
    }

    /// Lets you do stuff with the storage in a closure as long as the lock is alive.
    pub(super) fn with_storage<T, R>(&self, mut f: impl FnMut(&Storage<T>) -> R) -> R
    where
        T: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();

        let mut storages = self.storages.lock().unwrap();

        let type_erased: &dyn Any = &**storages
            .entry(type_id)
            .or_insert(Arc::new(Storage::<T>::new()));

        f(type_erased.downcast_ref::<Storage<T>>().unwrap())
    }
}

pub struct Loader {
    workers: Vec<std::thread::JoinHandle<worker::Result>>,
    shared: Arc<SharedLoader>,
    worker_jobs: Sender<WorkerJob>,
}

impl Drop for Loader {
    fn drop(&mut self) {
        // Signal the workers that we are wrapping up
        self.shared.worker_canceled.store(true, Release);
        if let Err(e) = self.worker_jobs.send(WorkerJob::WakeUp) {
            log::error!("Failed to send a WakeUp worker job: {}", e);
        }

        for worker in self.workers.drain(..) {
            // TODO: Check worker error.
            if worker.join().is_err() {
                log::error!("Failed to join a thread");
            }
        }
    }
}

impl Loader {
    pub fn new() -> Result<Self, NewError> {
        let (job_sender, job_receiver) = channel();
        let shared = Arc::new(SharedLoader::default());
        let worker = thread::Builder::new().name(format!("lw")).spawn({
            let shared = shared.clone();
            move || {
                Worker {
                    id: 0,
                    shared: shared.clone(),
                    jobs: job_receiver,
                }
                .work()
            }
        })?;
        Ok(Self {
            workers: vec![worker],
            shared,
            worker_jobs: job_sender,
        })
    }

    pub fn load<T>(&mut self, path: impl Into<String>) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {
        // XXX: In theory this code is not atomic, if someone calls load() from another thread
        // then between the gen_bit acquire and the !found check we may have another load.
        //
        // Extremely unlikely, and the worst case is the worker thread would perform a reload.
        //
        // Look into it later.

        let path: String = path.into();

        let storage = self.shared.storage::<T>();

        let (gen_bit, found) = {
            if let Some(gen_bit) = storage.find(&path) {
                (gen_bit, true)
            } else {
                (storage.acquire(path.clone()), false)
            }
        };
        let asset = Asset::new(gen_bit, &storage);

        if !found {
            self.worker_jobs
                .send(WorkerJob::Load {
                    asset: asset.as_any(),
                    path,
                })
                .unwrap();
        }

        asset
    }
}
