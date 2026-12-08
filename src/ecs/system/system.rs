use crate::ecs::system::context::SystemContext;

pub trait System<Marker> {
    type Result;

    fn borrow_check();

    unsafe fn run(&mut self, world: SystemContext) -> Option<Self::Result>;
}
