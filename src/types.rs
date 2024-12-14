use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::error::Error;

pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type EmptyResult = StdResult<()>;
pub type BoolResult = StdResult<bool>;

pub type StaticHashMap<K, V> = Lazy<HashMap<K, V>>;
pub type StaticHashSet<T> = Lazy<HashSet<T>>;

pub type ConstHashMap<K, V> = phf::Map<K, V>;
pub type ConstHashSet<T> = phf::Set<T>;

pub type ConstOrderedHashMap<K, V> = phf::OrderedMap<K, V>;
pub type ConstOrderedHashSet<T> = phf::OrderedSet<T>;

#[cfg(unix)]
pub type UnixListener = std::os::unix::net::UnixListener;

#[cfg(not(unix))]
pub type UnixListener = ();

