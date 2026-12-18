//! Implements access to globals.

use crate::ecs::{
    borrow_checker::{BorrowChecker, BorrowStorage}, system::context::SystemContext, system_params::system_param::SystemParam,
};

use super::world_ptr::WorldPtr;

impl<T> SystemParam for &T
where
    T: 'static,
{
    type Item<'w> = &'w T;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .read::<T>(BorrowStorage::Resource)
            .unwrap_or_else(|e| panic!("Global: {}: {}", std::any::type_name::<T>(), e))
    }

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>> {
        unsafe { ctx.world.get().get_resource_storage()?.get_global() }
    }
}

impl<T> SystemParam for &mut T
where
    T: 'static,
{
    type Item<'w> = &'w mut T;

    fn borrow(checker: &mut BorrowChecker) {
        checker
            .write::<T>(BorrowStorage::Resource)
            .unwrap_or_else(|e| panic!("Global: {}: {}", std::any::type_name::<T>(), e))
    }

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>> {
        unsafe { ctx.world.get_mut().get_resource_storage_mut().get_global_mut() }
    }
}
