use std::env;

use crate::types::StdResult;

pub fn get_env_def(name: &str, def: &str) -> String {
    env::var(name).unwrap_or(def.into())
}

pub fn parse_env<T>(name: &str, parse_fn: impl Fn(&str)->StdResult<T>) -> StdResult<T> {
    match env::var(name) {
        Ok(s) => parse_fn(&s),
        Err(e) => Err(Box::new(e)),
    }
}

pub fn parse_env_def<T>(name: &str, parse_fn: impl Fn(&str)->StdResult<T>, def: T) -> T {
    match parse_env(name, parse_fn) {
        Ok(t) => t,
        Err(_) => def, 
    }
}

