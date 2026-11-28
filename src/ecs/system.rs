use std::marker::PhantomData;

use crate::ecs::system_params::{system_param::SystemParam, world_ptr::WorldPtr};

pub trait System<Marker> {
    type Result;

    unsafe fn run(&mut self, world: WorldPtr) -> Self::Result;
}

macro_rules! generate {
    ($( $type: ident ),+) => {
        impl<F, $($type,)+ R> System<PhantomData<fn($($type,)+) -> R>> for F
        where
            F: FnMut($($type,)+) -> R,
            F: for<'a> FnMut($( $type::Item<'a>, )+) -> R,
            $( $type: SystemParam, )+
        {
            type Result = R;

            unsafe fn run(&mut self, world: WorldPtr) -> Self::Result {
                // SAFETY: Relying on validation above
                unsafe { self($( $type::fetch(world), )+) }
            }
        }
    };
}

generate!(A);
generate!(A, B);
generate!(A, B, C);
generate!(A, B, C, D);
generate!(A, B, C, D, E);
generate!(A, B, C, D, E, G);
generate!(A, B, C, D, E, G, H);
generate!(A, B, C, D, E, G, H, I);
generate!(A, B, C, D, E, G, H, I, J);
generate!(A, B, C, D, E, G, H, I, J, K);
generate!(A, B, C, D, E, G, H, I, J, K, L);
generate!(A, B, C, D, E, G, H, I, J, K, L, M);
