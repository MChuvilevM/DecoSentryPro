use std::net::Ipv4Addr;
use std::str::FromStr;
use std::time::Duration;
use tokio::task::JoinSet;

#[cfg(windows)]
use windows::Win32::NetworkManagement::IpHelper::{
    IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho, ICMP_ECHO_REPLY,
};

pub async fn ping_ip(ip_str: String, timeout: Duration) -> Option<u32> {
    tokio::task::spawn_blocking(move || ping_ip_sync(&ip_str, timeout))
        .await
        .unwrap_or(None)
}

#[cfg(windows)]
fn ping_ip_sync(ip_str: &str, timeout: Duration) -> Option<u32> {
    let ipv4 = Ipv4Addr::from_str(ip_str).ok()?;
    let dest_addr = u32::from_ne_bytes(ipv4.octets());

    unsafe {
        let handle = IcmpCreateFile().ok()?;
        if handle.is_invalid() {
            return None;
        }

        let send_data = [0x42u8; 32];
        let reply_size = std::mem::size_of::<ICMP_ECHO_REPLY>() + send_data.len() + 8;
        let mut reply_buf = vec![0u8; reply_size];

        let replies = IcmpSendEcho(
            handle,
            dest_addr,
            send_data.as_ptr() as *const _,
            send_data.len() as u16,
            None,
            reply_buf.as_mut_ptr() as *mut _,
            reply_size as u32,
            timeout.as_millis() as u32,
        );

        let _ = IcmpCloseHandle(handle);

        if replies > 0 {
            let reply = &*(reply_buf.as_ptr() as *const ICMP_ECHO_REPLY);
            if reply.Status == 0 {
                return Some(reply.RoundTripTime);
            }
        }
        None
    }
}

#[cfg(not(windows))]
fn ping_ip_sync(_ip_str: &str, _timeout: Duration) -> Option<u32> {
    None
}

pub async fn scan_all_nodes(targets: Vec<(usize, String)>) -> Vec<(usize, Option<u32>)> {
    let mut set = JoinSet::new();
    let timeout = Duration::from_millis(1200);

    for (idx, ip) in targets {
        set.spawn(async move {
            let res = ping_ip(ip, timeout).await;
            (idx, res)
        });
    }

    let mut results = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok(item) = res {
            results.push(item);
        }
    }
    results
}

#[cfg(test)]
mod tests {
    use super::{ping_ip, scan_all_nodes};
    use std::time::Duration;

    #[tokio::test]
    async fn invalid_ip_returns_no_latency() {
        let result = ping_ip("not-an-ip".to_string(), Duration::from_millis(100)).await;

        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn scan_keeps_original_node_indices() {
        let results = scan_all_nodes(vec![
            (4, "invalid-ip".to_string()),
            (9, "also-invalid".to_string()),
        ])
        .await;

        assert_eq!(results.len(), 2);
        assert!(results.iter().any(|(index, _)| *index == 4));
        assert!(results.iter().any(|(index, _)| *index == 9));
    }
}
