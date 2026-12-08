use crate::ecs::system_params::world_ptr::WorldPtr;

#[derive(Clone, Copy)]
pub struct SystemContext<'w> {
    pub world: WorldPtr<'w>,
    pub last_tick: Option<usize>,
    pub tick: usize,
}
