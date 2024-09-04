use crate::macros::errors::string_err;

string_err!(OpaqueError, message, "{}");
string_err!(InvalidIpAddressError, address, "invalid IPv4 address: {}");
