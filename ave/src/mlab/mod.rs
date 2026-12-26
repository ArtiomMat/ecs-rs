//! # Meth Lab
//!
//! All the utilities needed for game math on the CPU.
//! The primitives mirror [`glam`]'s API(most just re-export it).

pub use glam::{Affine3, EulerRot, Mat4, Quat, Vec2, Vec3, Vec4};

pub use rigid3::Rigid3;

mod rigid3;

pub fn perspective_matrix(fov: f32, a: f32, near: f32, far: f32) -> Mat4 {
    glam::camera::rh::proj::directx::perspective(fov, a, near, far)
}
