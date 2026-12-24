use std::{ops::Range, ops::RangeBounds};

use bytemuck::Pod;
use wgpu::BufferAddress;

use crate::{hawk::agpu::ArrayDescriptor, sync::{
    Mutex,
    atomic::{AtomicUsize, Ordering},
}};

use crate::hawk::agpu;

/// Can only resize up, and is actually comprised of a list of buffers.
/// Geometric growth is avoided right now for simplicity.
///
/// WebGPU cannot represent this concept by itself, and it is necessary
/// to make guarantees on memory stability in VRAM.
pub struct StableArray<T, const CHUNK_LEN: u64 = 16> {
    usage: wgpu::BufferUsages,
    len: AtomicUsize,
    chunks: Mutex<Vec<agpu::Array<T>>>,
}

impl<T, const CHUNK_LEN: u64> StableArray<T, CHUNK_LEN>
where
    T: Pod,
{
    pub fn capacity(&self) -> usize {
        self.len().next_multiple_of(CHUNK_LEN as usize)
    }

    pub fn len(&self) -> usize {
        self.len.load(Ordering::Acquire)
    }

    fn with_array_at<R>(
        &self,
        offset: wgpu::BufferAddress,
        f: impl FnOnce(&agpu::Array<T>) -> R,
    ) -> R {
        f(&self.chunks.lock().unwrap()[(offset / CHUNK_LEN) as usize])
    }

    /// Only `len` and `usage` are used.
    pub fn create(device: &wgpu::Device, desc: &ArrayDescriptor<wgpu::Label<'_>>) -> Self {
        let arr = Self::new(desc.usage);
        arr.extend(device, desc.len as usize);
        arr
    }

    fn index_in_array(&self, index: wgpu::BufferAddress) -> wgpu::BufferAddress {
        index % CHUNK_LEN
    }

    pub fn new(usage: wgpu::BufferUsages) -> Self {
        Self {
            chunks: Mutex::new(Vec::new()),
            usage,
            len: AtomicUsize::new(0),
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, index: wgpu::BufferAddress, data: &T) {
        self.with_array_at(index, |a| a.write(queue, self.index_in_array(index), data));
    }

    /// A smaller size is a no-op.
    pub fn extend(&self, device: &wgpu::Device, len: usize) {
        let mut chunks = self.chunks.lock().unwrap();
        let old_len = self.len();
        let mut capacity = self.capacity();

        while capacity < len {
            let chunk = agpu::Array::create(
                device,
                &agpu::ArrayDescriptor {
                    label: None,
                    len: CHUNK_LEN,
                    usage: self.usage,
                    mapped_at_creation: false,
                },
            );
            chunks.push(chunk);
            capacity += CHUNK_LEN as usize;
        }

        self.len
            .compare_exchange(old_len, len, Ordering::AcqRel, Ordering::Acquire)
            .expect("Locking chunks should have stopped anyone else");
    }
}
