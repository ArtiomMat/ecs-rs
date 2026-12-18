//! # Meth Lab
//!
//! All the utilities needed for game math on the CPU.

pub type Vec2 = glam::Vec2;
pub type Vec3 = glam::Vec3;
pub type Quat = glam::Quat;
pub type Mat4 = glam::Mat4;
pub type Affine3 = glam::Affine3;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rigid3 {
    pub rotation: Quat,
    pub translation: Vec3,
    pub scale: Vec3,
    _pad: [f32; 2],
}

impl Rigid3 {
    pub fn to_cols_array(self) -> [f32; 12] {
        Affine3::from_scale_rotation_translation(self.scale, self.rotation, self.translation).to_cols_array()
    }
}
