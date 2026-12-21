use std::net::{IpAddr, Ipv4Addr, UdpSocket};

/// Netze für Container. Von anderen Geräten aus sind sie nicht erreichbar.
const CONTAINER_PREFIXES: [&str; 3] = ["docker", "br-", "veth"];
/// Netze für virtuelle Maschinen. Selten das Heimnetz, deshalb am Ende der Liste.
const VIRTUAL_PREFIXES: [&str; 4] = ["virbr", "vmnet", "vboxnet", "vethernet"];

/// Lokale IPv4-Adressen, die aussichtsreichste zuerst.
pub fn lan_addresses() -> Vec<Ipv4Addr> {
    let interfaces = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(ip) => Some((interface.name, ip)),
            IpAddr::V6(_) => None,
        })
        .collect();
    rank(interfaces, primary_address())
}

fn rank(interfaces: Vec<(String, Ipv4Addr)>, primary: Option<Ipv4Addr>) -> Vec<Ipv4Addr> {
    let mut found: Vec<(bool, bool, Ipv4Addr)> = interfaces
        .into_iter()
        .filter(|(_, ip)| is_local(*ip) && !ip.is_loopback())
        .filter_map(|(name, ip)| {
            let name = name.to_ascii_lowercase();
            let matches = |prefixes: &[&str]| prefixes.iter().any(|p| name.starts_with(p));
            let is_primary = Some(ip) == primary;
            (is_primary || !matches(&CONTAINER_PREFIXES))
                .then(|| (!is_primary, matches(&VIRTUAL_PREFIXES), ip))
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found.into_iter().map(|(_, _, ip)| ip).collect()
}

/// Private Netze, Link-Local, der eigene Rechner und 100.64.0.0/10. Den letzten
/// Bereich verwenden VPNs wie Tailscale.
pub fn is_local(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    ip.is_loopback() || ip.is_private() || ip.is_link_local() || (a == 100 && b & 0xc0 == 64)
}

/// Adresse der Standardroute. `connect` legt bei UDP nur die Route fest und
/// verschickt kein Paket. Das Ziel ist eine reservierte Dokumentationsadresse.
fn primary_address() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) => Some(ip),
        IpAddr::V6(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reachable_addresses_come_first() {
        let ip = |text: &str| text.parse::<Ipv4Addr>().unwrap();
        let interfaces = [
            ("lo", "127.0.0.1"),
            ("docker0", "172.17.0.1"),
            ("virbr0", "192.168.122.1"),
            ("wlan0", "192.168.178.20"),
            ("eth1", "10.0.0.5"),
            ("eth2", "203.0.113.9"),
        ]
        .map(|(name, address)| (name.to_owned(), ip(address)));
        let ranked = rank(interfaces.to_vec(), Some(ip("192.168.178.20")));
        assert_eq!(
            ranked,
            ["192.168.178.20", "10.0.0.5", "192.168.122.1"].map(ip)
        );
    }

    #[test]
    fn only_local_ranges_count_as_local() {
        for ip in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.9",
            "192.168.1.4",
            "169.254.3.3",
            "100.100.1.1",
        ] {
            assert!(is_local(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["8.8.8.8", "172.32.0.1", "100.128.0.1", "0.0.0.0"] {
            assert!(!is_local(ip.parse().unwrap()), "{ip}");
        }
    }
}
