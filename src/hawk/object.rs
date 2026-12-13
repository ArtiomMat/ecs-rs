use crate::{amn::Asset, hawk::Mesh, mlib::Rigid3};

pub struct Object {
    pub mesh: Asset<Mesh>,
    pub transform: Rigid3,
}
