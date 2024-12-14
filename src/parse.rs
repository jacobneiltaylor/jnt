use crate::types::StdResult;
use contains::Container;
use num_traits::Num;
use std::{error::Error, net};

pub fn parse_int<T: Num>(token: &str, radix: u32) -> StdResult<T>
where
    <T as Num>::FromStrRadixErr: Error,
    <T as Num>::FromStrRadixErr: 'static,
{
    Ok(<T as Num>::from_str_radix(token, radix)?)
}

pub fn parse_bool(token: &str, truthy: impl Container<String>) -> bool {
    truthy.does_contain(&token.to_string())
}

pub fn parse_ip_address(token: &str) -> StdResult<net::IpAddr> {
    match token.parse::<net::IpAddr>() {
        Ok(address) => Ok(address),
        Err(_) => Err(Box::new(crate::errors::InvalidIpAddressError::from_str(
            token,
        ))),
    }
}

#[cfg(test)]
mod tests {
    use phf::phf_set;
    use std::error::Error;
    use crate::extensions::contains::ConstHashSetExt;

    use super::*;

    const TRUTHY: ConstHashSetExt<&str> = ConstHashSetExt::<&str>(phf_set!("yes", "on", "enabled",));

    fn test_parse_int_impl<T: Num + std::fmt::Debug>(eight: T, ten: T, sixteen: T)
    where
        <T as Num>::FromStrRadixErr: Error,
        <T as Num>::FromStrRadixErr: 'static,
    {
        assert_eq!(parse_int::<T>("10", 8).unwrap(), eight);
        assert_eq!(parse_int::<T>("10", 10).unwrap(), ten);
        assert_eq!(parse_int::<T>("10", 16).unwrap(), sixteen);

        assert!(parse_int::<T>("qwerty", 10).is_err())
    }

    macro_rules! test_parse_int_types {
        ($($t:ty),+) => { $( test_parse_int_impl::<$t>(8, 10, 16); )* }
    }

    #[test]
    fn test_parse_int() {
        test_parse_int_types!(u8, u16, u32, u64, i8, i16, i32, i64);
    }

    #[test]
    fn test_parse_bool() {
        assert!(parse_bool("yes", TRUTHY));
        assert!(parse_bool("on", TRUTHY));
        assert!(parse_bool("enabled", TRUTHY));

        assert!(!parse_bool("false", TRUTHY));
    }
}
