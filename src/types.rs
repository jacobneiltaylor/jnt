use std::error::Error;
use once_cell::sync::Lazy;
use std::collections::HashSet;

pub type StdResult<T> = Result<T, Box<dyn Error>>;
pub type EmptyResult = StdResult<()>;
pub type LazyHashSet<T> = Lazy<HashSet<T>>;