pub mod errors;
pub mod tcp;
pub mod unix;

use crate::types;
use std::net;

use url::Url;

pub enum Listener {
    Unix(types::UnixListener),
    Tcp(net::TcpListener),
}

const TCP_SCHEME: &str = "tcp";
const UNIX_SCHEME: &str = "unix";

impl Listener {
    pub fn from_url(url: Url) -> types::StdResult<Self> {
        match url.scheme() {
            TCP_SCHEME => Ok(Listener::Tcp(tcp::from_url(url)?)),
            UNIX_SCHEME => Ok(Listener::Unix(unix::from_url(url)?)),
            scheme => Err(Box::new(errors::UnknownUrlSchemeError::from_str(scheme))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{env, fs};

    use super::*;

    fn get_url(url: &str) -> url::Url {
        url::Url::parse(url).unwrap()
    }

    #[test]
    fn test_tcp_url() {
        let url = get_url("tcp://127.0.0.1:15000");
        let listener = Listener::from_url(url).unwrap();

        match listener {
            Listener::Tcp(socket) => {
                let addr = socket.local_addr().unwrap();
                assert_eq!(addr.ip(), net::IpAddr::V4(net::Ipv4Addr::new(127, 0, 0, 1)));
                assert_eq!(addr.port(), 15000);
            }
            _ => panic!("should be tcp"),
        }
    }

    #[test]
    fn test_unix_url() {
        let dir = env::temp_dir();
        let path = dir.join("example.sock");

        if path.exists() {
            let _ = fs::remove_file(&path);
        }

        let url = get_url(&format!("unix:{}", path.display()));

        let listener = Listener::from_url(url).unwrap();

        match listener {
            Listener::Unix(socket) => {
                let addr = socket.local_addr().unwrap();
                assert_eq!(addr.as_pathname().unwrap(), path);
            }
            _ => panic!("should be unix"),
        }
    }

    #[test]
    fn test_unknown_url() {
        let url = get_url("unsupported://kwijibo:743");
        let err = Listener::from_url(url).err().unwrap();
        assert_eq!(err.to_string(), "unknown listener scheme: unsupported");
    }

    #[test]
    fn test_invalid_domain() {
        let url = get_url("tcp://kwijibo:743");
        let err = Listener::from_url(url).err().unwrap();
        assert_eq!(err.to_string(), "invalid IP address: kwijibo");
    }
}
