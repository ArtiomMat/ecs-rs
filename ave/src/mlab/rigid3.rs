use super::{Affine3, Mat4, Quat, Vec3};

/// Useful because it internally is represented
///
/// Represents a rigid transform component which has translation, rotation and
/// scale. For shear use [`Affine3`].
#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Rigid3 {
    pub rotation: Quat,
    pub translation: Vec3,
    pub scale: Vec3,
    _pad: [u32; 2],
}

impl Rigid3 {
    pub const IDENTITY: Self = Self {
        rotation: Quat::IDENTITY,
        translation: Vec3::ZERO,
        scale: Vec3::ONE,
        _pad: [0; 2],
    };

    pub fn from_translation(translation: Vec3) -> Self {
        Self {
            rotation: Quat::IDENTITY,
            translation,
            scale: Vec3::ONE,
            _pad: [0; 2],
        }
    }

    pub fn from_scale_rotation_translation(scale: Vec3, rotation: Quat, translation: Vec3) -> Self {
        Self {
            rotation,
            translation,
            scale,
            _pad: [0; 2],
        }
    }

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
