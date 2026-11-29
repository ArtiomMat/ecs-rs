use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

struct GlobalSystem;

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

    pub fn remove<Sys: 'static>(&mut self) -> Option<T> {
        self.resources.remove(&TypeId::of::<Sys>())
    }

    pub fn get<Sys: 'static>(&self) -> Option<&T> {
        self.resources.get(&TypeId::of::<Sys>())
    }

    pub fn get_mut<Sys: 'static>(&mut self) -> Option<&mut T> {
        self.resources.get_mut(&TypeId::of::<Sys>())
    }

    pub fn insert_global(&mut self, resource: T) {
        self.insert::<GlobalSystem>(resource)
    }

    pub fn get_global(&self) -> Option<&T> {
        self.get::<GlobalSystem>()
    }

    pub fn get_global_mut(&mut self) -> Option<&mut T> {
        self.get_mut::<GlobalSystem>()
    }

    pub fn remove_global(&mut self) -> Option<T> {
        self.remove::<GlobalSystem>()
    }
}

impl<T: 'static> AnyResourceStorage for ResourceStorage<T> {}
