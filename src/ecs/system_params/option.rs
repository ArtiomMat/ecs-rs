use crate::ecs::{
    borrow_checker::BorrowChecker, system::context::SystemContext, system_params::system_param::SystemParam,
};

impl<T> SystemParam for Option<T>
where
    T: SystemParam,
{
    type Item<'w> = Option<T::Item<'w>>;

    fn borrow(checker: &mut BorrowChecker) {
        T::borrow(checker);
    }

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>> {
        // SAFETY: Assume that it knows its unsafe.
        Some(unsafe { T::fetch(ctx) })
    }
}
