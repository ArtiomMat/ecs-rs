use crate::ecs::system_params::world_ptr::WorldPtr;

pub trait System<Marker> {
    type Result;

    fn borrow_check();

    unsafe fn run(&mut self, world: WorldPtr) -> Option<Self::Result>;
}
