use std::{ops::Range, ops::RangeBounds};

use wgpu::BufferAddress;

/// Can only resize up, and is actually comprised of a list of buffers.
///
/// WebGPU cannot represent this concept by itself, and it is necessary
/// to make guarantees on memory stability in VRAM.
pub struct StableBuffer<const CHUNK_SIZE: u64 = 4096> {
    device: wgpu::Device,
    usages: wgpu::BufferUsages,
    chunks: Vec<wgpu::Buffer>,
}

impl<const CHUNK_SIZE: u64> StableBuffer<CHUNK_SIZE> {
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

    pub fn new(device: wgpu::Device, usages: wgpu::BufferUsages) -> Self {
        Self {
            chunks: Vec::new(),
            usages,
            device,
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

    pub fn resize(&mut self) {
        // TODO:
        let chunk = self.device.create_buffer(&wgpu::wgt::BufferDescriptor {
            label: None,
            size: CHUNK_SIZE,
            usage: self.usages,
            mapped_at_creation: false,
        });
    }
}
