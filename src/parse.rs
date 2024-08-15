use std::collections::HashSet;

use num_traits::Num;
use crate::types::StdResult;

pub fn parse_int<T: Num>(token: &str, radix: u32) -> StdResult<T> where <T as Num>::FromStrRadixErr: std::error::Error, <T as Num>::FromStrRadixErr: 'static {
    match <T as Num>::from_str_radix(token, radix) {
        Ok(i) => Ok(i),
        Err(e) => Err(Box::new(e)),
    }
}

pub fn parse_bool(token: &str, truthy: &HashSet<String>) -> bool {
    return truthy.contains(&token.to_string())
}

pub fn get_int_parser<T: Num>(radix: u32) -> impl Fn(&str)->StdResult<T> where <T as Num>::FromStrRadixErr: std::error::Error, <T as Num>::FromStrRadixErr: 'static {
    move |s: &str| -> StdResult<T> {
        parse_int(s, radix)
    }
}

pub fn get_bool_parser(truthy: &HashSet<String>) -> impl Fn(&str)->StdResult<bool> + '_ {
    move |s: &str| -> StdResult<bool> {
        Ok(parse_bool(s, &truthy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_truthy() -> HashSet<String> {
        let mut set = HashSet::new();

        set.insert("yes".to_string());
        set.insert("on".to_string());
        set.insert("enabled".to_string());

        set
    }

    fn test_parse_int_impl<T: Num + std::fmt::Debug>(eight: T, ten: T, sixteen: T) where <T as Num>::FromStrRadixErr: std::error::Error, <T as Num>::FromStrRadixErr: 'static {
        assert_eq!(parse_int::<T>("10", 8).unwrap(), eight);
        assert_eq!(parse_int::<T>("10", 10).unwrap(), ten);
        assert_eq!(parse_int::<T>("10", 16).unwrap(), sixteen);

        assert!(parse_int::<T>("qwerty", 10).is_err())
    }

    macro_rules! test_parse_int_types {
        ($($t:ty),+) => { $( test_parse_int_impl::<$t>(8, 10, 16); )* }
    }

    fn test_get_int_parser_impl<T: Num + std::fmt::Debug>(one: T, ten: T, hundred: T) where <T as Num>::FromStrRadixErr: std::error::Error, <T as Num>::FromStrRadixErr: 'static {
        let parse_int = get_int_parser::<T>(10);

        assert_eq!(parse_int("1").unwrap(), one);
        assert_eq!(parse_int("10").unwrap(), ten);
        assert_eq!(parse_int("100").unwrap(), hundred);

        assert!(parse_int("qwerty").is_err());
    }

    macro_rules! test_get_int_parser_types {
        ($($t:ty),+) => { $( test_get_int_parser_impl::<$t>(1, 10, 100); )* }
    }

    #[test]
    fn test_parse_int() {
        test_parse_int_types!(u8, u16, u32, u64, i8, i16, i32, i64);
    }

    #[test]
    fn test_parse_bool() {
        let truthy = get_truthy();

        assert!(parse_bool("yes", &truthy));
        assert!(parse_bool("on", &truthy));
        assert!(parse_bool("enabled", &truthy));

        assert!(!parse_bool("false", &truthy));
    }

    #[test]
    fn test_get_int_parser() {
        test_get_int_parser_types!(u8, u16, u32, u64, i8, i16, i32, i64);
    }

    #[test]
    fn test_get_bool_parser() {
        let truthy = get_truthy();

        let parser_one = get_bool_parser(&truthy);
        let parser_two = get_bool_parser(&truthy);

        assert!(parser_one("yes").unwrap());
        assert!(parser_two("on").unwrap());

        assert!(!parser_one("false").unwrap());
        assert!(!parser_two("no").unwrap());
    }
}