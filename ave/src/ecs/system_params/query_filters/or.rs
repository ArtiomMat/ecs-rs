use std::marker::PhantomData;

use crate::ecs::system_params::query_filters::query_filter::QueryFilter;

// macro_rules! generate {
//     ($( $index: expr ),+; $( $name: ident ),+; $( $type: ident),+) => {

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Or<T>(PhantomData<T>);

impl<A, B> QueryFilter for Or<(A, B)>
where
    A: QueryFilter,
    B: QueryFilter,
{
    type State<'w> = (A::State<'w>, B::State<'w>);

    type Item<'w> = Self;

    fn borrow(checker: &mut crate::ecs::borrow_checker::BorrowChecker) {
        // Even though fetch results are discarded, they still happen and
        // may alias data.
        // Proper usage of Or<T> should regardless use flag query filters.
        A::borrow(checker);
        B::borrow(checker);
    }

    unsafe fn create_state<'w>(
        world: crate::ecs::system_params::world_ptr::WorldPtr<'w>,
    ) -> Self::State<'w> {
        unsafe { (A::create_state(world), B::create_state(world)) }
    }

    unsafe fn push_bitset<'w>(
        _: crate::ecs::system_params::world_ptr::WorldPtr<'w>,
        _: &mut crate::mem::bit_set::MultiBits<'w>,
    ) {
        // Sadly right now we can't express it...
    }

    unsafe fn get_driver<'w>(
        _: crate::ecs::system_params::world_ptr::WorldPtr<'w>,
    ) -> Option<std::collections::hash_map::Keys<'w, crate::ecs::entity::Entity, usize>> {
        // Sadly right now we can't express it...
        None
    }

    unsafe fn filter_entity<'w>(
        state: &mut Self::State<'w>,
        world: &crate::ecs::system::context::SystemContext<'w>,
        entity: crate::ecs::entity::Entity,
    ) -> Option<Self::Item<'w>> {
        if unsafe { A::filter_entity(&mut state.0, world, entity).is_some() } {
            return Some(Self(PhantomData));
        };
        if unsafe { B::filter_entity(&mut state.1, world, entity).is_some() } {
            return Some(Self(PhantomData));
        };
        None
    }
}
