//! Finds out which address a visitor comes from.

use std::net::{IpAddr, Ipv6Addr};

use axum::http::HeaderMap;
use hmac::{Hmac, KeyInit, Mac};
use secrecy::{ExposeSecret, SecretString};
use sha2::Sha256;
use time::OffsetDateTime;

/// `<address> <unix seconds> <HMAC-SHA256 of the first two, hexadecimal>`, added by the web server.
pub const HEADER: &str = "x-client-address";
const MAX_AGE_SECONDS: u64 = 60;
/// One home usually gets a whole /64 of IPv6 addresses.
const IPV6_NETWORK: u128 = !0 << 64;

/// Reads the address that our web server vouches for.
#[derive(Clone, Debug)]
pub struct ClientAddresses {
    secret: SecretString,
}

impl ClientAddresses {
    /// `secret` is the one that the web server signs with.
    #[must_use]
    pub fn new(secret: SecretString) -> Self {
        Self { secret }
    }

    /// The visitor's address: the signed one, or else that of the connection. IPv6 addresses are
    /// cut to their network.
    #[must_use]
    pub fn resolve(&self, headers: &HeaderMap, peer: IpAddr, now: OffsetDateTime) -> IpAddr {
        let header = headers.get(HEADER).and_then(|value| value.to_str().ok());
        network_of(
            header
                .and_then(|value| self.verify(value, now))
                .unwrap_or(peer),
        )
    }

    fn verify(&self, header: &str, now: OffsetDateTime) -> Option<IpAddr> {
        let (signed, signature) = header.rsplit_once(' ')?;
        let (address, seconds) = signed.split_once(' ')?;
        let mut mac =
            Hmac::<Sha256>::new_from_slice(self.secret.expose_secret().as_bytes()).ok()?;
        mac.update(signed.as_bytes());
        mac.verify_slice(&hex::decode(signature).ok()?).ok()?;
        let age = now.unix_timestamp().abs_diff(seconds.parse().ok()?);
        (age <= MAX_AGE_SECONDS).then(|| address.parse().ok())?
    }
}

fn network_of(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from_bits(v6.to_bits() & IPV6_NETWORK)),
        v4 @ IpAddr::V4(_) => v4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn header(address: &str, seconds: i64, secret: &str) -> HeaderMap {
        let signed = format!("{address} {seconds}");
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(signed.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());
        HeaderMap::from_iter([(
            HEADER.parse().unwrap(),
            format!("{signed} {signature}").parse().unwrap(),
        )])
    }

    fn resolve(headers: &HeaderMap) -> String {
        let now = OffsetDateTime::from_unix_timestamp(NOW).unwrap();
        ClientAddresses::new("right".into())
            .resolve(headers, "10.0.0.1".parse().unwrap(), now)
            .to_string()
    }

    #[test]
    fn a_signed_address_is_used_for_a_minute() {
        assert_eq!(
            resolve(&header("203.0.113.9", NOW - 60, "right")),
            "203.0.113.9"
        );
        assert_eq!(
            resolve(&header("203.0.113.9", NOW + 60, "right")),
            "203.0.113.9"
        );
        assert_eq!(
            resolve(&header("203.0.113.9", NOW - 61, "right")),
            "10.0.0.1"
        );
        assert_eq!(
            resolve(&header("203.0.113.9", NOW + 61, "right")),
            "10.0.0.1"
        );
    }

    #[test]
    fn anything_else_falls_back_to_the_connection() {
        assert_eq!(resolve(&HeaderMap::new()), "10.0.0.1");
        assert_eq!(resolve(&header("203.0.113.9", NOW, "wrong")), "10.0.0.1");
        for value in [
            "203.0.113.9",
            "203.0.113.9 1800000000",
            "203.0.113.9 1800000000 zz",
            " ",
        ] {
            let headers = HeaderMap::from_iter([(HEADER.parse().unwrap(), value.parse().unwrap())]);
            assert_eq!(resolve(&headers), "10.0.0.1", "{value}");
        }
    }

    #[test]
    fn neighbours_in_one_ipv6_network_count_as_one() {
        assert_eq!(
            resolve(&header("2001:db8:1:2:3:4:5:6", NOW, "right")),
            "2001:db8:1:2::"
        );
        assert_eq!(
            resolve(&header("::ffff:203.0.113.9", NOW, "right")),
            "203.0.113.9"
        );
    }
}
