use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NodeConfig {
    #[serde(rename = "MAC")]
    pub mac: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "TargetIP")]
    pub target_ip: String,
}

impl NodeConfig {
    pub fn validate(&self) -> Result<(), String> {
        use std::net::Ipv4Addr;
        use std::str::FromStr;

        if self.mac.trim().is_empty() {
            return Err("MAC-адрес не может быть пустым".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("Имя узла не может быть пустым".to_string());
        }
        if Ipv4Addr::from_str(self.target_ip.trim()).is_err() {
            return Err(format!("Некорректный IPv4-адрес: {}", self.target_ip));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct NodeState {
    pub mac: String,
    pub name: String,
    pub ip: String,
    pub is_online: bool,
    pub total_checks: u64,
    pub successful_checks: u64,
    pub last_latency_ms: Option<u32>,
}

impl NodeState {
    pub fn from_config(cfg: NodeConfig) -> Self {
        Self {
            mac: cfg.mac,
            name: cfg.name,
            ip: cfg.target_ip,
            is_online: false,
            total_checks: 0,
            successful_checks: 0,
            last_latency_ms: None,
        }
    }

    pub fn uptime_percent(&self) -> u8 {
        if self.total_checks == 0 {
            return 0;
        }
        ((self.successful_checks as f64 / self.total_checks as f64) * 100.0).round() as u8
    }

    pub fn status_1c(&self) -> &'static str {
        if self.is_online {
            "Online"
        } else {
            "Offline"
        }
    }

    pub fn status_axch(&self) -> &'static str {
        if self.is_online {
            "OK"
        } else {
            "DOWN"
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Export1C {
    #[serde(rename = "ExportDate")]
    pub export_date: String,
    #[serde(rename = "HostName")]
    pub host_name: String,
    #[serde(rename = "Version")]
    pub version: String,
    #[serde(rename = "Nodes")]
    pub nodes: Vec<Node1C>,
}

#[derive(Debug, Serialize)]
pub struct Node1C {
    #[serde(rename = "MAC")]
    pub mac: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "IP")]
    pub ip: String,
    #[serde(rename = "Status")]
    pub status: String,
    #[serde(rename = "UptimePercent")]
    pub uptime_percent: u8,
    #[serde(rename = "TotalChecks")]
    pub total_checks: u64,
}

#[derive(Debug, Serialize)]
pub struct RowAxch {
    #[serde(rename = "Cabinet")]
    pub cabinet: String,
    #[serde(rename = "Availability")]
    pub availability: String,
    #[serde(rename = "CurrentStatus")]
    pub current_status: String,
}
