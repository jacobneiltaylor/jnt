#[macro_export]
macro_rules! lazy_string_hashset {
    ($($item:literal),+) => {
        once_cell::sync::Lazy::new(|| {
            let mut set = std::collections::HashSet::new();
            $(set.insert($item.to_string());)*
            set
        })
    };
}

pub use lazy_string_hashset as string_hashset;
