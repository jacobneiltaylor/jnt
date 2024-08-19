#[macro_export]
macro_rules! lazyify {
    ($blk:block) => {
        once_cell::sync::Lazy::new(|| $blk)
    };
}

#[macro_export]
macro_rules! lazy_string_hashset {
    ($($item:literal),+) => {
        lazyify!({
            let mut set = std::collections::HashSet::new();
            $(set.insert($item.to_string());)*
            set
        })
    };
}

pub use lazyify;
pub use lazy_string_hashset;

#[cfg(test)]
mod tests {
    use crate::types::StaticHashSet;

    static HASHSET: StaticHashSet<String> = lazy_string_hashset!(
        "hello", "world"
    );

    #[test]
    fn test_lazy_string_hashset() {
        assert!(HASHSET.contains("hello"));
        assert!(HASHSET.contains("world"));
        assert!(!HASHSET.contains("not"));
    }
}