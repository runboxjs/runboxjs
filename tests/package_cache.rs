use runbox::runtime::npm::{PackageCache, PackageCacheEntry};
fn package(name: &str, cached_at: u64, size_bytes: usize) -> PackageCacheEntry {
    PackageCacheEntry {
        name: name.into(),
        version: "1".into(),
        integrity: String::new(),
        tarball_url: String::new(),
        dep_count: 0,
        cached_at,
        size_bytes,
    }
}
#[test]
fn cache_replacements_do_not_evict_or_overcount() {
    let mut c = PackageCache::new(2);
    c.record(package("a", 1, 10));
    c.record(package("a", 2, 7));
    assert_eq!(c.stats()["total_size"], 7);
    c.record(package("b", 3, 1));
    c.record(package("b", 4, 2));
    assert!(c.contains("a", "1"));
    assert_eq!(c.stats()["total_size"], 9);
    let mut c: PackageCache = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    c.record(package("c", 5, 3));
    assert!(!c.contains("a", "1"));
    assert_eq!(c.stats()["total_size"], 5);
    c.remove("b", "1");
    assert_eq!(c.stats()["total_size"], 3);
    c.clear();
    assert_eq!(c.stats()["entries"], 0);
    let mut disabled = PackageCache::new(0);
    disabled.record(package("x", 0, 1));
    assert_eq!(disabled.stats()["entries"], 0);
}
