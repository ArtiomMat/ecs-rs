use crate::ecs::{borrow_checker::BorrowChecker, system::context::SystemContext};

/// A trait that any type that is a system parameter(literally placed in the function itself) must implement.
///
/// E.g. `Query`, `Global`, `Local`, etc.
pub trait SystemParam {
    type Item<'w>;

    /// Inserts all its borrows in `checker`.
    fn borrow(checker: &mut BorrowChecker);

    unsafe fn fetch<'w>(ctx: SystemContext<'w>) -> Option<Self::Item<'w>>;
}
