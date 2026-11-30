use std::{
    any::{Any, TypeId},
    collections::{HashMap, VecDeque},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Release},
        mpsc::{Receiver, Sender, channel},
    },
    thread,
};

use crate::{
    asset::{
        asset::{AnyAsset, Asset},
        storage::{AnyStorage, Storage},
        worker::{self, WorkerJob},
    },
    mem::GenBit,
};

/// Part of [`Loader`] that is shared with all workers.
///
/// Workers need to access all fields here to do their job.
#[derive(Default)]
pub struct SharedLoader {
    worker_canceled: AtomicBool,
    storages: Mutex<HashMap<TypeId, Box<dyn AnyStorage>>>,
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
    pub fn new() -> Self {
        let (job_sender, job_receiver) = channel();
        let shared = Arc::new(SharedLoader::default());
        let worker = thread::spawn({
            let value = shared.clone();
            move || worker::work(0, value.clone(), job_receiver)
        });
        Self {
            workers: vec![worker],
            shared,
            worker_jobs: job_sender,
        }
    }

    pub fn load<T>(&mut self, path: String) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {
        // XXX: In theory this code is not atomic, if someone calls load() from another thread
        // then between the gen_bit acquire and the !found check we may have another load.
        //
        // Extremely unlikely, and the worst case is the worker thread would perform a reload.
        //
        // Look into it later.

        let (gen_bit, found) = self.with_storage_mut::<T, (GenBit, bool)>(|storage| {
            if let Some(gen_bit) = storage.find(&path) {
                (gen_bit, true)
            } else {
                (storage.acquire(path.clone()), false)
            }
        });
        let asset = Asset::new(gen_bit, &self.shared);

        if !found {
            let jobs = self
                .worker_jobs
                .send(WorkerJob::Load {
                    asset: asset.as_any(),
                    path,
                })
                .unwrap();
        }

        asset
    }

    /// Lets you do stuff with the storage in a closure as long as the lock is alive.
    pub(super) fn with_storage_mut<T, R>(&mut self, mut f: impl FnMut(&mut Storage<T>) -> R) -> R
    where
        T: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();

        let mut storages = self.shared.storages.lock().unwrap();

        let type_erased: &mut dyn Any = &mut **storages
            .entry(type_id)
            .or_insert(Box::new(Storage::<T>::new()));

        f(type_erased.downcast_mut::<Storage<T>>().unwrap())
    }
}
