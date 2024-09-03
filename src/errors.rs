use std::fmt;
use std::error::Error;

#[derive(Debug, Clone)]
pub struct OpaqueError {
    message: String
}

impl fmt::Display for OpaqueError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl OpaqueError {
    pub fn from_str(message: &str) -> Self {
        OpaqueError { message: message.to_string() }
    }
}

impl Error for OpaqueError {}