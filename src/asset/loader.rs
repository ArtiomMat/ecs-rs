use std::{
    any::TypeId, collections::{HashMap, VecDeque}, sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Release},
    },
};

use crate::{asset::asset::{AnyAsset}};

pub enum Job {
    Load {
        asset: AnyAsset,
        path: String,
    },
    Evict {
        asset: AnyAsset,
    }
}

/// All workers have immutable access to it.
pub struct SharedLoader {
    cancel: AtomicBool,
    jobs: Mutex<VecDeque<Job>>,
    storages: Mutex<HashMap<TypeId, Box<dyn AnyStorage>>>,
}

pub struct Loader {
    workers: Vec<std::thread::JoinHandle<()>>,
    shared: Arc<SharedLoader>,
}

impl Drop for Loader {
    fn drop(&mut self) {
        self.shared.cancel.store(true, Release);

        let workers = std::mem::replace(&mut self.workers, Vec::new());
        for worker in workers {
            worker.join().expect("Must not panic");
        }
    }
}

impl Loader {
    pub fn load<T: 'static>(&mut self, path: String) {
        let mut jobs = self.shared.jobs.lock().unwrap();
        jobs.push_back(Job::Load {
            type_id: TypeId::of::<T>(),
            path,
            dest: todo!(),
        });
    }
}
