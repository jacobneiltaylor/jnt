#[macro_export]
macro_rules! int_parser {
    ($name:ident, $radix:literal, $typ:ty) => {
        fn $name(value: &str) -> $crate::types::StdResult<$typ> {
            $crate::parse::parse_int::<$typ>(value, $radix)
        }
    };
}

#[macro_export]
macro_rules! bool_parser {
    ($name:ident, $truthy:tt) => {
        fn $name(value: &str) -> $crate::types::BoolResult {
            Ok($crate::parse::parse_bool(value, $truthy))
        }
    };
}

#[macro_export]
macro_rules! list_parser {
    ($name:ident, $split:literal) => {
        fn $name(value: &str) -> $crate::types::StdResult<Vec<&str>> {
            Ok(value.split($split).collect())
        }
    };
}

pub use bool_parser;
pub use int_parser;
pub use list_parser;

#[cfg(test)]
mod tests {
    use phf::phf_set;

    use crate::extensions::contains::ConstHashSetExt;

    const CONST_TRUTHY: ConstHashSetExt<&str> = ConstHashSetExt::<&str>(phf_set!("yes", "on", "enabled",));

    int_parser!(octal_u16, 8, u16);
    int_parser!(decimal_i32, 10, i32);
    int_parser!(hexadecimal_u64, 16, u64);

    bool_parser!(const_bool_parser, CONST_TRUTHY);

    list_parser!(comma_split, ",");

    #[test]
    fn test_int_parser_macro() {
        assert_eq!(octal_u16("10").unwrap(), 8);
        assert_eq!(decimal_i32("10").unwrap(), 10);
        assert_eq!(hexadecimal_u64("10").unwrap(), 16);
    }

    #[test]
    fn test_bool_parser_macro() {
        assert!(const_bool_parser("yes").unwrap());
        assert!(const_bool_parser("on").unwrap());
        assert!(const_bool_parser("enabled").unwrap());
    }

    #[test]
    fn test_list_parser_macro() {
        let lst = comma_split("foo,bar,baz").unwrap();

        assert!(lst.get(0).unwrap() == &"foo");
        assert!(lst.get(1).unwrap() == &"bar");
        assert!(lst.get(2).unwrap() == &"baz");
    }
}
