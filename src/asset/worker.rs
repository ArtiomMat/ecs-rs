use std::sync::{
    Arc,
    atomic::Ordering,
    mpsc::{Receiver, RecvError},
};

use crate::asset::{
    StreamError,
    asset::AnyAsset,
    loader::SharedLoader,
    storage::{AnyStorage, Storage},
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
        asset: AnyAsset,
        path: String,
    },
    /// If we have a thread why not evict through it too.
    Evict {
        asset: AnyAsset,
    },
    /// Sent to just wake up the worker so it does checks.
    WakeUp,
}

pub struct Worker {
    pub id: usize,
    pub shared: Arc<SharedLoader>,
    pub jobs: Receiver<WorkerJob>,
}

impl Worker {
    fn cancled(&self) -> bool {
        self.shared.worker_canceled.load(Ordering::Acquire)
    }

    pub fn load(&mut self, asset: AnyAsset, path: String) -> Result {
        log::info!("Loading: {}", path);
        {
            let mut streamers = self.shared.streamers.lock().expect("TODO");
            for streamer in streamers.iter_mut() {
                let mut stream_result = streamer.stream(&path);

                self.shared
                    .with_any_storage_mut(asset.type_id, |storage: &mut dyn AnyStorage| {
                        storage.parse_and_store(&mut stream_result, asset.gen_bit);
                    });

                log::info!("Parsed and stored: {}", path);

                return Ok(()); // TODO: Currently the first streamer is the absolute result.
            }
        }

        // Found nothing.
        self.shared
            .with_any_storage_mut(asset.type_id, |storage: &mut dyn AnyStorage| {
                storage
                    .parse_and_store(&mut Err(StreamError::NotFound(path.clone())), asset.gen_bit);
            });

        log::warn!("Not found: {}", path);

        Ok(())
    }

    pub fn work(mut self) -> Result {
        while !self.cancled() {
            match self.jobs.recv() {
                Ok(job) => match job {
                    WorkerJob::Load { asset, path } => self.load(asset, path)?,
                    WorkerJob::Evict { asset } => todo!(),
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
