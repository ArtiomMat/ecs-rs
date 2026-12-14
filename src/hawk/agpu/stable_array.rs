use std::{ops::Range, ops::RangeBounds};

use bytemuck::Pod;
use wgpu::BufferAddress;

use crate::hawk::agpu;

/// Can only resize up, and is actually comprised of a list of buffers.
/// Geometric growth is avoided right now for simplicity.
///
/// WebGPU cannot represent this concept by itself, and it is necessary
/// to make guarantees on memory stability in VRAM.
pub struct StableArray<T, const CHUNK_LEN: u64 = 16> {
    usages: wgpu::BufferUsages,
    len: usize,
    chunks: Vec<agpu::Array<T>>,
}

impl<T, const CHUNK_LEN: u64> StableArray<T, CHUNK_LEN>
where
    T: Pod, {
    pub fn capacity(&self) -> usize {
        self.chunks.len() * CHUNK_LEN as usize
    }

    pub fn len(&self) -> usize {
        self.len
    }

    fn array_at(&self, offset: wgpu::BufferAddress) -> &agpu::Array<T> {
        &self.chunks[(offset / CHUNK_LEN) as usize]
    }

    fn index_in_array(&self, index: wgpu::BufferAddress) -> wgpu::BufferAddress {
        index % CHUNK_LEN
    }

    pub fn new(usages: wgpu::BufferUsages) -> Self {
        Self {
            chunks: Vec::new(),
            usages,
            len: 0,
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, index: wgpu::BufferAddress, data: &T) {
        self.array_at(index).write(queue, self.index_in_array(index), data);
    }

    /// A smaller size is a no-op.
    pub fn extend(&mut self, device: &wgpu::Device, len: usize) {
        while self.capacity() < len {
            let chunk = agpu::Array::create(device, &agpu::ArrayDescriptor {
                label: None,
                len: CHUNK_LEN,
                usage: self.usages,
                mapped_at_creation: false,
            });
            self.chunks.push(chunk);
        }
        self.len = len;
    }
}
