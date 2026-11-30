use std::sync::{
    Arc, atomic::Ordering, mpsc::{Receiver, RecvError},
};

use crate::asset::{asset::AnyAsset, loader::SharedLoader};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("Error receiving a job: {0}")]
    Receive(#[from] RecvError),
}

pub type Result = std::result::Result<(), Error>;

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
        {
            let mut streamers = self.shared.streamers.lock().expect("TODO");
            for streamer in streamers.iter_mut() {
                let reader = streamer.stream(&path);
            }
        }
        Ok(())
    }

    pub fn work(mut self) -> Result {
        while !self.cancled() {
            match self.jobs.recv() {
                Ok(job) => {
                    match job {
                        WorkerJob::Load { asset, path } => self.load(asset, path)?,
                        WorkerJob::Evict { asset } => todo!(),
                        WorkerJob::WakeUp => continue,
                    }
                }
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
