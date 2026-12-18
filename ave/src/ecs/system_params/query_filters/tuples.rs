//! Implements tuples of query parameters.

use std::collections::hash_map::Keys;

use crate::{
    ecs::{
        borrow_checker::BorrowChecker,
        entity::Entity,
        system::context::SystemContext,
        system_params::{query_filters::query_filter::QueryFilter, world_ptr::WorldPtr},
    },
    mem::bit_set::MultiBits,
};

macro_rules! generate {
    ($( $index: expr ),+; $( $name: ident ),+; $( $type: ident),+) => {
        impl<$($type),+> QueryFilter for ($($type,)+)
        where
            $($type: QueryFilter,)+
        {
            type State<'w> = ();

            type Item<'w> = ($($type::Item<'w>,)+);

            fn borrow(checker: &mut BorrowChecker) {
                $( $type::borrow(checker); )+
            }

            unsafe fn create_state<'w>(_: WorldPtr<'w>) -> Self::State<'w> {
                ()
            }

            unsafe fn filter_entity<'w>(
                _: &mut Self::State<'w>,
                ctx: &SystemContext<'w>,
                entity: Entity,
            ) -> Option<Self::Item<'w>> {
                unsafe {
                    $(
                        let $name = {
                            let mut state = $type::create_state(ctx.world);
                            $type::filter_entity(&mut state, ctx, entity)?
                        };
                    )+
                    Some(($($name,)+))
                }
            }

            unsafe fn get_driver<'w>(world: WorldPtr<'w>) -> Option<Keys<'w, Entity, usize>> {
                // SAFETY: We create the slice one by one it is safe to call `driver()` sequentially.
                let min_i = unsafe { [ $( $type::get_driver(world), )+ ] }
                    .iter()
                    .enumerate()
                    .min_by_key(|&(_index, driver)| driver.as_ref().map(|d| d.len()))
                    .map(|(index, _driver)| index)?;

                // SAFETY: We call `driver()` once per pattern.
                unsafe {
                    match min_i {
                        $( $index => $type::get_driver(world), )+
                        _ => unreachable!(),
                    }
                }
            }

            unsafe fn push_bitset<'w>(world: WorldPtr<'w>, bits: &mut MultiBits<'w>) {
                unsafe {
                    $( $type::push_bitset(world, bits); )+
                }
            }
        }
    };
}

// NOTE: For now it's 0..8 because it's the amount of parts the bits iterator in BitSet takes until spilling to heap.
//       Remember that you can nest tuples too...

generate!(0; a; A);
generate!(0, 1; a, b; A, B);
generate!(0, 1, 2; a, b, c; A, B, C);
generate!(0, 1, 2, 3; a, b, c, d; A, B, C, D);
generate!(0, 1, 2, 3, 4; a, b, c, d, e; A, B, C, D, E);
generate!(0, 1, 2, 3, 4, 5; a, b, c, d, e, f; A, B, C, D, E, F);
generate!(0, 1, 2, 3, 4, 5, 6; a, b, c, d, e, f, g; A, B, C, D, E, F, G);
generate!(0, 1, 2, 3, 4, 5, 6, 7; a, b, c, d, e, f, g, h; A, B, C, D, E, F, G, H);
