use std::hash::Hash;

use contains::Container;
use crate::types;

pub struct StaticHashMapExt<'a, K, V>(pub &'a types::StaticHashMap<K, V>) where K: Hash + Eq;
pub struct StaticHashSetExt<'a, T>(pub &'a types::StaticHashSet<T>) where T: Hash + Eq;
pub struct ConstHashMapExt<K, V>(pub types::ConstHashMap<K, V>) where K: 'static, V: 'static;
pub struct ConstHashSetExt<T>(pub types::ConstHashSet<T>) where T: 'static;
pub struct ConstOrderedHashMapExt<K, V>(pub types::ConstOrderedHashMap<K, V>) where K: 'static, V: 'static;
pub struct ConstOrderedHashSetExt<T>(pub types::ConstOrderedHashSet<T>) where T: 'static;

impl<'a, T> Container<T> for StaticHashSetExt<'a, T>  where T: Hash + Eq {
    fn does_contain(&self, item: &T) -> bool {
        self.0.contains(item)
    }
}

impl<'a, K, V> Container<K> for StaticHashMapExt<'a, K, V>  where K: Hash + Eq {
    fn does_contain(&self, item: &K) -> bool {
        self.0.contains_key(item)
    }
}

impl Container<String> for ConstHashSetExt<&'static str> {
    fn does_contain(&self, item: &String) -> bool {
        self.0.contains(&item)
    }
}

impl<T> Container<String> for ConstHashMapExt<&'static str, T> {
    fn does_contain(&self, item: &String) -> bool {
        self.0.contains_key(&item)
    }
}

impl Container<String> for ConstOrderedHashSetExt<&'static str> {
    fn does_contain(&self, item: &String) -> bool {
        self.0.contains(&item)
    }
}

impl<T> Container<String> for ConstOrderedHashMapExt<&'static str, T> {
    fn does_contain(&self, item: &String) -> bool {
        self.0.contains_key(&item)
    }
}

#[cfg(test)]
mod tests {
    use contains::Container;
    use phf::{phf_map, phf_set, phf_ordered_map, phf_ordered_set};
    use crate::{lazy_string_hashset, lazyify, types};
    use crate::extensions::contains;

    static TEST_LAZY_SET: types::StaticHashSet<String> = lazy_string_hashset!("foo", "bar", "baz");

    static TEST_LAZY_MAP: types::StaticHashMap<String, u32> = lazyify!({
        let mut map = std::collections::HashMap::new();
        map.insert("foo".to_string(), 1);
        map.insert("bar".to_string(), 2);
        map.insert("baz".to_string(), 3);
        map
    });

    const TEST_PHF_MAP: types::ConstHashMap<&str, u32> = phf_map! {
        "foo" => 1,
        "bar" => 1,
        "baz" => 1,
    };

    const TEST_PHF_SET: types::ConstHashSet<&str> = phf_set!("foo", "bar", "baz");

    const TEST_PHF_ORDERED_MAP: types::ConstOrderedHashMap<&str, u32> = phf_ordered_map! {
        "foo" => 1,
        "bar" => 1,
        "baz" => 1,
    };

    const TEST_PHF_ORDERED_SET: types::ConstOrderedHashSet<&str> = phf_ordered_set!("foo", "bar", "baz");

    type StringContainer = Box<dyn Container<String>>;

    fn check_container(container: StringContainer) {
        assert!(container.does_contain(&"foo".to_string()));
        assert!(container.does_contain(&"bar".to_string()));
        assert!(container.does_contain(&"baz".to_string()));
        assert!(!container.does_contain(&"bin".to_string()));
    }

    #[test]
    fn test_static_hash_map_contains() {
        let ext: StringContainer = Box::new(contains::StaticHashMapExt(&TEST_LAZY_MAP));
        check_container(ext);
    }

    #[test]
    fn test_static_hash_set_contains() {
        let ext: StringContainer = Box::new(contains::StaticHashSetExt(&TEST_LAZY_SET));
        check_container(ext);
    }


    #[test]
    fn test_const_hash_map_contains() {
        let ext: StringContainer = Box::new(contains::ConstHashMapExt(TEST_PHF_MAP));
        check_container(ext);
    }

    #[test]
    fn test_const_hash_set_contains() {
        let ext: StringContainer = Box::new(contains::ConstHashSetExt(TEST_PHF_SET));
        check_container(ext);
    }

    #[test]
    fn test_const_ordered_hash_map_contains() {
        let ext: StringContainer = Box::new(contains::ConstOrderedHashMapExt(TEST_PHF_ORDERED_MAP));
        check_container(ext);
    }

    #[test]
    fn test_const_ordered_hash_set_contains() {
        let ext: StringContainer = Box::new(contains::ConstOrderedHashSetExt(TEST_PHF_ORDERED_SET));
        check_container(ext);
    }
}
