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

#[macro_export]
macro_rules! bool_parser {
    ($truthy:ident) => {
        $crate::parse::get_bool_parser(&$truthy)
    };
}

#[cfg(test)]
mod tests {
    use crate::types::LazyHashSet;

    static TRUTHY: LazyHashSet<String> = crate::macros::lazy::string_hashset!(
        "yes", "on", "enabled"
    );

    env!(get_my_envvar, "MY_STR", "default");
    env!(get_my_bool_envvar, "MY_BOOL", bool, false, bool_parser!(TRUTHY));
    
    #[test]
    fn test_env_macro() {
        assert_eq!(get_my_envvar(), "default".to_string());
        assert!(!get_my_bool_envvar())
    }
}