use std::{num::NonZero, sync::Mutex};

use bytemuck::Pod;

use crate::{
    hawk::agpu::{Array, ArrayDescriptor},
    sync::{
        ConcurrentVec,
        atomic::{AtomicUsize, Ordering},
    },
};

use crate::hawk::agpu;

/// Can only resize up, and is actually comprised of a list of buffers.
/// Geometric growth is avoided right now for simplicity.
///
/// WebGPU cannot represent this concept by itself, and it is necessary
/// to make guarantees on memory stability in VRAM.
pub struct StableArray<T, const CHUNK_LEN: u64 = 16> {
    usage: wgpu::BufferUsages,
    len: AtomicUsize,
    chunks: ConcurrentVec<agpu::Array<T>>,
    // TODO: ConcurrentVec eventually works without
    /// Used to lock during resize to guarantee no other thread can do it.
    resize_mutex: Mutex<()>,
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

    fn array_at(&self, offset: wgpu::BufferAddress) -> &Array<T> {
        &self.chunks[(offset / CHUNK_LEN) as usize]
    }

    /// Only `len` and `usage` are used.
    pub fn create(device: &wgpu::Device, desc: &ArrayDescriptor<wgpu::Label<'_>>) -> Self {
        let arr = Self::new(desc.usage);
        arr.resize(device, desc.len as usize);
        arr
    }

    fn index_in_array(&self, index: wgpu::BufferAddress) -> wgpu::BufferAddress {
        index % CHUNK_LEN
    }

    /// Returns the offset in bytes of the element in `index` in its respective
    /// chunk.
    ///
    /// Used for dynamic offsets.
    pub fn byte_offset_in_array(&self, index: wgpu::BufferAddress) -> u32 {
        (self.index_in_array(index) * std::mem::size_of::<T>() as wgpu::BufferAddress) as u32
    }

    pub fn new(usage: wgpu::BufferUsages) -> Self {
        Self {
            chunks: ConcurrentVec::new(),
            usage,
            len: AtomicUsize::new(0),
            resize_mutex: Mutex::new(()),
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, index: wgpu::BufferAddress, data: &T) {
        let a = self.array_at(index);
        a.write(queue, self.index_in_array(index), data);
    }

    pub fn buffer_binding<'a>(&'a self, index: wgpu::BufferAddress) -> wgpu::BufferBinding<'a> {
        let a = self.array_at(index);
        wgpu::BufferBinding {
            buffer: a.buffer(),
            offset: self.index_in_array(index) * std::mem::size_of::<T>() as wgpu::BufferAddress,
            size: NonZero::new(std::mem::size_of::<T>() as wgpu::BufferAddress),
        }
    }

    /// A smaller size is a no-op.
    pub fn resize(&self, device: &wgpu::Device, len: usize) {
        let _resize_guard = self.resize_mutex.lock();
        self.chunks
            .resize_with(len.div_ceil(CHUNK_LEN as usize), || {
                agpu::Array::create(
                    device,
                    &agpu::ArrayDescriptor {
                        label: None,
                        len: CHUNK_LEN,
                        usage: self.usage,
                        mapped_at_creation: false,
                    },
                )
            })
            .expect("Locking chunks should have stopped anyone else");

        self.len.fetch_max(len, Ordering::AcqRel);
    }
}
