use std::net;
use url::Url;

use crate::types;

use anyhow::Context;

pub fn open(address: net::IpAddr, port: u16) -> types::StdResult<net::TcpListener> {
    let sock_addr = net::SocketAddr::new(address, port);
    return Ok(net::TcpListener::bind(sock_addr)?)
}

pub fn from_url(url: Url) -> types::StdResult<net::TcpListener> {
    let host = url.host().context("domain must be present")?;
    let port = url.port().context("port must be present")?;

    match host {
        url::Host::Ipv6(address) => Ok(open(net::IpAddr::V6(address), port)?),
        url::Host::Ipv4(address) => Ok(open(net::IpAddr::V4(address), port)?),
        url::Host::Domain(domain) => {
            // IPv4 values may be interpreted as Domains
            let address = domain.parse::<net::IpAddr>()?;
            Ok(open(address, port)?)
        }
    }
}
