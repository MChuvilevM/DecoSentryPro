use crate::models::{Export1C, Node1C, NodeState, RowAxch};
use chrono::Local;
use std::fs;
use std::path::PathBuf;

fn desktop_path() -> PathBuf {
    dirs::desktop_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn get_hostname() -> String {
    std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "UNKNOWN-HOST".to_string())
}

pub fn export_1c_json(nodes: &[NodeState]) -> Result<PathBuf, String> {
    let payload = Export1C {
        export_date: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        host_name: get_hostname(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        nodes: nodes
            .iter()
            .map(|n| Node1C {
                mac: n.mac.clone(),
                name: n.name.clone(),
                ip: n.ip.clone(),
                status: n.status_1c().to_string(),
                uptime_percent: n.uptime_percent(),
                total_checks: n.total_checks,
            })
            .collect(),
    };

    let json_str = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("Ошибка сериализации JSON: {}", e))?;

    let path = desktop_path().join("DECO_1C_EXCHANGE.json");
    fs::write(&path, json_str.as_bytes())
        .map_err(|e| format!("Ошибка записи {:?}: {}", path, e))?;

    Ok(path)
}

pub fn export_axch_csv(nodes: &[NodeState]) -> Result<PathBuf, String> {
    let path = desktop_path().join("DECO_REPORT_AXCH.csv");

    let mut wtr = csv::WriterBuilder::new()
        .delimiter(b';')
        .from_path(&path)
        .map_err(|e| format!("Ошибка создания CSV {:?}: {}", path, e))?;

    for n in nodes {
        wtr.serialize(RowAxch {
            cabinet: n.name.clone(),
            availability: format!("{}%", n.uptime_percent()),
            current_status: n.status_axch().to_string(),
        })
        .map_err(|e| format!("Ошибка записи строки CSV: {}", e))?;
    }

    wtr.flush()
        .map_err(|e| format!("Ошибка сброса буфера CSV: {}", e))?;

    Ok(path)
}

#[cfg(test)]
mod tests {
    use crate::models::{Export1C, Node1C, RowAxch};

    #[test]
    fn json_export_uses_expected_1c_field_names() {
        let payload = Export1C {
            export_date: "2026-12-12T12:00:00".to_string(),
            host_name: "TEST-PC".to_string(),
            version: "5.0.0".to_string(),
            nodes: vec![Node1C {
                mac: "00-00-00-00-00-01".to_string(),
                name: "Node_Alpha".to_string(),
                ip: "192.168.1.101".to_string(),
                status: "Online".to_string(),
                uptime_percent: 100,
                total_checks: 5,
            }],
        };

        let json = serde_json::to_value(payload).unwrap();

        assert_eq!(json["HostName"], "TEST-PC");
        assert_eq!(json["Version"], "5.0.0");
        assert_eq!(json["Nodes"][0]["MAC"], "00-00-00-00-00-01");
        assert_eq!(json["Nodes"][0]["Name"], "Node_Alpha");
        assert_eq!(json["Nodes"][0]["IP"], "192.168.1.101");
        assert_eq!(json["Nodes"][0]["Status"], "Online");
        assert_eq!(json["Nodes"][0]["UptimePercent"], 100);
        assert_eq!(json["Nodes"][0]["TotalChecks"], 5);
    }

    #[test]
    fn csv_export_uses_semicolon_delimiter_and_expected_columns() {
        let row = RowAxch {
            cabinet: "Node_Alpha".to_string(),
            availability: "95%".to_string(),
            current_status: "OK".to_string(),
        };
        let mut writer = csv::WriterBuilder::new()
            .delimiter(b';')
            .from_writer(Vec::new());

        writer.serialize(row).unwrap();
        let csv = String::from_utf8(writer.into_inner().unwrap()).unwrap();
        let mut lines = csv.lines();

        assert_eq!(lines.next(), Some("Cabinet;Availability;CurrentStatus"));
        assert_eq!(lines.next(), Some("Node_Alpha;95%;OK"));
    }
}
