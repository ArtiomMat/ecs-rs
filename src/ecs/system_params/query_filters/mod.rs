pub type With<T> = get_component_check::GetComponentCheck<T, true>;
pub type Without<T> = get_component_check::GetComponentCheck<T, false>;

pub type Dirty<T> = write_tick_check::WriteTickCheck<T, true>;
pub type Clean<T> = write_tick_check::WriteTickCheck<T, false>;

pub mod entity;
pub mod get_component_check;
pub mod option;
pub mod query_filter;
pub mod refs;
pub mod tuples;
pub mod write_tick_check;
pub mod or;
