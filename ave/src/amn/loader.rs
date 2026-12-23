use std::{
    any::{Any, TypeId}, collections::HashMap, io,
};

use std::sync::{
    Arc, Mutex, atomic::{AtomicBool, Ordering::Release}, mpsc::{Sender, SyncSender, channel, sync_channel}
};

use std::thread;

use crate::amn::{
    Parser, Streamer,
    asset::Asset,
    storage::Storage,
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
    pub storages: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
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
            .or_insert(Arc::new(Storage::<T>::new()))
            .clone();

        any_storage.downcast::<Storage<T>>().unwrap()
    }
}

pub struct Loader {
    workers: Vec<thread::JoinHandle<worker::Result>>,
    shared: Arc<SharedLoader>,
    // TODO: Expand to SharedLoader later when parsers will want to also load assets internally.
    worker_jobs: SyncSender<WorkerJob>,
}

impl Loader {
    // TODO: Add store(path: String, data: T) which stores it into an asset for when assets
    //       are generated at runtime, very useful.

    pub fn new() -> Result<Self, NewError> {
        let (job_sender, job_receiver) = sync_channel(256);
        let shared = Arc::new(SharedLoader::default());
        let worker = thread::Builder::new()
            .name(format!("loader_worker"))
            .spawn({
                let shared = shared.clone();
                move || {
                    Worker {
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

    pub fn replace_parser<T>(
        &self,
        p: impl Parser<Parsed = T> + 'static,
    ) -> Box<dyn Parser<Parsed = T>>
    where
        T: Send + Sync + 'static,
    {
        self.shared.storage::<T>().replace_parser(p)
    }

    pub fn push_streamer(&self, s: impl Streamer + 'static) {
        self.shared.streamers.lock().unwrap().push(Box::new(s));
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

        let (bit, found) = {
            if let Some(gen_bit) = storage.find(&path) {
                (gen_bit, true)
            } else {
                (storage.acquire(path.clone()), false)
            }
        };
        let asset = Asset::new(bit, &storage);

        if !found {
            self.worker_jobs
                .send(WorkerJob::new_load::<T>(bit, path))
                .unwrap();
        }

        asset
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_immediately_dropped() {
        // Because the first one is immediately dropped it causes a bug

        // loader.load::<String>("mesh/null3");
        // let asset = loader.load::<String>("Cargo.lock");
        // loader.load::<String>("mesh/null2");
        // let v = asset.get();
        // log::info!("Asset before waiting: {:?}", v);
        // let v = asset.wait();
        // log::info!("Asset after waiting: {:?}", v);
    }
}
