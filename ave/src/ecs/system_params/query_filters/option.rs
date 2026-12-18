//! Implements an optional query parameter request.

use std::{any::TypeId, collections::hash_map::Keys};

use crate::{ecs::{
    borrow_checker::BorrowChecker, entity::Entity, system::context::SystemContext, system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr}, world::SpawnedEntityComponent,
}, mem::bit_set::MultiBits};

impl<T> QueryFilter for Option<T>
where
    T: QueryFilter,
{
    type State<'w> = T::State<'w>;

    type Item<'w> = Option<T::Item<'w>>;

    fn borrow(checker: &mut BorrowChecker) {
        T::borrow(checker);
    }

    unsafe fn create_state<'w>(world: WorldPtr<'w>) -> Self::State<'w> {
        unsafe { T::create_state(world) }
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
        state: &mut Self::State<'w>,
        ctx: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        // Option always succeeds, it is up to T to decide the inner option.

        Some(unsafe { T::filter_entity(state, ctx, entity) })
    }
}
