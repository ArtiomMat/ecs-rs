//! Implements basic read/write access.

use std::{any::TypeId, collections::hash_map::Keys};

use crate::{
    ecs::{
        borrow_checker::{BorrowChecker, BorrowStorage},
        entity::Entity,
        system::context::SystemContext,
        system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr},
    },
    mem::bit_set::{MultiBits, Op},
};

// TODO: Remove world.
pub struct State<'w> {
    world: WorldPtr<'w>,
}

impl<T> QueryFilter for &T
where
    T: 'static,
{
    type State<'w> = State<'w>;

    type Item<'w> = &'w T;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .read::<T>(BorrowStorage::Component)
            .unwrap_or_else(|e| panic!("Query: {}: {}", std::any::type_name::<T>(), e))
    }

    unsafe fn create_state<'w>(world: WorldPtr<'w>) -> Self::State<'w> {
        State { world: world }
    }

    unsafe fn push_bitset<'w>(world: WorldPtr<'w>, bits: &mut MultiBits<'w>) {
        // SAFETY: No aliasing
        if let Some(storage) = unsafe { world.get().get_any_component_storage(TypeId::of::<T>()) } {
            bits.push(storage.bitset(), Op::Intersection);
        }
    }

    unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>> {
        // SAFETY: No aliasing
        unsafe {
            world
                .get()
                .get_any_component_storage(TypeId::of::<T>())
                .map(|s| s.entities())
        }
    }

    unsafe fn filter_entity<'w>(
        state: &mut Self::State<'w>,
        _: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        unsafe { state.world.get().get_component::<T>(entity).ok() }
    }
}

impl<T> QueryFilter for &mut T
where
    T: 'static,
{
    type State<'w> = State<'w>;

    type Item<'w> = &'w mut T;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .write::<T>(BorrowStorage::Component)
            .unwrap_or_else(|e| panic!("Query: {}: {}", std::any::type_name::<T>(), e))
    }

    unsafe fn create_state<'w>(world: WorldPtr<'w>) -> Self::State<'w> {
        State { world: world }
    }

    unsafe fn push_bitset<'w>(world: WorldPtr<'w>, bits: &mut MultiBits<'w>) {
        // SAFETY: No aliasing
        if let Some(storage) = unsafe { world.get().get_any_component_storage(TypeId::of::<T>()) } {
            bits.push(storage.bitset(), Op::Intersection);
        }
    }

    unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>> {
        // SAFETY: No aliasing
        unsafe {
            world
                .get()
                .get_any_component_storage(TypeId::of::<T>())
                .map(|x| x.entities())
        }
    }

    unsafe fn filter_entity<'w>(
        state: &mut Self::State<'w>,
        _: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        unsafe { state.world.get_mut().get_component_mut::<T>(entity).ok() }
    }
}
