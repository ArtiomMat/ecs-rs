//! Implements the requirement of the entity to have some component `T`.

use std::{any::TypeId, collections::hash_map::Keys, marker::PhantomData};

use crate::{
    ecs::{
        borrow_checker::BorrowChecker,
        entity::Entity,
        storages,
        system::context::SystemContext,
        system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr},
    },
    mem::bit_set::{MultiBits, Op},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteTickCheck<T, const DIRTY: bool>(PhantomData<T>);

impl<T, const DIRTY: bool> QueryFilter for WriteTickCheck<T, DIRTY>
where
    T: 'static,
{
    type State<'w> = ();

    type Item<'w> = WriteTickCheck<T, DIRTY>;

    fn borrow(_: &mut BorrowChecker) {
        // There is no way to access T
    }

    unsafe fn create_state<'w>(_: WorldPtr<'w>) -> Self::State<'w> {
        ()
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
        _: &mut Self::State<'w>,
        ctx: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        let Some(last_tick) = ctx.last_tick else {
            // If it's the first run of the system then the component is dirty
            // not clean.
            return if DIRTY { Some(Self(PhantomData)) } else { None };
        };
        let storage = unsafe { ctx.world.get().get_component_storage::<T>() }?;
        let ticks = storage.get_ticks(entity)?;
        let write_tick = ticks.write?;

        if DIRTY == (write_tick > last_tick) {
            Some(Self(PhantomData))
        } else {
            None
        }
    }
}
