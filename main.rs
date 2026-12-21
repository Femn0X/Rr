use std::any::Any as StdAny;
use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A small, owned wrapper around a value.
pub struct Any<T> {
    val: T,
}

impl<T> Any<T> {
    pub fn new(value: T) -> Self {
        Self { val: value }
    }

    pub fn get(&self) -> &T {
        &self.val
    }

    pub fn into_inner(self) -> T {
        self.val
    }
}

/// A value paired with a process-wide unique identifier.
pub struct SBox<T> {
    val: T,
    id: u64,
}

impl<T> SBox<T> {
    pub fn new(value: T) -> Self {
        Self {
            val: value,
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn get(&self) -> &T {
        &self.val
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.val
    }

    pub fn into_inner(self) -> T {
        self.val
    }
}

/// A typed key into a [Registry]. Handles cannot be forged outside this module.
pub struct Handle<T> {
    id: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T> Copy for Handle<T> {}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Handle<T> {
    pub fn id(&self) -> u64 {
        self.id
    }
}

/// Stores values of different types behind stable, typed handles.
///
/// Values must be 'static + Send + Sync, so a registry can safely be shared
/// behind the usual synchronization primitives when needed.
#[derive(Default)]
pub struct Registry {
    values: HashMap<u64, Box<dyn StdAny + Send + Sync>>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert<T>(&mut self, value: T) -> Handle<T>
    where
        T: StdAny + Send + Sync,
    {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        self.values.insert(id, Box::new(value));
        Handle {
            id,
            marker: PhantomData,
        }
    }

    pub fn get<T>(&self, handle: Handle<T>) -> Option<&T>
    where
        T: StdAny + Send + Sync,
    {
        self.values.get(&handle.id)?.downcast_ref::<T>()
    }

    pub fn get_mut<T>(&mut self, handle: Handle<T>) -> Option<&mut T>
    where
        T: StdAny + Send + Sync,
    {
        self.values.get_mut(&handle.id)?.downcast_mut::<T>()
    }

    pub fn remove<T>(&mut self, handle: Handle<T>) -> Option<T>
    where
        T: StdAny + Send + Sync,
    {
        let value = self.values.remove(&handle.id)?;
        value.downcast::<T>().ok().map(|boxed| *boxed)
    }

    pub fn contains<T>(&self, handle: Handle<T>) -> bool {
        self.values.contains_key(&handle.id)
    }

    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn clear(&mut self) {
        self.values.clear();
    }
}

fn main() {
    let mut registry = Registry::new();

    let username = registry.insert(String::from("femnox"));
    let scores = registry.insert(vec![10_u32, 20, 30]);
    let online = registry.insert(true);

    if let Some(name) = registry.get(username) {
        println!("user #{}: {name}", username.id());
    }

    if let Some(values) = registry.get_mut(scores) {
        values.push(40);
    }

    println!("scores: {:?}", registry.get(scores));
    println!("online: {:?}", registry.get(online));
    println!("objects stored: {}", registry.len());

    registry.remove(online);
    println!("objects after removing online flag: {}", registry.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_multiple_types() {
        let mut registry = Registry::new();
        let text = registry.insert(String::from("hello"));
        let number = registry.insert(42_u32);

        assert_eq!(registry.get(text).map(String::as_str), Some("hello"));
        assert_eq!(registry.get(number), Some(&42));
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn mutation_is_visible() {
        let mut registry = Registry::new();
        let counter = registry.insert(1_u32);

        *registry.get_mut(counter).unwrap() += 1;

        assert_eq!(registry.get(counter), Some(&2));
    }

    #[test]
    fn remove_returns_the_owned_value() {
        let mut registry = Registry::new();
        let handle = registry.insert(String::from("gone"));

        assert_eq!(registry.remove(handle).as_deref(), Some("gone"));
        assert!(!registry.contains(handle));
        assert!(registry.get(handle).is_none());
    }

    #[test]
    fn ids_are_unique() {
        let first = SBox::new("first");
        let second = SBox::new("second");

        assert_ne!(first.id(), second.id());
    }

    #[test]
    fn clear_empties_the_registry() {
        let mut registry = Registry::new();
        registry.insert(1_u8);
        registry.insert(2_u8);

        registry.clear();

        assert!(registry.is_empty());
    }
}
