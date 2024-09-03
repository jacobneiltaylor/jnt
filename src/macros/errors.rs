#[macro_export]
macro_rules! opaque_err {
    ($msg:literal) => {
        Box::new($crate::errors::OpaqueError::from_str($msg))
    };
}

pub use opaque_err;
