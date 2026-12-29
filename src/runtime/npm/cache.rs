use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ── Persistent Cache Tracking ────────────────────────────────────────────────

/// Persistent cache entry for tracking installed packages.
/// Designed for IndexedDB serialization in WASM environments.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageCacheEntry {
    pub name: String,
    pub version: String,
    pub integrity: String,
    pub tarball_url: String,
    pub cached_at: u64,
    pub size_bytes: usize,
    pub dep_count: usize,
}

/// Package cache manager for persistent caching across sessions.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(from = "SavedCache")]
pub struct PackageCache {
    #[serde(skip)]
    by_age: std::collections::BTreeSet<(u64, String)>,
    entries: HashMap<String, PackageCacheEntry>,
    max_entries: usize,
    total_size: usize,
}

// Rebuild derived state, including totals from older versions that counted replacements twice.
#[derive(Deserialize)]
struct SavedCache {
    entries: HashMap<String, PackageCacheEntry>,
    max_entries: usize,
}

impl From<SavedCache> for PackageCache {
    fn from(saved: SavedCache) -> Self {
        let mut cache = Self::new(saved.max_entries);
        for entry in saved.entries.into_values() {
            cache.record(entry);
        }
        cache
    }
}

impl PackageCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_entries,
            total_size: 0,
            by_age: Default::default(),
        }
    }

    /// Check if a package@version is in cache.
    pub fn contains(&self, name: &str, version: &str) -> bool {
        self.entries.contains_key(&cache_key(name, version))
    }

    /// Record a cached package.
    pub fn record(&mut self, entry: PackageCacheEntry) {
        if self.max_entries == 0 {
            return;
        }
        let key = cache_key(&entry.name, &entry.version);
        if let Some(old) = self.entries.get_mut(&key) {
            let Some(total) = (self.total_size - old.size_bytes).checked_add(entry.size_bytes)
            else {
                return;
            };
            if old.cached_at != entry.cached_at {
                self.by_age.remove(&(old.cached_at, key.clone()));
                self.by_age.insert((entry.cached_at, key));
            }
            *old = entry;
            self.total_size = total;
            return;
        }

        let mut total = self.total_size;
        if self.entries.len() >= self.max_entries
            && let Some((_, oldest)) = self.by_age.first()
            && let Some(old) = self.entries.get(oldest)
        {
            total -= old.size_bytes;
        }
        let Some(total) = total.checked_add(entry.size_bytes) else {
            return;
        };
        if self.entries.len() >= self.max_entries
            && let Some((_, oldest)) = self.by_age.pop_first()
        {
            self.entries.remove(&oldest);
        }
        self.total_size = total;
        self.by_age.insert((entry.cached_at, key.clone()));
        self.entries.insert(key, entry);
    }

    /// Get a cached entry.
    pub fn get(&self, name: &str, version: &str) -> Option<&PackageCacheEntry> {
        self.entries.get(&cache_key(name, version))
    }

    /// Remove a cached entry.
    pub fn remove(&mut self, name: &str, version: &str) {
        let key = cache_key(name, version);
        if let Some(entry) = self.entries.remove(&key) {
            self.by_age.remove(&(entry.cached_at, key));
            self.total_size -= entry.size_bytes;
        }
    }

    /// Get cache statistics.
    pub fn stats(&self) -> serde_json::Value {
        serde_json::json!({
            "entries": self.entries.len(),
            "max_entries": self.max_entries,
            "total_size": self.total_size,
        })
    }

    /// Clear all cached entries.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.by_age.clear();
        self.total_size = 0;
    }

    /// Export cache for IndexedDB persistence.
    pub fn export_json(&self) -> String {
        serde_json::to_string(&self.entries).unwrap_or_default()
    }
}

fn cache_key(name: &str, version: &str) -> String {
    format!("{name}@{version}")
}
