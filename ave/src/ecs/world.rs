use std::{
    any::{Any, TypeId},
    collections::{HashMap, HashSet},
    fmt::Debug,
};

use crate::{
    ecs::{
        entity::Entity,
        storages::{
            AnyComponentStorage, ComponentStorage, ResourceStorage,
            event_storage::{AnyEventStorage, EventStroage},
            resource_storage::AnyResourceStorage,
        },
        system::{System, context::SystemContext},
        system_params::world_ptr::WorldPtr,
    },
    mem::gen_bit_set::GenBitSet,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Already despawned {0:?}")]
    Despawned(Entity),
    #[error("Component was not found on {0:?}")]
    ComponentNotFound(Entity),
}

/// All spawned entities have this component.
///
/// It is a crucial part of cleanup of despawned entities.
/// Without it the world cannot remove components.
pub(super) struct SpawnedEntityComponent {
    owned_components: HashSet<TypeId>,
}

/// All ran(at least once) systems have this resource.
///
/// Important to know what components are dirty relative to
/// given systems.
#[derive(Default)]
pub(super) struct RanSystemResource {
    /// The tick of the last run, if it's the first time `None`.
    last_tick: Option<usize>,
}

pub struct World {
    tick_count: usize,
    entities_set: GenBitSet,
    component_storages: HashMap<TypeId, Box<dyn AnyComponentStorage>>,
    /// Maps the type of the resource itself to the resource storage.
    resource_storages: HashMap<TypeId, Box<dyn AnyResourceStorage>>,
    event_storages: HashMap<TypeId, Box<dyn AnyEventStorage>>,
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            entities_set: GenBitSet::new(8),
            component_storages: HashMap::new(),
            resource_storages: HashMap::new(),
            event_storages: HashMap::new(),
            tick_count: 0,
        };

        // Some logic relies on these always existing
        world.get_component_storage_mut::<SpawnedEntityComponent>();
        world.get_resource_storage_mut::<RanSystemResource>();

        world
    }

    pub fn spawn(&mut self) -> Entity {
        let gen_bit = self.entities_set.acquire_or_double();

        let entity = Entity(gen_bit);

        self.insert_component(
            entity,
            SpawnedEntityComponent {
                owned_components: HashSet::new(),
            },
        )
        .expect("Entity already exists");

        entity
    }

    pub fn despawn(&mut self, entity: Entity) -> Result<(), Error> {
        self.entities_set
            .release(*entity)
            .map_err(|_| Error::Despawned(entity))?;

        let spawned_entity_component = self
            .remove_component::<SpawnedEntityComponent>(entity)
            .expect("Exists in entities_set");

        for type_id in spawned_entity_component.owned_components.iter() {
            let storage = self
                .component_storages
                .get_mut(type_id)
                .expect("Registered as owned");
            storage.remove(entity);
        }

        Ok(())
    }

    pub fn insert_component<T: 'static>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), Error> {
        if !self.entities_set.contains(*entity) {
            return Err(Error::Despawned(entity));
        }

        let tick = self.tick_count;

        let storage = self.get_component_storage_mut::<T>();
        storage.insert(entity, component, tick);

        let valid_storage = self.get_component_storage_mut::<SpawnedEntityComponent>();
        let valid_component = valid_storage
            .get_mut(entity, tick)
            .expect("All entites have this component");
        valid_component.owned_components.insert(TypeId::of::<T>());

        Ok(())
    }

    pub fn get_component<T: 'static>(&self, entity: Entity) -> Result<&T, Error> {
        if !self.entities_set.contains(*entity) {
            return Err(Error::Despawned(entity));
        }

        let storage = self
            .get_component_storage::<T>()
            .ok_or(Error::ComponentNotFound(entity))?;

        storage.get(entity).ok_or(Error::ComponentNotFound(entity))
    }

    pub fn remove_component<T: 'static>(&mut self, entity: Entity) -> Result<T, Error> {
        if !self.entities_set.contains(*entity) {
            return Err(Error::Despawned(entity));
        }

        let tick = self.tick_count;

        let valid_storage = self.get_component_storage_mut::<SpawnedEntityComponent>();
        let spawned_entity_component = valid_storage
            .get_mut(entity, tick)
            .expect("All entites have this component");
        spawned_entity_component
            .owned_components
            .remove(&TypeId::of::<T>());

        let storage = self.get_component_storage_mut::<T>();

        storage
            .remove(entity)
            .ok_or(Error::ComponentNotFound(entity))
    }

    /// Returns a mutable reference to the component.
    ///
    /// Considers it dirty since this tick.
    pub fn get_component_mut<T: 'static>(&mut self, entity: Entity) -> Result<&mut T, Error> {
        if !self.entities_set.contains(*entity) {
            return Err(Error::Despawned(entity));
        }

        let tick = self.tick_count;

        let storage = self.get_component_storage_mut::<T>();

        storage
            .get_mut(entity, tick)
            .ok_or(Error::ComponentNotFound(entity))
    }

    pub(super) fn get_resource_storage_mut<T: 'static>(&mut self) -> &mut ResourceStorage<T> {
        let type_id = TypeId::of::<T>();

        let type_erased: &mut dyn Any = &mut **self
            .resource_storages
            .entry(type_id)
            .or_insert(Box::new(ResourceStorage::<T>::new()));

        type_erased.downcast_mut::<ResourceStorage<T>>().unwrap()
    }

    pub(super) fn get_resource_storage<T: 'static>(&self) -> Option<&ResourceStorage<T>> {
        let type_id = TypeId::of::<T>();

        let type_erased: &dyn Any = &**self.resource_storages.get(&type_id)?;

        type_erased.downcast_ref()
    }

    pub fn insert_global<T: 'static>(&mut self, global: T) {
        self.get_resource_storage_mut::<T>().insert_global(global)
    }

    pub fn remove_global<T: 'static>(&mut self) -> Option<T> {
        self.get_resource_storage_mut::<T>().remove_global()
    }

    pub fn get_event_storage_mut<T: 'static>(&mut self) -> &mut EventStroage<T> {
        let type_id = TypeId::of::<T>();

        let type_erased: &mut dyn Any = &mut **self
            .event_storages
            .entry(type_id)
            .or_insert(Box::new(EventStroage::<T>::new()));

        type_erased.downcast_mut::<EventStroage<T>>().unwrap()
    }

    pub(super) fn get_event_storage<T: 'static>(&self) -> Option<&EventStroage<T>> {
        let type_id = TypeId::of::<T>();

        let type_erased: &dyn Any = &**self
            .event_storages
            .get(&type_id)?;

        type_erased.downcast_ref::<EventStroage<T>>()
    }

    pub fn push_event_listener<T, M, S>(&mut self, sys: S)
    where
        S: System<M> + 'static,
        T: 'static,
    {
        self.get_event_storage_mut::<T>().push_event_listener(sys);
    }

    pub fn push_event<T>(&mut self, event: T)
    where
        T: 'static,
    {
        let mut storage = std::mem::replace(
            self.get_resource_storage_mut::<RanSystemResource>(),
            ResourceStorage::new(),
        );
        let world = WorldPtr::new(self);
        let tick = self.tick_count;

        self.get_event_storage_mut::<T>().push(event, &mut |tid| {
            let last_tick = storage
                .get_or_insert_any(tid, || Default::default())
                .last_tick;

            SystemContext {
                world,
                last_tick: last_tick,
                tick,
            }
        });

        *self.get_resource_storage_mut::<RanSystemResource>() = storage;
    }

    pub fn run_system<'w, M, S>(&'w mut self, mut sys: S) -> Option<S::Result>
    where
        S: System<M> + 'static,
        S::Result: Debug,
    {
        S::borrow_check();

        let last_tick = self
            .get_resource_storage_mut::<RanSystemResource>()
            .get_or_insert::<S>(|| Default::default())
            .last_tick;

        let ctx = SystemContext {
            world: WorldPtr::new(self),
            last_tick: last_tick,
            tick: self.tick_count,
        };
        let result = unsafe { sys.run(ctx) };

        self.get_resource_storage_mut::<RanSystemResource>()
            .get_mut::<S>()
            .expect("Added above")
            .last_tick = Some(self.tick_count);

        result
    }

    pub fn tick(&mut self) {
        // Clear all events for next tick.
        for storage in self.event_storages.values_mut() {
            storage.clear();
        }

        self.tick_count += 1;
    }

    /// If the component storage doesn't already exist creates it. So can't error.
    ///
    /// Returns a reference to the component storage of components `T`.
    pub(super) fn get_component_storage_mut<T: 'static>(&mut self) -> &mut ComponentStorage<T> {
        let type_id = TypeId::of::<T>();

        let type_erased: &mut dyn Any = &mut **self
            .component_storages
            .entry(type_id)
            .or_insert(Box::new(ComponentStorage::<T>::new()));

        type_erased.downcast_mut::<ComponentStorage<T>>().unwrap()
    }

    /// Returns a reference to the component storage of components `T`.
    /// May return `None` if the component storage of components `T` doesn't exist.
    pub(super) fn get_component_storage<T: 'static>(&self) -> Option<&ComponentStorage<T>> {
        let type_id = TypeId::of::<T>();

        let type_erased: &dyn Any = &**self.component_storages.get(&type_id)?;

        type_erased.downcast_ref()
    }

    /// Returns a reference to the component storage of components `T`.
    /// The form however of the return value is `AnyComponentStorage` which
    /// sidesteps generics at the cost of less freedom.
    pub(super) fn get_any_component_storage(
        &self,
        type_id: TypeId,
    ) -> Option<&dyn AnyComponentStorage> {
        let type_erased: &dyn AnyComponentStorage = &**self.component_storages.get(&type_id)?;
        Some(type_erased)
    }

    /// Returns `None` if the index is out of range or belongs to an entity that no longer exists.
    pub(super) fn index_to_entity(&self, index: usize) -> Option<Entity> {
        self.entities_set
            .upgrade(index)
            .map(|gen_bit| Entity(gen_bit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SpawnedEntityComponent and RanSystemResource storages exists on a fresh new world.
    #[test]
    fn fundamental_storages_exist() {
        let world = World::new();
        assert!(
            world
                .get_component_storage::<SpawnedEntityComponent>()
                .is_some()
        );
        assert!(world.get_resource_storage::<RanSystemResource>().is_some());
    }
}
