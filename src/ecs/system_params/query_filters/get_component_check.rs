//! Implements the requirement of the entity to have some component `T`.

use std::{any::TypeId, collections::hash_map::Keys, marker::PhantomData};

use crate::{
    ecs::{
        borrow_checker::BorrowChecker, entity::Entity, system::context::SystemContext, system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr}, world::SpawnedEntityComponent,
    }, mem::bit_set::{MultiBits, Op},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetComponentCheck<T, const WITH: bool>(PhantomData<T>);

impl<T, const WITH: bool> QueryFilter for GetComponentCheck<T, WITH>
where
    T: 'static,
{
    type State<'w> = ();

    type Item<'w> = GetComponentCheck<T, WITH>;

    fn borrow(_: &mut BorrowChecker) {
        // There is no way to access T
    }

    unsafe fn create_state<'w>(_: WorldPtr<'w>) -> Self::State<'w> {
        ()
    }

    unsafe fn push_bitset<'w>(world: WorldPtr<'w>, bits: &mut MultiBits<'w>) {
        // SAFETY: No aliasing
        if let Some(storage) = unsafe { world.get().get_any_component_storage(TypeId::of::<T>()) } {
            bits.push(storage.bitset(), if WITH { Op::Intersection } else { Op::Difference });
        }
    }

    unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>> {
        if WITH {
            unsafe {
                // SAFETY: No aliasing
                world
                    .get()
                    .get_any_component_storage(TypeId::of::<T>())
                    .map(|x| x.entities())
            }
        } else {
            // We return the set of all entities because we have no way to obtain
            // an iterator over those without T as of now.

            // SAFETY: No aliasing
            unsafe {
                world
                    .get()
                    .get_any_component_storage(TypeId::of::<SpawnedEntityComponent>())
                    .map(|s| s.entities())
            }
        }
    }

    unsafe fn filter_entity<'w>(
        _: &mut Self::State<'w>,
        ctx: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>> {
        let with = unsafe { ctx.world.get().get_component::<T>(entity).is_ok() };
        if WITH == with {
            Some(Self(PhantomData))
        } else {
            None
        }
    }
}
