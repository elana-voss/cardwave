//! A set of what is being worked on, shared by the tasks that work: each key
//! is held by one at a time (`Holding::start`), and dropping its `Held` frees
//! it, a task that ends early or panics too.

use std::collections::HashSet;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

use cw_core::lock;

/// The keys held, one set per server.
pub struct Holding<K>(Arc<Mutex<HashSet<K>>>);

impl<K> Default for Holding<K> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

/// A key held; dropping it frees the key.
pub struct Held<K: Eq + Hash>(Arc<Mutex<HashSet<K>>>, K);

impl<K: Clone + Eq + Hash> Holding<K> {
    /// Holds `key`; none where it is held already.
    pub fn start(&self, key: K) -> Option<Held<K>> {
        // Not `then_some`: its Held, built at once, would be dropped while
        // the lock is held, and its drop locks again.
        let free = lock(&self.0).insert(key.clone());
        free.then(|| Held(self.0.clone(), key))
    }

    /// Whether a key that `is` so is held.
    pub fn any(&self, is: impl FnMut(&K) -> bool) -> bool {
        lock(&self.0).iter().any(is)
    }
}

impl<K: Eq + Hash> Drop for Held<K> {
    fn drop(&mut self) {
        lock(&self.0).remove(&self.1);
    }
}
