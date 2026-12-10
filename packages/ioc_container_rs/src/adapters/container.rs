use crate::{
    errors::error::Error,
    ports::container_port::{ContainerPort, ContainerStorage, ContainerValue},
};
use std::any::TypeId;

pub struct Container {
    storage: ContainerStorage,
}

impl ContainerPort for Container {
    fn create(storage: ContainerStorage) -> Self {
        Self { storage }
    }

    fn get(&self, key: TypeId, name: &'static str) -> Result<ContainerValue, Error> {
        self.storage
            .get(&key)
            .and_then(|cell| cell.get())
            .cloned()
            .ok_or_else(|| Error::from(format!("Adapter {name} is not built")))
    }

    fn insert(&self, key: TypeId, value: ContainerValue) -> Result<(), Error> {
        let cell = self
            .storage
            .get(&key)
            .ok_or_else(|| Error::from("Adapter is not bound"))?;

        cell.set(value)
            .map_err(|_| Error::from("Adapter is already built"))?;

        Ok(())
    }

    fn existed(&self, key: TypeId) -> bool {
        self.storage
            .get(&key)
            .is_some_and(|cell| cell.get().is_some())
    }
}
