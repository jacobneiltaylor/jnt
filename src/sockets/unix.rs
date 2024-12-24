use crate::macros::errors;
use crate::types;
use std::fs;
use std::path::Path;

use url::Url;

#[cfg(unix)]
use std::os::unix::net;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

#[cfg(unix)]
pub fn open<T: AsRef<Path>>(path: T) -> types::StdResult<types::UnixListener> {
    let sock_addr = net::SocketAddr::from_pathname(path)?;
    Ok(net::UnixListener::bind_addr(&sock_addr)?)
}

#[cfg(unix)]
pub fn set_mode(listener: types::UnixListener, mode: u32) -> types::EmptyResult {
    let address = listener.local_addr()?;

    match address.as_pathname() {
        Some(path) => Ok(fs::set_permissions(path, PermissionsExt::from_mode(mode))?),
        None => Err(errors::opaque_err!("socket pathname invalid")),
    }
}

#[cfg(unix)]
pub fn from_url(url: Url) -> types::StdResult<types::UnixListener> {
    let path = Path::new(url.path());

    if path.exists() {
        fs::remove_file(path)?;
    }

    let socket = open(path)?;
    fs::set_permissions(path, fs::Permissions::from_mode(0o666))?; // TODO: make this configurable
    
    Ok(socket)
}

#[cfg(not(unix))]
pub fn open<T: AsRef<Path>>(path: T) -> types::StdResult<types::UnixListener> {
    Err(errors::opaque_err!("not supported on non-unix platforms"))
}

#[cfg(not(unix))]
pub fn set_mode(listener: types::UnixListener, mode: u32) -> types::EmptyResult {
    Err(errors::opaque_err!("not supported on non-unix platforms"))
}

#[cfg(not(unix))]
pub fn from_url(url: Url) -> types::StdResult<types::UnixListener> {
    Err(errors::opaque_err!("not supported on non-unix platforms"))
}