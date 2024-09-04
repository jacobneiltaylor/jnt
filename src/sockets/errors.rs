use crate::{macros::errors::string_err, types::StdResult};

string_err!(UnknownUrlSchemeError, scheme, "unknown listener scheme: {}");
string_err!(MissingUrlFieldError, field, "url must have {} field set");

pub(crate) fn require_uri_option<T>(opt: Option<T>, field_name: &str) -> StdResult<T> {
    match opt {
        Some(t) => Ok(t),
        None => Err(Box::new(MissingUrlFieldError::from_str(field_name))),
    }
}
