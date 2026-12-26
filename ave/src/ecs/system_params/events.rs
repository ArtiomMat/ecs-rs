use std::ops::Deref;

use crate::ecs::{
    borrow_checker::{BorrowChecker, BorrowStorage},
    system::context::SystemContext,
    system_params::system_param::SystemParam,
};

/// An iterator over last tick's events written for `T`
pub struct Events<'w, T>(std::slice::Iter<'w, T>);

impl<'w, T> Iterator for Events<'w, T> where T: 'static {
    type Item = &'w T;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }
}

impl<'w, T> Deref for Events<'w, T> {
    type Target = std::slice::Iter<'w, T>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> SystemParam for Events<'_, T>
where
    T: 'static,
{
    type Item<'w> = Events<'w, T>;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .read::<T>(BorrowStorage::Event)
            .unwrap_or_else(|e| panic!("Events: {}: {}", std::any::type_name::<T>(), e));
    }

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>> {
        // SAFETY: Assume that it knows its unsafe.
        Some(unsafe { Events(ctx.world.get().get_event_storage::<T>()?.iter()) })
    }
}
