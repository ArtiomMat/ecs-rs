use std::sync::{
    Arc,
    atomic::Ordering,
    mpsc::{Receiver, RecvError},
};

use crate::{
    amn::{StreamError, loader::SharedLoader},
    mem::GenBit,
};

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
        bit: GenBit,
        path: String,
        f: fn(&SharedLoader, GenBit, String) -> Result,
    },
    // TODO: Currently unused because it's hard to make Asset<T>
    // send the job.
    /// If we have a thread why not evict through it too.
    Evict {
        bit: GenBit,
        f: fn(&SharedLoader, GenBit) -> Result,
    },
    /// Sent to just wake up the worker so it does checks.
    WakeUp,
}

impl WorkerJob {
    pub fn new_load<T>(bit: GenBit, path: String) -> WorkerJob
    where
        T: 'static + Send + Sync,
    {
        WorkerJob::Load {
            bit,
            path,
            f: |shared: &SharedLoader, bit: GenBit, path: String| {
                let mut streamers = shared.streamers.lock().expect("TODO");
                for streamer in streamers.iter_mut() {
                    let mut stream_result = streamer.stream(&path);

                    let storage = shared.storage::<T>();
                    if !storage.parse_and_store(&mut stream_result, bit) {
                        log::debug!("Too late on {:?}", bit);
                        return Ok(());
                    }

                    return Ok(()); // TODO: Currently the first streamer is the absolute result even on failure.
                }

                let storage = shared.storage::<T>();
                if !storage.parse_and_store(&mut Err(StreamError::NotFound(path.clone())), bit) {
                    return Ok(());
                }

                Ok(())
            },
        }
    }

    pub fn run(self, shared: &SharedLoader) -> Result {
        match self {
            WorkerJob::Load { bit, path, f } => f(shared, bit, path),
            WorkerJob::Evict { bit, f } => todo!(),
            WorkerJob::WakeUp => Ok(()),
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
                Ok(job) => job.run(&self.shared)?,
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
