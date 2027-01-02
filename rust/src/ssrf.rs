//! Shared SSRF policy for the service process.
//!
//! Private / internal destinations are blocked by default. The only private
//! destinations that may be reached are the ones named in the
//! `OBSCURA_SSRF_ALLOWLIST` environment variable (comma-separated IPv4/IPv6
//! addresses, CIDR blocks or host names). Cloud metadata addresses stay blocked
//! even when listed. The engine process, the L1 HTTP client and the `/render`
//! entry point all consult this same policy.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::sync::{Mutex, OnceLock};

use url::Url;

pub const ALLOWLIST_ENV: &str = "OBSCURA_SSRF_ALLOWLIST";
pub const ALLOW_PRIVATE_ENV: &str = "OBSCURA_ALLOW_PRIVATE_NETWORK";

const METADATA_V4: [Ipv4Addr; 5] = [
    Ipv4Addr::new(169, 254, 169, 254),
    Ipv4Addr::new(169, 254, 170, 2),
    Ipv4Addr::new(100, 100, 100, 200),
    Ipv4Addr::new(192, 0, 0, 192),
    Ipv4Addr::new(168, 63, 129, 16),
];

#[derive(Clone, Debug)]
pub struct Blocked(String);

impl Blocked {
    fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }
}

impl fmt::Display for Blocked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Ip(IpAddr),
    Cidr { net: IpAddr, prefix: u8 },
    Host(String),
}

#[derive(Clone, Debug, Default)]
pub struct Policy {
    entries: Vec<Entry>,
}

impl Policy {
    pub fn parse(spec: &str) -> Self {
        let mut entries = Vec::new();
        for raw in spec.split(',') {
            let entry = raw.trim();
            if entry.is_empty() {
                continue;
            }
            if let Some((net, prefix)) = parse_cidr(entry) {
                entries.push(Entry::Cidr { net, prefix });
            } else if let Ok(ip) = entry.parse::<IpAddr>() {
                entries.push(Entry::Ip(unmapped(ip)));
            } else {
                entries.push(Entry::Host(normalize_host(entry)));
            }
        }
        Self { entries }
    }

    pub fn from_env() -> Self {
        let spec = std::env::var(ALLOWLIST_ENV).unwrap_or_default();
        Self::parse(&spec)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn allows_host(&self, host: &str) -> bool {
        let host = normalize_host(host);
        if host.is_empty() {
            return false;
        }
        self.entries
            .iter()
            .any(|entry| matches!(entry, Entry::Host(listed) if listed == &host))
    }

    pub fn allows_ip(&self, ip: IpAddr) -> bool {
        if is_metadata_ip(ip) {
            return false;
        }
        let ip = unmapped(ip);
        self.entries.iter().any(|entry| match entry {
            Entry::Ip(listed) => *listed == ip,
            Entry::Cidr { net, prefix } => cidr_contains(*net, *prefix, ip),
            Entry::Host(host) => host_entry_ips(host).iter().any(|resolved| *resolved == ip),
        })
    }

    pub fn check_ip(&self, ip: IpAddr) -> Result<(), Blocked> {
        if is_metadata_ip(ip) {
            return Err(Blocked::new(format!("{ip} is a cloud metadata address")));
        }
        if !is_forbidden_ip(ip) || self.allows_ip(ip) {
            return Ok(());
        }
        Err(Blocked::new(format!(
            "{ip} is a private or internal address (not listed in {ALLOWLIST_ENV})"
        )))
    }

    pub fn check_url(&self, url: &Url) -> Result<(), Blocked> {
        let (host, port) = url_parts(url)?;
        if let Ok(ip) = host.parse::<IpAddr>() {
            return self.check_ip(ip);
        }
        if self.allows_host(&host) {
            return Ok(());
        }
        if is_local_hostname(&host) {
            return Err(Blocked::new(format!(
                "local host name {host} (not listed in {ALLOWLIST_ENV})"
            )));
        }
        let ips = resolve_host(&host, port)?;
        for ip in ips {
            self.check_ip(ip)?;
        }
        Ok(())
    }

    pub async fn check_url_async(&self, url: &Url) -> Result<(), Blocked> {
        let (host, port) = url_parts(url)?;
        if let Ok(ip) = host.parse::<IpAddr>() {
            return self.check_ip(ip);
        }
        if self.allows_host(&host) {
            return Ok(());
        }
        if is_local_hostname(&host) {
            return Err(Blocked::new(format!(
                "local host name {host} (not listed in {ALLOWLIST_ENV})"
            )));
        }
        let mut addrs = tokio::net::lookup_host((host.as_str(), port))
            .await
            .map_err(|error| Blocked::new(format!("DNS resolution failed for {host}: {error}")))?;
        let mut resolved = false;
        for addr in addrs.by_ref() {
            resolved = true;
            self.check_ip(addr.ip())?;
        }
        if !resolved {
            return Err(Blocked::new(format!(
                "DNS resolution for {host} returned no addresses"
            )));
        }
        Ok(())
    }
}

/// True when the service process was explicitly told to lift the SSRF guard for
/// all private destinations. Off by default so the engine runs with its guard
/// enabled and only the `OBSCURA_SSRF_ALLOWLIST` destinations go through.
pub fn process_allows_private_network() -> bool {
    std::env::var(ALLOW_PRIVATE_ENV).ok().is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        )
    })
}

pub fn check_url(url: &Url) -> Result<(), Blocked> {
    Policy::from_env().check_url(url)
}

pub async fn check_url_async(url: &Url) -> Result<(), Blocked> {
    Policy::from_env().check_url_async(url).await
}

fn url_parts(url: &Url) -> Result<(String, u16), Blocked> {
    match url.scheme() {
        "http" | "https" => {}
        other => return Err(Blocked::new(format!("scheme {other:?} is not allowed"))),
    }
    let Some(host) = url.host_str() else {
        return Err(Blocked::new("url has no host"));
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let port = url
        .port_or_known_default()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    Ok((host.to_string(), port))
}

fn normalize_host(host: &str) -> String {
    host.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .trim_end_matches('.')
        .to_ascii_lowercase()
}

fn is_local_hostname(host: &str) -> bool {
    let host = normalize_host(host);
    host == "localhost" || host.ends_with(".localhost")
}

fn parse_cidr(entry: &str) -> Option<(IpAddr, u8)> {
    let (addr, prefix) = entry.split_once('/')?;
    let addr: IpAddr = addr.trim().parse().ok()?;
    let prefix: u8 = prefix.trim().parse().ok()?;
    let max = match addr {
        IpAddr::V4(_) => 32,
        IpAddr::V6(_) => 128,
    };
    (prefix <= max).then_some((unmapped(addr), prefix))
}

fn cidr_contains(net: IpAddr, prefix: u8, ip: IpAddr) -> bool {
    match (net, ip) {
        (IpAddr::V4(net), IpAddr::V4(ip)) => {
            let mask = if prefix == 0 {
                0
            } else {
                u32::MAX << (32 - prefix)
            };
            (u32::from(net) & mask) == (u32::from(ip) & mask)
        }
        (IpAddr::V6(net), IpAddr::V6(ip)) => {
            let mask = if prefix == 0 {
                0
            } else {
                u128::MAX << (128 - prefix)
            };
            (u128::from(net) & mask) == (u128::from(ip) & mask)
        }
        _ => false,
    }
}

fn host_entry_ips(entry: &str) -> Vec<IpAddr> {
    static CACHE: OnceLock<Mutex<Vec<(String, Vec<IpAddr>)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(cache) = cache.lock() {
        if let Some((_, ips)) = cache.iter().find(|(name, _)| name == entry) {
            return ips.clone();
        }
    }
    let ips: Vec<IpAddr> = (entry, 0u16)
        .to_socket_addrs()
        .map(|addrs| addrs.map(|addr| unmapped(addr.ip())).collect())
        .unwrap_or_default();
    if let Ok(mut cache) = cache.lock() {
        if cache.len() >= 64 {
            cache.clear();
        }
        cache.push((entry.to_string(), ips.clone()));
    }
    ips
}

fn resolve_host(host: &str, port: u16) -> Result<Vec<IpAddr>, Blocked> {
    let addrs = (host, port)
        .to_socket_addrs()
        .map_err(|error| Blocked::new(format!("DNS resolution failed for {host}: {error}")))?;
    let ips: Vec<IpAddr> = addrs.map(|addr| unmapped(addr.ip())).collect();
    if ips.is_empty() {
        return Err(Blocked::new(format!(
            "DNS resolution for {host} returned no addresses"
        )));
    }
    Ok(ips)
}

/// v4 address embedded in an IPv4-mapped, NAT64, 6to4 or Teredo IPv6 address.
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let seg = ip.segments();
    if seg[..6] == [0, 0, 0, 0, 0, 0xffff] || seg[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        let high = (seg[6] as u32) << 16 | seg[7] as u32;
        return Some(Ipv4Addr::from(high));
    }
    if seg[0] == 0x2002 {
        let high = (seg[1] as u32) << 16 | seg[2] as u32;
        return Some(Ipv4Addr::from(high));
    }
    None
}

fn unmapped(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => embedded_v4(v6).map(IpAddr::V4).unwrap_or(IpAddr::V6(v6)),
        other => other,
    }
}

pub fn is_metadata_ip(ip: IpAddr) -> bool {
    match unmapped(ip) {
        IpAddr::V4(v4) => METADATA_V4.contains(&v4),
        IpAddr::V6(v6) => v6 == Ipv6Addr::new(0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254),
    }
}

/// Default deny-set: loopback, RFC1918, link-local, CGNAT, multicast, document
/// and benchmark ranges, unspecified/broadcast, IPv6 ULA/link-local/etc.
pub fn is_forbidden_ip(ip: IpAddr) -> bool {
    if is_metadata_ip(ip) {
        return true;
    }
    match unmapped(ip) {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_unspecified()
                || v4.is_multicast()
                || octets[0] == 0
                || (octets[0] == 100 && (octets[1] & 0xc0) == 64)
                || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
                || (octets[0] == 192 && octets[1] == 88 && octets[2] == 99)
                || (octets[0] == 198 && (octets[1] & 0xfe) == 18)
                || octets[0] >= 240
        }
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || v6.is_unique_local()
                || v6.is_unicast_link_local()
                || (seg[0] & 0xffc0) == 0xfec0
                || (seg[0] == 0x2001 && seg[1] == 0x0db8)
                || (seg[0] == 0x2001 && seg[1] == 0x0000)
                || (seg[0] == 0x0100 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0)
                || (seg[0] == 0xfd00 && seg[1] == 0x0ec2)
        }
    }
}

#[cfg(test)]
pub(crate) static ENV_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    fn url(text: &str) -> Url {
        Url::parse(text).unwrap()
    }

    #[test]
    fn default_policy_blocks_private_and_local_destinations() {
        let policy = Policy::default();
        assert!(policy
            .check_url(&url("http://127.0.0.1:8793/health"))
            .is_err());
        assert!(policy.check_url(&url("http://10.1.2.3/")).is_err());
        assert!(policy.check_url(&url("http://192.168.1.1/")).is_err());
        assert!(policy.check_url(&url("http://[::1]:8793/")).is_err());
        assert!(policy.check_url(&url("http://localhost:8793/")).is_err());
        assert!(policy
            .check_url(&url("http://169.254.169.254/latest/meta-data/"))
            .is_err());
        assert!(policy.check_url(&url("file:///etc/passwd")).is_err());
        assert!(policy.check_url(&url("http://1.1.1.1/")).is_ok());
        assert!(policy.check_url(&url("https://example.com/")).is_ok());
    }

    #[test]
    fn allowlist_entries_let_only_the_listed_destinations_through() {
        let policy = Policy::parse("127.0.0.1,10.99.0.0/16,::1,localhost");
        assert!(policy
            .check_url(&url("http://127.0.0.1:8793/health"))
            .is_ok());
        assert!(policy.check_url(&url("http://10.99.42.7/")).is_ok());
        assert!(policy.check_url(&url("http://[::1]:8793/")).is_ok());
        assert!(policy.check_url(&url("http://localhost:8793/")).is_ok());
        assert!(policy.check_url(&url("http://127.0.0.2/")).is_err());
        assert!(policy.check_url(&url("http://10.98.0.1/")).is_err());
        assert!(policy.check_url(&url("http://192.168.1.1/")).is_err());
        assert!(policy
            .check_url(&url("http://169.254.169.254/latest/meta-data/"))
            .is_err());
        assert!(policy.check_url(&url("http://[fd00::1]/")).is_err());
    }

    #[test]
    fn metadata_address_is_blocked_even_when_listed() {
        let policy =
            Policy::parse("169.254.169.254,169.254.169.0/24,169.254.0.0/16,::ffff:169.254.169.254");
        assert!(policy
            .check_url(&url("http://169.254.169.254/latest/meta-data/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://[::ffff:169.254.169.254]/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://169.254.170.2/v2/credentials"))
            .is_err());
        assert!(policy
            .check_url(&url("http://100.100.100.200/latest/meta-data/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://[fd00:ec2::254]/latest/meta-data/"))
            .is_err());
    }

    #[test]
    fn wildcard_and_ipv6_entries_keep_metadata_blocked() {
        let policy = Policy::parse("0.0.0.0/0,::/0,fd00:ec2::254,168.63.129.16");
        assert!(policy
            .check_url(&url("http://169.254.169.254/latest/meta-data/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://168.63.129.16/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://[fd00:ec2::254]/latest/meta-data/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://[::ffff:169.254.169.254]/"))
            .is_err());
        assert!(policy.check_url(&url("http://1.1.1.1/")).is_ok());
    }

    #[test]
    fn mapped_and_hostname_entries_cover_what_they_resolve_to() {
        let policy = Policy::parse("10.99.0.0/16,localhost");
        assert!(policy.check_url(&url("http://[::ffff:10.99.3.4]/")).is_ok());
        assert!(policy
            .check_url(&url("http://[::ffff:10.98.3.4]/"))
            .is_err());
        assert!(policy
            .check_url(&url("http://sub.localhost:8793/"))
            .is_err());
        assert!(policy.check_url(&url("http://LOCALHOST./")).is_ok());
        assert!(policy.allows_ip("127.0.0.1".parse().unwrap()));
        assert!(!policy.allows_ip("10.0.0.1".parse().unwrap()));
    }

    #[test]
    fn env_allowlist_applies_to_the_shared_policy() {
        let _guard = ENV_LOCK.lock().unwrap();
        let previous = std::env::var(ALLOWLIST_ENV).ok();
        std::env::remove_var(ALLOWLIST_ENV);
        assert!(check_url(&url("http://127.0.0.1:8793/")).is_err());

        std::env::set_var(ALLOWLIST_ENV, "127.0.0.1");
        assert!(check_url(&url("http://127.0.0.1:8793/health")).is_ok());
        assert!(check_url(&url("http://10.1.2.3/")).is_err());
        assert!(check_url(&url("http://169.254.169.254/")).is_err());

        match previous {
            Some(value) => std::env::set_var(ALLOWLIST_ENV, value),
            None => std::env::remove_var(ALLOWLIST_ENV),
        }
    }

    #[test]
    fn azure_wireserver_and_reserved_ranges_stay_blocked_even_when_listed() {
        let policy = Policy::parse("168.63.129.16,168.63.129.0/24");
        assert!(policy.check_url(&url("http://168.63.129.16/")).is_err());
        assert!(is_metadata_ip("168.63.129.16".parse().unwrap()));
        assert!(is_forbidden_ip("168.63.129.16".parse().unwrap()));
        assert!(is_forbidden_ip("192.88.99.1".parse().unwrap()));
    }

    #[test]
    fn trailing_dot_localhost_and_dns_failure_fail_closed() {
        let policy = Policy::default();
        assert!(policy.check_url(&url("http://localhost./")).is_err());
        assert!(policy.check_url(&url("http://localhost.:8793/")).is_err());
        let error = policy
            .check_url(&url("http://ssrf-dns-fail.invalid/"))
            .unwrap_err();
        assert!(
            error.to_string().contains("DNS resolution failed"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn async_dns_failure_fails_closed() {
        let policy = Policy::default();
        assert!(policy
            .check_url_async(&url("http://localhost./"))
            .await
            .is_err());
        let error = policy
            .check_url_async(&url("http://ssrf-dns-fail.invalid/"))
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("DNS resolution failed"),
            "{error}"
        );
    }
}
