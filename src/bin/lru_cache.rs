use std::collections::{HashMap, VecDeque};
struct LRUCache<K, V> {
    capacity: usize,
    map: HashMap<K, V>,
    order: VecDeque<K>,
}

impl<K: std::cmp::Eq + std::hash::Hash + Clone, V> LRUCache<K, V> {}
fn main() {}
