#[cfg(not(any(feature = "loom", feature = "shuttle")))]
pub use std::sync::OnceLock;

#[cfg(any(feature = "loom", feature = "shuttle"))]
use std::sync::{Mutex, Condvar};

#[cfg(any(feature = "loom", feature = "shuttle"))]
pub struct OnceLock<T> {
    m: Mutex<Option<T>>,
    cv: Condvar,
}

#[cfg(any(feature = "loom", feature = "shuttle"))]
impl<T> OnceLock<T> {
    pub fn new() -> Self {
        Self {
            m: Mutex::new(None),
            cv: Condvar::new(),
        }
    }

    pub fn get<'a>(&'a self) -> Option<&'a T> {
        let g = self.m.lock().unwrap();
        g.as_ref().map(|v| unsafe { &*(v as *const T) })
    }

    pub fn get_or_init<'a>(&'a self, f: impl FnOnce() -> T) -> &'a T {
        let mut g = self.m.lock().unwrap();
        if g.is_none() {
            *g = Some(f());
        }
        self.cv.notify_all();
        unsafe { &*(g.as_ref().unwrap() as *const T) }
    }

    pub fn set(&self, value: T) -> Result<(), T> {
        let mut g = self.m.lock().unwrap();
        if g.is_none() {
            *g = Some(value);
            self.cv.notify_all();
            Ok(())
        } else {
            Err(value)
        }
    }

    pub fn wait(&self) -> &T {
        let mut g = self.m.lock().unwrap();
        while g.is_none() {
            g = self.cv.wait(g).unwrap();
        }
        unsafe { &*(g.as_ref().unwrap() as *const T) }
    }
}
