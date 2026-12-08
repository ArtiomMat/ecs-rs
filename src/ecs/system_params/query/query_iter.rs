use std::{collections::hash_map::Keys, marker::PhantomData};

use crate::{
    ecs::{
        Query,
        entity::Entity,
        storages::{AnyComponentStorage, ComponentStorage},
        system_params::query_filters::query_filter::QueryFilter,
        world::SpawnedEntityComponent,
    },
    mem::bit_set::{MultiBits, Op::Intersection},
};

enum Startegy<'w> {
    Driver(Keys<'w, Entity, usize>),
    BitSet(MultiBits<'w>),
}

pub struct QueryIter<'a, 'w, Filter>
where
    Filter: QueryFilter,
{
    _phantom_filter: PhantomData<Filter>,
    query: &'a Query<'w, Filter>,
    strategy: Startegy<'w>,
}

impl<'a, 'w, Filter> QueryIter<'a, 'w, Filter>
where
    Filter: QueryFilter,
{
    unsafe fn get_valid_entity_component_storage(
        query: &'a Query<'w, Filter>,
    ) -> &'w ComponentStorage<SpawnedEntityComponent> {
        unsafe {
            query
                .ctx
                .world
                .get()
                .get_component_storage::<SpawnedEntityComponent>()
                .unwrap()
        }
    }

    pub fn new(query: &'a Query<'w, Filter>) -> Self {
        // SAFETY: No aliasing
        let driver = unsafe {
            Filter::get_driver(query.ctx.world)
                .unwrap_or(Self::get_valid_entity_component_storage(query).entities())
        };

        let mut bits = MultiBits::new();
        // SAFETY: No aliasing
        unsafe { Filter::push_bitset(query.ctx.world, &mut bits) };
        if bits.pushed_count() == 0 {
            bits.push(
                unsafe { Self::get_valid_entity_component_storage(query).bitset() },
                Intersection,
            );
        }

        // If the driver method causes a lot less lookups prefer that.
        // Why "a lot"? Because the driver method is hashed, and will cause index chasing almost always,
        // we only want it if it's really small compared to the bitset method.
        let strategy = if driver.len() * 10 < bits.max_capacity() {
            Startegy::Driver(driver)
        } else {
            Startegy::BitSet(bits)
        };

        Self {
            _phantom_filter: PhantomData,
            query,
            strategy,
        }
    }
}

impl<'w, Filter> Iterator for QueryIter<'_, 'w, Filter>
where
    Filter: QueryFilter,
{
    type Item = Filter::Item<'w>;

    fn next(&mut self) -> Option<Self::Item> {
        // TODO: Check if it's actually sound, it doesn't feel right that none of this is unsafe.

        let entity = match &mut self.strategy {
            Startegy::Driver(keys) => keys.next().cloned(),
            Startegy::BitSet(bits) => bits.next().and_then(|b| {
                // If the return value is None then we should have reached a stale bit resulting from a Difference or something.
                // This will just propagate, we are fine.
                unsafe { self.query.ctx.world.get().index_to_entity(b) }
            }),
        }?;

        self.query.get(entity)
    }
}

#[cfg(test)]
mod tests {
    //! The iterator is an optimization running over Query, and so it should be treated as a separate way to query
    //! entities because it may accidentally break existing query matching through its wrapping.
    //!
    //! Tests here primarily aim to ensure that:
    //! - We don't panic.
    //! - We don't cause UB on valid inputs(Which needs Miri but can be revealed via crashes).
    //! - We always return matching entities.
    //! - We never return non-matching entities.

    use crate::ecs::{
        World,
        system::context::SystemContext,
        system_params::{system_param::SystemParam, world_ptr::WorldPtr},
    };

    use super::*;

    #[test]
    fn empty() {
        let mut world = World::new();

        let world_ptr = WorldPtr::new(&mut world);
        let query: Query<(&i8, &i16)> = unsafe {
            Query::fetch(SystemContext {
                world: world_ptr,
                last_tick: None,
                tick: 0,
            })
            .unwrap()
        };
        let mut iter = QueryIter::new(&query);

        assert_eq!(iter.next(), None)
    }

    #[test]
    fn removed_via_despawn_not_matched() {
        const MOST_ENTITIES: usize = 100;
        const LESS_ENTITIES: usize = 56;

        let mut world = World::new();

        for _ in 0..MOST_ENTITIES {
            _ = world.spawn();
        }

        // Add i16 only to even entities, and always add i8
        for i in 0..MOST_ENTITIES {
            if i % 2 == 0 {
                world
                    .insert_component(world.index_to_entity(i).unwrap(), 0i16)
                    .unwrap();
            }
            world
                .insert_component(world.index_to_entity(i).unwrap(), 0i8)
                .unwrap();
        }

        // Remove i16 ranging from LESS_ENTITIES to MOST_ENTITIES
        for i in LESS_ENTITIES..MOST_ENTITIES {
            if i % 2 == 0 {
                world
                    .remove_component::<i16>(world.index_to_entity(i).unwrap())
                    .unwrap();
            }
        }

        let world_ptr = WorldPtr::new(&mut world);
        let query: Query<(&i8, &i16, Entity)> = unsafe {
            Query::fetch(SystemContext {
                world: world_ptr,
                last_tick: None,
                tick: 0,
            })
            .unwrap()
        };
        let iter = QueryIter::new(&query);

        // NOTE: We may fail here because we chose the hashmap driver method
        for (i, x) in iter.enumerate() {
            let entity = x.2;
            assert_eq!(entity.index() as usize, i * 2);
            assert!((entity.index() as usize) < LESS_ENTITIES);
        }
    }

    #[test]
    fn random_placement() {
        todo!("Add many entities then remove them and see that we don't get stale ones or panic")
    }
}
