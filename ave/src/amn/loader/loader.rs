use std::io;

use std::sync::mpsc::channel;
use std::sync::{
    Arc,
    atomic::Ordering::Release,
};

use std::thread;

use crate::amn::LoadingParser;
use crate::amn::{
    Streamer,
    asset::Asset,
    worker::{self, Worker, WorkerJob},
};

use super::SharedLoader;

#[derive(thiserror::Error, Debug)]
pub enum NewError {
    #[error("Failed spawning a worker")]
    WorkerSpawn(#[from] io::Error),
}

pub struct Loader {
    workers: Vec<thread::JoinHandle<worker::Result>>,
    shared: Arc<SharedLoader>,
    // TODO: Expand to SharedLoader later when parsers will want to also load assets internally.
}

impl Loader {
    // TODO: Add store(path: String, data: T) which stores it into an asset for when assets
    //       are generated at runtime, very useful.

    pub fn new() -> Result<Self, NewError> {
        let (job_sender, job_receiver) = channel();
        let shared = Arc::new(SharedLoader::new(job_sender));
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
        })
    }

    pub fn replace_parser<T>(
        &self,
        p: impl LoadingParser<Parsed = T> + 'static,
    ) -> Box<dyn LoadingParser<Parsed = T>>
    where
        T: Send + Sync + 'static,
    {
        self.shared.storage::<T>().replace_parser(p)
    }

    pub fn push_streamer(&self, s: impl Streamer + 'static) {
        self.shared.streamers.lock().unwrap().push(Box::new(s));
    }

    pub fn load<T>(&self, path: impl Into<String>) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {
        self.shared.load(path)
    }

    pub fn load_sync<T>(&self, path: impl Into<String>) -> Asset<T>
    where
        T: Send + Sync + 'static,
    {
        self.shared.load_sync(path)
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        // Signal the workers that we are wrapping up
        self.shared.worker_canceled.store(true, Release);
        if let Err(e) = self.shared.worker_jobs.send(WorkerJob::WakeUp) {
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
