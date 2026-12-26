use std::marker::PhantomData;

use bytemuck::{Pod, bytes_of, checked::cast_slice};

#[derive(Debug, Clone)]
pub struct Array<T> {
    _marker: PhantomData<T>,
    buf: wgpu::Buffer,
}

/// Mirror of [`wgpu::BufferDescriptor`] but with `len` instead of `size`.
#[repr(C)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArrayDescriptor<L, BU = wgpu::BufferUsages> {
    /// Debug label of a buffer. This will show up in graphics debuggers for easy identification.
    pub label: L,
    /// Number of elements in the buffer
    pub len: wgpu::BufferAddress,
    /// Usages of a buffer. If the buffer is used in any way that isn't specified here, the operation
    /// will panic.
    ///
    /// Specifying only usages the application will actually perform may increase performance.
    /// Additionally, on the WebGL backend, there are restrictions on [`BufferUsages::INDEX`];
    /// see [`DownlevelFlags::UNRESTRICTED_INDEX_BUFFER`] for more information.
    pub usage: BU,
    /// Allows a buffer to be mapped immediately after they are made. It does not have to be [`BufferUsages::MAP_READ`] or
    /// [`BufferUsages::MAP_WRITE`], all buffers are allowed to be mapped at creation.
    ///
    /// If this is `true`, [`size`](#structfield.size) must be a multiple of
    /// [`COPY_BUFFER_ALIGNMENT`].
    pub mapped_at_creation: bool,
}

impl<T> Array<T>
where
    T: Pod,
{
    const T_SIZE: u64 = std::mem::size_of::<T>() as u64;

    pub fn create(device: &wgpu::Device, desc: &ArrayDescriptor<wgpu::Label<'_>>) -> Self {
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: desc.label,
            size: Self::T_SIZE * desc.len,
            usage: desc.usage,
            mapped_at_creation: desc.mapped_at_creation,
        });
        Self{
            _marker: PhantomData,
            buf,
        }
    }

    pub fn write(&self, queue: &wgpu::Queue, i: wgpu::BufferAddress, data: &T) {
        let start = Self::T_SIZE * i;
        queue.write_buffer(&self.buf, start, bytes_of(data));
    }

    pub fn write_slice(&self, queue: &wgpu::Queue, i: wgpu::BufferAddress, data: &[T]) {
        let start = Self::T_SIZE * i;
        queue.write_buffer(&self.buf, start, cast_slice(data));
    }

    pub fn len(&self) -> usize {
        (self.buf.size() / Self::T_SIZE) as usize
    }

    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buf
    }
}

impl<T> Into<wgpu::Buffer> for Array<T> {
    fn into(self) -> wgpu::Buffer {
        self.buf
    }
}
