use std::ops::Deref;

use crate::ecs::{
    borrow_checker::{BorrowChecker, BorrowStorage},
    system::context::SystemContext,
    system_params::system_param::SystemParam,
};

pub struct LastEvent<'w, T>(pub &'w T);

impl<T> LastEvent<'_, T> {
    pub fn get(&self) -> &T {
        self.0
    }
}

impl<T> Deref for LastEvent<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.get()
    }
}

impl<T> SystemParam for LastEvent<'_, T>
where
    T: 'static,
{
    type Item<'w> = LastEvent<'w, T>;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .read::<T>(BorrowStorage::Event)
            .unwrap_or_else(|e| panic!("LastEvent: {}: {}", std::any::type_name::<T>(), e));
    }

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>> {
        // SAFETY: Assume that it knows its unsafe.
        Some(unsafe { LastEvent(ctx.world.get().get_event_storage::<T>()?.last()?) })
    }
}
