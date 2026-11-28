use std::marker::PhantomData;

use crate::ecs::{
    borrow_checker::BorrowChecker,
    system_params::{system_param::SystemParam, world_ptr::WorldPtr},
};

pub trait System<Marker> {
    type Result;

    fn borrow_check();

    unsafe fn run(&mut self, world: WorldPtr) -> Self::Result;
}

/// Implements [`System`] for functions that take any [`SystemParam`] and
/// return any arbitrary value back.
///
/// Done through a few tricks(that I still don't fully understand tbh):
/// - `where F: FnMut($($type,)+) -> R` makes it so that the signature
///   of the function is recognized as a candidate of [`System`], since
///   this item specifies no lifetime, it specifies `T: SystemParam`.
/// - `where F: for<'a> FnMut($( $type::Item<'a>, )+) -> R` makes it so
///   that the implementation of [`System::run()`] recognizes the parameters
///   as candidates of [`SystemParam`]
/// - `where $( $type: SystemParam, )+` just says that each parameter
///   needs to be a `SystemParam`.
/// - The trick relies on [`SystemParam::Item`] being equal to its type,
///   just with its lifetime parameter replaced with `'w`. [`super::Query`] is a prime
///   example, notice how its [`SystemParam::Item`] is just itself with `'w`.
macro_rules! generate {
    ($( $type: ident ),+) => {
        impl<F, $($type,)+ R> System<PhantomData<fn($($type,)+) -> R>> for F
        where
            F: FnMut($($type,)+) -> R,
            F: for<'a> FnMut($( $type::Item<'a>, )+) -> R,
            $( $type: SystemParam, )+
        {
            type Result = R;

            fn borrow_check() {
                let mut borrow_checker = BorrowChecker::new();
                $( $type::borrow(&mut borrow_checker); )+
            }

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
