use std::sync::{
    Arc,
    atomic::Ordering,
    mpsc::{Receiver, RecvError},
};

use crate::amn::{StreamError, loader::SharedLoader};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Error receiving a job: {0}")]
    Receive(#[from] RecvError),
}

pub type Result = std::result::Result<(), Error>;

// TODO: Make only 2 compile-time jobs:
// - Run(Box(closure))
// - WakeUp
//
// Then impl WorkerJob:
// fn run_load<T>(shared, asset<T>) -> WorkerJob
//
// which creates a Run variant that contains a closure that is type aware.
// This solves the entire AnyStorage bullshittery, simplifying the code immensely.
#[derive(Debug)]
pub enum WorkerJob {
    Load {
        bit: usize,
        path: String,
        f: fn(&SharedLoader, usize, String) -> Result,
    },
    /// If we have a thread why not evict through it too.
    Evict {
        bit: usize,
        f: fn(&SharedLoader, usize) -> Result,
    },
    /// Sent to just wake up the worker so it does checks.
    WakeUp,
}

impl WorkerJob {
    pub fn new_load<T>(bit: usize, path: String) -> WorkerJob
    where
        T: 'static + Send + Sync,
    {
        WorkerJob::Load {
            bit,
            path,
            f: |shared: &SharedLoader, bit: usize, path: String| {
                let mut streamers = shared.streamers.lock().expect("TODO");
                for streamer in streamers.iter_mut() {
                    let mut stream_result = streamer.stream(&path);

                    let storage = shared.storage::<T>();
                    log::info!("Storing {} in {}", path, bit);
                    storage.parse_and_store(&mut stream_result, bit);

                    return Ok(()); // TODO: Currently the first streamer is the absolute result even on failure.
                }

                let storage = shared.storage::<T>();
                storage.parse_and_store(&mut Err(StreamError::NotFound(path.clone())), bit);

                Ok(())
            },
        }
    }
}

pub struct Worker {
    pub shared: Arc<SharedLoader>,
    pub jobs: Receiver<WorkerJob>,
}

impl Worker {
    fn canceled(&self) -> bool {
        self.shared.worker_canceled.load(Ordering::Acquire)
    }

    pub fn work(self) -> Result {
        while !self.canceled() {
            match self.jobs.recv() {
                Ok(job) => match job {
                    WorkerJob::Load { bit, path, f } => f(&self.shared, bit, path)?,
                    WorkerJob::Evict { bit, f } => todo!(),
                    WorkerJob::WakeUp => continue,
                },
                Err(e) => {
                    log::error!("Error receiving a job: {}", e);
                    return Err(e.into());
                }
            }
        }

        log::warn!("Cancled");
        Ok(())
    }
}
