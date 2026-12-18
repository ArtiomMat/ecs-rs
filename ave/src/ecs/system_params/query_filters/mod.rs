pub type With<T> = get_component_check::GetComponentCheck<T, true>;
pub type Without<T> = get_component_check::GetComponentCheck<T, false>;

pub type Dirty<T> = write_tick_check::WriteTickCheck<T, true>;
pub type Clean<T> = write_tick_check::WriteTickCheck<T, false>;

pub type New<T> = insert_tick_check::InsertTickCheck<T, true>;
pub type Old<T> = insert_tick_check::InsertTickCheck<T, false>;

pub use or::Or;

pub mod entity;
pub mod get_component_check;
pub mod option;
pub mod query_filter;
pub mod refs;
pub mod tuples;
pub mod write_tick_check;
pub mod insert_tick_check;
pub mod or;
