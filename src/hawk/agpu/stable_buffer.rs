use std::{ops::Range, ops::RangeBounds};

use wgpu::BufferAddress;

/// Can only resize up, and is actually comprised of a list of buffers.
/// Geometric growth is avoided right now for simplicity.
///
/// WebGPU cannot represent this concept by itself, and it is necessary
/// to make guarantees on memory stability in VRAM.
#[deprecated(note = "In favor of StableArray<T>")]
pub struct StableBuffer<const CHUNK_SIZE: u64 = 8192> {
    usages: wgpu::BufferUsages,
    len: usize,
    chunks: Vec<wgpu::Buffer>,
}

impl<const CHUNK_SIZE: u64> StableBuffer<CHUNK_SIZE> {
    pub fn capacity(&self) -> usize {
        self.chunks.len() * CHUNK_SIZE as usize
    }

    pub fn len(&self) -> usize {
        self.len
    }

    fn buffer_at(&self, offset: wgpu::BufferAddress) -> &wgpu::Buffer {
        &self.chunks[(offset / CHUNK_SIZE) as usize]
    }

    fn offset_at(&self, offset: wgpu::BufferAddress) -> wgpu::BufferAddress {
        offset % CHUNK_SIZE
    }

    /// # Panics
    /// If the bounds is reversed, or if the bounds ins't entirely contained
    /// in the same chunk.
    fn bounds_at<S>(&self, bounds: S) -> Range<BufferAddress>
    where
        S: RangeBounds<BufferAddress>,
    {
        let start = match bounds.start_bound() {
            std::ops::Bound::Included(&x) => x,
            std::ops::Bound::Excluded(&x) => x + 1,
            std::ops::Bound::Unbounded => panic!(),
        };
        let end = match bounds.end_bound() {
            std::ops::Bound::Included(&x) => x,
            std::ops::Bound::Excluded(&x) => x - 1,
            std::ops::Bound::Unbounded => panic!(),
        };

        assert!(end >= start);
        assert_eq!(self.buffer_at(start), self.buffer_at(end));

        self.offset_at(start)..self.offset_at(end)
    }

    pub fn new(usages: wgpu::BufferUsages) -> Self {
        Self {
            chunks: Vec::new(),
            usages,
            len: 0,
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, offset: wgpu::BufferAddress, data: &[u8]) {
        queue.write_buffer(self.buffer_at(offset), self.offset_at(offset), data);
    }

    /// # Panics
    /// If the bounds is reversed, or if the bounds ins't entirely contained
    /// in the same chunk.
    pub fn slice<S>(&self, bounds: S) -> wgpu::BufferSlice
    where
        S: RangeBounds<BufferAddress>,
    {
        let start = match bounds.start_bound() {
            std::ops::Bound::Included(&x) => x,
            std::ops::Bound::Excluded(&x) => x + 1,
            std::ops::Bound::Unbounded => panic!(),
        };
        self.buffer_at(start).slice(self.bounds_at(bounds))
    }

    /// A smaller size is a no-op.
    pub fn extend(&mut self, device: &wgpu::Device, len: usize) {
        while self.capacity() < len {
            let chunk = device.create_buffer(&wgpu::wgt::BufferDescriptor {
                label: None,
                size: CHUNK_SIZE,
                usage: self.usages,
                mapped_at_creation: false,
            });
            self.chunks.push(chunk);
        }
        self.len = len;
    }
}
