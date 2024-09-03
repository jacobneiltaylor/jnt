use std::error::Error;
use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};

pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type EmptyResult = StdResult<()>;
pub type BoolResult = StdResult<bool>;

pub type StaticHashMap<K, V> = Lazy<HashMap<K, V>>;
pub type StaticHashSet<T> = Lazy<HashSet<T>>;

pub type ConstHashMap<K, V> = phf::Map<&'static K, &'static V>;
pub type ConstHashSet<T> = phf::Set<&'static T>;

#[cfg(unix)]
pub type UnixListener = std::os::unix::net::UnixListener;

#[cfg(not(unix))]
pub type UnixListener = ();

pub trait Container<T> {
    fn contains_item(self, item: T) -> bool;
}

impl Container<String> for ConstHashSet<str> {
    fn contains_item(self, item: String) -> bool {
        self.contains(&item)
    }
}
