use std::net;
use url::Url;

use crate::types;
use crate::parse;

use super::errors;

pub fn open(address: net::IpAddr, port: u16) -> types::StdResult<net::TcpListener> {
    let sock_addr = net::SocketAddr::new(address, port);
    return Ok(net::TcpListener::bind(sock_addr)?)
}

pub fn from_url(url: Url) -> types::StdResult<net::TcpListener> {
    let host = errors::require_uri_option(url.host(), "host")?;
    let port = errors::require_uri_option(url.port(), "port")?;

    match host {
        url::Host::Ipv6(address) => Ok(open(net::IpAddr::V6(address), port)?),
        url::Host::Ipv4(address) => Ok(open(net::IpAddr::V4(address), port)?),
        url::Host::Domain(domain) => Ok(open(parse::parse_ip_address(domain)?, port)?),
    }
}
