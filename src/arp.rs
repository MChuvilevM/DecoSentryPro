use std::collections::HashMap;
use std::net::Ipv4Addr;

#[cfg(windows)]
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, NO_ERROR};
#[cfg(windows)]
use windows::Win32::NetworkManagement::IpHelper::{GetIpNetTable, MIB_IPNETTABLE};

pub fn normalize_mac(mac: &str) -> String {
    mac.trim().replace(':', "-").to_uppercase()
}

#[cfg(windows)]
pub fn get_arp_table() -> HashMap<String, String> {
    let mut map = HashMap::new();

    unsafe {
        let mut size: u32 = 0;
        let res = GetIpNetTable(None, &mut size, false);
        if res != ERROR_INSUFFICIENT_BUFFER.0 && res != NO_ERROR.0 {
            return map;
        }

        if size == 0 {
            return map;
        }

        let mut buffer = vec![0u8; size as usize];
        let table_ptr = buffer.as_mut_ptr() as *mut MIB_IPNETTABLE;

        if GetIpNetTable(Some(table_ptr), &mut size, false) == NO_ERROR.0 {
            let table = &*table_ptr;
            let count = table.dwNumEntries as usize;
            let rows = std::slice::from_raw_parts(table.table.as_ptr(), count);

            for row in rows {
                if row.dwPhysAddrLen == 6 && row.Anonymous.dwType != 2 {
                    let mac = format!(
                        "{:02X}-{:02X}-{:02X}-{:02X}-{:02X}-{:02X}",
                        row.bPhysAddr[0],
                        row.bPhysAddr[1],
                        row.bPhysAddr[2],
                        row.bPhysAddr[3],
                        row.bPhysAddr[4],
                        row.bPhysAddr[5]
                    );

                    if mac == "00-00-00-00-00-00" || mac == "FF-FF-FF-FF-FF-FF" {
                        continue;
                    }

                    let ip = Ipv4Addr::from(row.dwAddr.to_ne_bytes()).to_string();
                    map.insert(mac, ip);
                }
            }
        }
    }

    map
}

#[cfg(not(windows))]
pub fn get_arp_table() -> HashMap<String, String> {
    HashMap::new()
}

#[cfg(test)]
mod tests {
    use super::normalize_mac;

    #[test]
    fn normalize_mac_converts_lowercase_colons() {
        assert_eq!(
            normalize_mac("f0:a7:31:b8:f1:78"),
            "F0-A7-31-B8-F1-78"
        );
    }

    #[test]
    fn normalize_mac_trims_surrounding_whitespace() {
        assert_eq!(
            normalize_mac("  f0-a7-31-b8-f1-78  "),
            "F0-A7-31-B8-F1-78"
        );
    }

    #[test]
    fn normalize_mac_accepts_already_normalized_value() {
        assert_eq!(
            normalize_mac("F0-A7-31-B8-F1-78"),
            "F0-A7-31-B8-F1-78"
        );
    }
}
