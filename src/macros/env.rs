#[macro_export]
macro_rules! env {
    ($fn_name:ident, $var:literal, $def:literal) => {
        fn $fn_name() -> String {
            $crate::env::get_env_def($var, $def)
        }
    };

    ($fn_name:ident, $var:literal, $typ:ty, $def:literal, $parser:expr) => {
        fn $fn_name() -> $typ {
            $crate::env::parse_env_def($var, $parser, $def)
        }
    };
}

pub use env;

#[cfg(test)]
mod tests {
    use phf::phf_set;

    use crate::macros::parse::bool_parser;
    use crate::extensions::contains::ConstHashSetExt;

    const TRUTHY: ConstHashSetExt<&str> = ConstHashSetExt::<&str>(phf_set!("yes", "on", "enabled",));

    bool_parser!(bool_parser, TRUTHY);

    env!(get_my_envvar, "MY_STR", "default");
    env!(get_my_bool_envvar, "MY_BOOL", bool, false, bool_parser);

    #[test]
    fn test_env_macro() {
        assert_eq!(get_my_envvar(), "default".to_string());
        assert!(!get_my_bool_envvar())
    }
}
