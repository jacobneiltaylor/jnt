#[macro_export]
macro_rules! opaque_err {
    ($msg:literal) => {
        Box::new($crate::errors::OpaqueError::from_str($msg))
    };
}

pub use opaque_err;

#[macro_export]
macro_rules! err_type {
    ($typ:ident, $fields:tt) => {
        #[derive(Debug, Clone)]
        pub struct $typ $fields

        impl std::error::Error for $typ {}
    };
}

pub use err_type;

#[macro_export]
macro_rules! string_err {
    ($typ:ident, $field:ident, $tpl:literal) => {
        $crate::macros::errors::err_type!($typ, { $field: String });

        impl std::fmt::Display for $typ {
            fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, $tpl, self.$field)
            }
        }

        impl $typ {
            pub fn from_str($field: &str) -> Self {
                $typ { $field: $field.to_string() }
            }
        }
    };
}

pub use string_err;

#[cfg(test)]
mod tests {
    use crate::macros::errors::{string_err, opaque_err};
    string_err!(TestError, message, "foo: {}");
    
    #[test]
    fn test_opaque_error() {
        let err = opaque_err!("foo");
        assert_eq!(err.to_string(), "foo");
    }

    #[test]
    fn test_string_err() {
        let err = TestError::from_str("bar");
        assert_eq!(err.to_string(), "foo: bar");
    }
}
