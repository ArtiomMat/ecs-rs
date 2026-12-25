use std::any::{Any, TypeId};

use crate::ecs::{
    system::{System, context::SystemContext},
    world::RanSystemResource,
};

pub struct EventStroage<T> {
    events: Vec<T>,
    listeners: Vec<(TypeId, Box<dyn FnMut(SystemContext)>)>,

    /// When we dispatch we need to construct one [`SystemContext`] per listener.
    ///
    /// Due to aliasing constraints we need to prefetch them(hence this `Vec`).
    /// And due to allocation overhead the `Vec` persists here so that
    /// after we warm up we have 0 allocations per dispatch.
    ran_system_resources: Vec<RanSystemResource>,
}

pub trait AnyEventStorage: Any {
    fn clear(&mut self);
}

impl<T> EventStroage<T>
where
    T: 'static,
{
    pub fn new() -> Self {
        Self {
            events: Vec::new(),
            listeners: Vec::new(),
            ran_system_resources: Vec::new(),
        }
    }

    /// A listener system should know:
    /// - It will run every time an event is pushed, nothing stops it from
    ///   being ran in other places, it's just discouraged due to the next
    ///   point.
    /// - `LastEvent<T>` is the recommended system parameter to use to always
    ///   have in a listener system, it's the only way to receive data.
    /// - Its result is discarded, so it's recommended that it returns nothing.
    ///
    /// A listener is recommended to have a system parameter of `LastEvent<T>`
    /// to be useful.
    pub fn push_event_listener<M, S>(&mut self, mut sys: S)
    where
        S: System<M> + 'static,
    {
        S::borrow_check();

        let l = move |ctx: SystemContext|
            // SAFETY: We just borrow checked.
            // TODO: Add more safety notes.
            unsafe {
            _ = sys.run(ctx);
        };

        self.listeners.push((TypeId::of::<S>(), Box::new(l)));
    }

    pub fn push<'w>(
        &mut self,
        event: T,
        context_creator: &'w mut impl FnMut(TypeId) -> SystemContext<'w>,
    ) {
        // Important to push before listeners are dispatched.
        self.events.push(event);

        for listener in self.listeners.iter_mut() {
            listener.1(context_creator(listener.0))
        }
    }

    pub fn dispatch_last_event<'w>(&self) {}

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.events.iter()
    }

    pub fn last(&self) -> Option<&T> {
        self.events.last()
    }

    pub fn clear(&mut self) {
        self.events.clear();
    }
}

impl<T> AnyEventStorage for EventStroage<T>
where
    T: 'static,
{
    fn clear(&mut self) {
        self.clear();
    }
}
