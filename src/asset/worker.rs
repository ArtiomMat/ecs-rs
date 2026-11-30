use std::sync::{Arc, mpsc::{Receiver, RecvError}};

use crate::asset::{asset::AnyAsset, loader::SharedLoader};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Error receiving a job: {0}")]
    Receive(#[from] RecvError),
}

pub type Result = std::result::Result<(), Error>;

pub enum WorkerJob {
    Load { asset: AnyAsset, path: String },
    /// If we have a thread why not evict through it too.
    Evict { asset: AnyAsset },
    /// Sent to just wake up the worker so it does checks.
    WakeUp,
}

pub fn work(worker_id: usize, shared: Arc<SharedLoader>, jobs: Receiver<WorkerJob>) -> Result {
    loop {
        match jobs.recv() {
            Ok(_) => {},
            Err(e) => {
                log::error!("W{}: Error receiving a job: {}", worker_id, e);
                return Err(e.into());
            },
        }
    }
}
