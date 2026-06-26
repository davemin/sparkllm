use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
    path::Path,
};

use serde::{Deserialize, Serialize};

use crate::errors::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExpertKey {
    pub layer_id: u32,
    pub expert_id: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExpertCacheStats {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub pinned: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpertRoutingSample {
    pub key: ExpertKey,
    pub tokens: u64,
}

#[derive(Debug, Clone)]
pub struct ExpertCache {
    capacity: usize,
    pinned: HashSet<ExpertKey>,
    entries: HashMap<ExpertKey, u64>,
    order: VecDeque<ExpertKey>,
    stats: ExpertCacheStats,
}

impl ExpertCache {
    pub fn new(capacity: usize, pinned: HashSet<ExpertKey>) -> Self {
        Self {
            capacity,
            stats: ExpertCacheStats {
                pinned: pinned.len(),
                ..ExpertCacheStats::default()
            },
            pinned,
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    pub fn insert(&mut self, key: ExpertKey, bytes: u64) {
        if self.entries.contains_key(&key) {
            self.entries.insert(key, bytes);
            self.touch(key);
            return;
        }
        self.entries.insert(key, bytes);
        self.order.push_back(key);
        self.evict_if_needed();
    }

    pub fn get(&mut self, key: &ExpertKey) -> Option<u64> {
        let value = self.entries.get(key).copied();
        if value.is_some() {
            self.stats.hits += 1;
            self.touch(*key);
        } else {
            self.stats.misses += 1;
        }
        value
    }

    pub fn prefetch(&mut self, key: ExpertKey) {
        self.insert(key, 0);
    }

    pub fn stats(&self) -> ExpertCacheStats {
        self.stats.clone()
    }

    pub fn save_routing_stats(&self, path: impl AsRef<Path>) -> Result<()> {
        let mut samples: Vec<_> = self
            .entries
            .keys()
            .map(|key| ExpertRoutingSample { key: *key, tokens: 0 })
            .collect();
        samples.sort_by_key(|sample| (sample.key.layer_id, sample.key.expert_id));
        fs::write(path, serde_json::to_vec_pretty(&samples)?)?;
        Ok(())
    }

    fn touch(&mut self, key: ExpertKey) {
        self.order.retain(|existing| *existing != key);
        self.order.push_back(key);
    }

    fn evict_if_needed(&mut self) {
        while self.entries.len() > self.capacity {
            let Some(candidate) = self.order.pop_front() else {
                return;
            };
            if self.pinned.contains(&candidate) {
                self.order.push_back(candidate);
                if self.order.iter().all(|key| self.pinned.contains(key)) {
                    return;
                }
                continue;
            }
            if self.entries.remove(&candidate).is_some() {
                self.stats.evictions += 1;
            }
        }
    }
}
