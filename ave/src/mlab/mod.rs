//! # Meth Lab
//!
//! All the utilities needed for game math on the CPU.
//! The primitives mirror [`glam`]'s API(most just re-export it).

pub type Vec2 = glam::Vec2;
pub type Vec3 = glam::Vec3;
pub type Vec4 = glam::Vec4;
pub type Quat = glam::Quat;
pub type Mat4 = glam::Mat4;
pub type Affine3 = glam::Affine3;

/// Represents a rigid transform component which has translation, rotation and
/// scale. For shear use [`Affine3`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rigid3 {
    pub rotation: Quat,
    pub translation: Vec3,
    pub scale: Vec3,
    _pad: [f32; 2],
}

impl Rigid3 {
    pub const IDENTITY: Self = Self {
        rotation: Quat::IDENTITY,
        translation: Vec3::ZERO,
        scale: Vec3::ONE,
        _pad: [0.0; 2],
    };

    pub fn to_cols_array(self) -> [f32; 12] {
        Affine3::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
            .to_cols_array()
    }
}

impl From<Rigid3> for Mat4 {
    fn from(value: Rigid3) -> Self {
        Affine3::from_scale_rotation_translation(value.scale, value.rotation, value.translation)
            .into()
    }
}

pub fn perspective_matrix(fov: f32, a: f32, far: f32, near: f32) -> Mat4 {
    glam::camera::rh::proj::directx::perspective(fov, a, near, far)
}
