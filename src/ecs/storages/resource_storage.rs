use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

pub struct ResourceStorage<T> {
    /// The key is the ID of the system.
    resources: HashMap<TypeId, T>,
}

pub trait AnyResourceStorage: Any {}

impl<T> ResourceStorage<T> {
    pub fn new() -> Self {
        Self {
            resources: HashMap::new(),
        }
    }

    pub fn insert<Sys: 'static>(&mut self, resource: T) {
        self.resources.insert(TypeId::of::<Sys>(), resource);
    }

    pub fn insert_global(&mut self, resource: T) {
        struct GlobalSystem;
        self.resources.insert(TypeId::of::<GlobalSystem>(), resource);
    }
}

impl<T: 'static> AnyResourceStorage for ResourceStorage<T> {}
