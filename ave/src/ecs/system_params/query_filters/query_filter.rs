use std::collections::hash_map::Keys;

use crate::{
    ecs::{borrow_checker::BorrowChecker, entity::Entity, system::context::SystemContext, system_params::world_ptr::WorldPtr}, mem::bit_set::MultiBits,
};

/// A trait that anything that can be a `Filter` in `Query<Filter>` must implement.
///
/// E.g. `(A: QueryFilter, B: QueryFilter)`, `&T`, `&mut T`, `Option<T: QueryFilter>`, etc.
///
/// Unsafe because it accesses `WorldPtr`.
pub trait QueryFilter {
    type State<'w>;
    type Item<'w>;

    /// Inserts all its borrows into `checker`.
    fn borrow(checker: &mut BorrowChecker);

    unsafe fn create_state<'w>(world: WorldPtr<'w>) -> Self::State<'w>;

    /// Pushes a bitset into `bits` to narrow down the search for matching
    /// entities of the query. The pushed bitset+operation **must** result
    /// in the set of all entities that would match this filter.
    ///
    /// Pushing is optional, this can be a no-op if it's non-trivial to
    /// express the operation.
    ///
    /// Iterator decides if it will use the bitset method or the driver method.
    ///
    /// # Safety
    /// The returned value immutably references `world`, you must
    /// not mutably reference `world` again until the returned
    /// value is unused.
    unsafe fn push_bitset<'w>(world: WorldPtr<'w>, bits: &mut MultiBits<'w>);

    /// Returns an exact size iterator that is derived from the component storage
    /// hashmap of entities. It is compared to proposals of other query filters,
    /// with the smallest one chosen for iteration.
    ///
    /// Optional.
    ///
    /// Iterator decides if it will use the bitset method or the driver method.
    ///
    /// # Safety
    /// The returned value immutably references `world`, you must
    /// not mutably reference `world` again until the returned
    /// value is unused.
    unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>>;

    unsafe fn filter_entity<'w>(
        state: &mut Self::State<'w>,
        world: &SystemContext<'w>,
        entity: Entity,
    ) -> Option<Self::Item<'w>>;
}
