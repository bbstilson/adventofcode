use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

pub struct FreqMap<K: Hash + PartialEq + Eq>(HashMap<K, u64>);

impl<K: Hash + PartialEq + Eq> FromIterator<K> for FreqMap<K> {
    fn from_iter<T: IntoIterator<Item = K>>(iter: T) -> Self {
        let mut map = HashMap::new();
        for key in iter {
            map.entry(key).and_modify(|v| *v += 1).or_insert(1);
        }
        Self(map)
    }
}

impl<K: Hash + PartialEq + Eq + Copy> FreqMap<K> {
    pub fn n_most_common(&self, n: usize) -> Vec<K> {
        self.sorted().take(n).collect()
    }

    pub fn n_least_common(&self, n: usize) -> Vec<K> {
        self.sorted().rev().take(n).collect()
    }

    fn sorted(&self) -> impl DoubleEndedIterator<Item = K> + use<'_, K> {
        self.0
            .iter()
            .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
            .map(|(k, _)| k.clone())
    }
}
