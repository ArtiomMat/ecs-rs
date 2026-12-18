//! Implements retrieval of the associated `Entity` of each result in a query.

use std::{any::TypeId, collections::hash_map::Keys};

use crate::{
    ecs::{
        entity::Entity, system::context::SystemContext, system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr}, world::SpawnedEntityComponent,
    }, mem::bit_set::MultiBits,
};

impl QueryFilter for Entity {
    type State<'w> = ();

    type Item<'w> = Entity;

    fn borrow(_: &mut crate::ecs::borrow_checker::BorrowChecker) {}

    unsafe fn create_state<'w>(_: WorldPtr<'w>) -> Self::State<'w> {
        ()
    }

    unsafe fn push_bitset<'w>(_: WorldPtr<'w>, _: &mut MultiBits<'w>) {
        // Nothing is equivalent to all intersecting all 1 set
    }

    unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>> {
        // Driver is the set of all entities.

        // SAFETY: No aliasing
        unsafe {
            world
                .get()
                .get_any_component_storage(TypeId::of::<SpawnedEntityComponent>())
                .map(|s| s.entities())
        }
    }

    unsafe fn filter_entity<'w>(
        _: &mut Self::State<'w>,
        _: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        Some(entity)
    }
}
