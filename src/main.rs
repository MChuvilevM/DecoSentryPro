#![windows_subsystem = "windows"]

mod arp;
mod exporter;
mod models;
mod pinger;

use chrono::Local;
use eframe::egui;
use models::{NodeConfig, NodeState};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

const NEON_BG: egui::Color32 = egui::Color32::from_rgb(0, 0, 0);
const NEON_PANEL: egui::Color32 = egui::Color32::from_rgb(15, 15, 15);
const NEON_LIME: egui::Color32 = egui::Color32::from_rgb(50, 205, 50);
const BTN_DIAG_GREEN: egui::Color32 = egui::Color32::from_rgb(29, 185, 84);
const BTN_WATCH_IDLE: egui::Color32 = egui::Color32::from_rgb(34, 34, 34);
const BTN_EXPORT_PINK: egui::Color32 = egui::Color32::from_rgb(212, 20, 90);
const NEON_BORDER: egui::Color32 = egui::Color32::from_rgb(47, 79, 79);
const NEON_RED: egui::Color32 = egui::Color32::from_rgb(255, 65, 65);

enum WorkerCmd {
    ScanNow { auto_export_1c: bool },
}

struct SharedState {
    nodes: Vec<NodeState>,
    logs: Vec<String>,
    is_scanning: bool,
    scan_progress: f32,
}

impl SharedState {
    fn log(&mut self, msg: impl Into<String>) {
        let ts = Local::now().format("%H:%M:%S");
        self.logs.push(format!("[{}] {}", ts, msg.into()));
        if self.logs.len() > 250 {
            self.logs.remove(0);
        }
    }
}

struct DecoSentryApp {
    state: Arc<Mutex<SharedState>>,
    cmd_tx: mpsc::UnboundedSender<WorkerCmd>,
    monitoring_active: bool,
    last_auto_scan: Instant,
    alert_message: Option<String>,
}

impl DecoSentryApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<Mutex<SharedState>>,
        cmd_tx: mpsc::UnboundedSender<WorkerCmd>,
    ) -> Self {
        Self::setup_fonts(&cc.egui_ctx);
        Self::apply_neon_theme(&cc.egui_ctx);

        Self {
            state,
            cmd_tx,
            monitoring_active: false,
            last_auto_scan: Instant::now(),
            alert_message: None,
        }
    }

    fn setup_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();

        if let Ok(segoe) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
            fonts.font_data.insert(
                "segoe_ui".to_owned(),
                egui::FontData::from_owned(segoe).into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoe_ui".to_owned());
        }

        if let Ok(consolas) = std::fs::read("C:\\Windows\\Fonts\\consola.ttf") {
            fonts.font_data.insert(
                "consolas".to_owned(),
                egui::FontData::from_owned(consolas).into(),
            );
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "consolas".to_owned());
        }

        ctx.set_fonts(fonts);
    }

    fn apply_neon_theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = NEON_BG;
        visuals.panel_fill = NEON_BG;
        visuals.extreme_bg_color = NEON_PANEL;
        visuals.faint_bg_color = NEON_PANEL;
        visuals.window_stroke = egui::Stroke::new(1.5, NEON_LIME);

        visuals.widgets.noninteractive.bg_fill = NEON_PANEL;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, NEON_LIME);
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, NEON_BORDER);

        ctx.set_visuals(visuals);
    }

    fn neon_button(
        ui: &mut egui::Ui,
        label: &str,
        bg_color: egui::Color32,
        text_color: egui::Color32,
        enabled: bool,
    ) -> bool {
        let btn = egui::Button::new(
            egui::RichText::new(label)
                .color(text_color)
                .strong()
                .size(14.0),
        )
        .fill(bg_color)
        .stroke(egui::Stroke::new(1.0, NEON_BORDER))
        .rounding(egui::Rounding::same(15.0))
        .min_size(egui::vec2(ui.available_width(), 44.0));

        ui.add_enabled(enabled, btn).clicked()
    }
}

impl eframe::App for DecoSentryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.monitoring_active && self.last_auto_scan.elapsed() >= Duration::from_secs(30) {
            self.last_auto_scan = Instant::now();
            let _ = self.cmd_tx.send(WorkerCmd::ScanNow {
                auto_export_1c: true,
            });
        }

        ctx.request_repaint_after(Duration::from_millis(200));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("DECO SENTRY")
                        .color(NEON_LIME)
                        .size(34.0)
                        .extra_letter_spacing(2.0)
                        .strong(),
                );
                ui.label(
                    egui::RichText::new("PRO v5.0 // RUST ENGINE • 1C:ENTERPRISE READY")
                        .color(egui::Color32::GRAY)
                        .size(11.0),
                );
            });

            ui.add_space(10.0);

            let progress = self.state.lock().unwrap().scan_progress;
            ui.add(
                egui::ProgressBar::new(progress)
                    .desired_height(6.0)
                    .fill(NEON_LIME),
            );

            ui.add_space(12.0);

            ui.columns(2, |cols| {
                cols[0].vertical(|ui| {
                    let is_scanning = self.state.lock().unwrap().is_scanning;

                    if Self::neon_button(
                        ui,
                        "БЫСТРАЯ ДИАГНОСТИКА",
                        BTN_DIAG_GREEN,
                        egui::Color32::WHITE,
                        !is_scanning,
                    ) {
                        self.state.lock().unwrap().log("РУЧНОЙ ПЕРЕЗАПУСК ДИАГНОСТИКИ...");
                        let _ = self.cmd_tx.send(WorkerCmd::ScanNow {
                            auto_export_1c: false,
                        });
                    }

                    ui.add_space(10.0);

                    let (watch_label, watch_bg, watch_fg) = if self.monitoring_active {
                        let left = 30u64.saturating_sub(self.last_auto_scan.elapsed().as_secs());
                        (
                            format!("МОНИТОРИНГ СЕТИ: АКТИВЕН ({}с)", left),
                            NEON_LIME,
                            NEON_BG,
                        )
                    } else {
                        (
                            "МОНИТОРИНГ СЕТИ (30с)".to_string(),
                            BTN_WATCH_IDLE,
                            egui::Color32::WHITE,
                        )
                    };

                    if Self::neon_button(ui, &watch_label, watch_bg, watch_fg, true) {
                        self.monitoring_active = !self.monitoring_active;
                        let mut st = self.state.lock().unwrap();
                        if self.monitoring_active {
                            st.log("РЕЖИМ МОНИТОРИНГА: АКТИВИРОВАН.");
                            self.last_auto_scan = Instant::now();
                            let _ = self.cmd_tx.send(WorkerCmd::ScanNow {
                                auto_export_1c: true,
                            });
                        } else {
                            st.log("РЕЖИМ МОНИТОРИНГА: ОСТАНОВЛЕН.");
                        }
                    }

                    ui.add_space(10.0);

                    if Self::neon_button(
                        ui,
                        "ВЫГРУЗИТЬ ДЛЯ АХЧ И 1С",
                        BTN_EXPORT_PINK,
                        egui::Color32::WHITE,
                        true,
                    ) {
                        let mut st = self.state.lock().unwrap();
                        st.log("ЭКСПОРТ ДАННЫХ В CSV И JSON (1С)...");

                        let res_csv = exporter::export_axch_csv(&st.nodes);
                        let res_1c = exporter::export_1c_json(&st.nodes);

                        match (&res_csv, &res_1c) {
                            (Ok(_), Ok(_)) => {
                                st.log("ФАЙЛЫ СОХРАНЕНЫ: DECO_REPORT_AXCH.csv + DECO_1C_EXCHANGE.json");
                                self.alert_message = Some(
                                    "ДАННЫЕ УСПЕШНО ВЫГРУЖЕНЫ\nНА РАБОЧИЙ СТОЛ (CSV + 1C JSON).".to_string(),
                                );
                            }
                            _ => {
                                if let Err(e) = res_csv {
                                    st.log(format!("ОШИБКА CSV: {}", e));
                                }
                                if let Err(e) = res_1c {
                                    st.log(format!("ОШИБКА 1С JSON: {}", e));
                                }
                                self.alert_message =
                                    Some("ОШИБКА: НЕ УДАЛОСЬ СОХРАНИТЬ ФАЙЛЫ.".to_string());
                            }
                        }
                    }

                    ui.add_space(14.0);

                    egui::Frame::group(ui.style())
                        .fill(NEON_BG)
                        .stroke(egui::Stroke::new(1.0, NEON_BORDER))
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("console_log")
                                .stick_to_bottom(true)
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    let logs = &self.state.lock().unwrap().logs;

                                    for line in logs {
                                      ui.label(
                                    egui::RichText::new(line)
                                    .monospace()
                                    .size(11.5)
                                    .color(NEON_LIME),
                                    );
                                    }
                                    });
                                    });
                                    });
                                    cols[1].vertical(|ui| {
                                    let (nodes_snapshot, online_count) = {
                                    let st = self.state.lock().unwrap();
                                    let on = st.nodes.iter().filter(|n| n.is_online).count();
                                    (st.nodes.clone(), on)
                                    };
                                    ui.horizontal(|ui| {
                                    ui.label(
                                    egui::RichText::new("DIAGNOSTIC REPORT")
                                    .color(NEON_LIME)
                                    .strong()
                                    .size(14.0),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                    egui::RichText::new(format!(
                                    "ONLINE: {} / {}",
                                    online_count,
                                    nodes_snapshot.len()
                                    ))
                                    .color(NEON_LIME)
                                    .strong(),
                                    );
                                    });
                                    });
                                    ui.add_space(6.0);
                                    egui::Frame::group(ui.style())
                                    .fill(NEON_BG)
                                    .stroke(egui::Stroke::new(1.0, NEON_BORDER))
                                    .inner_margin(egui::Margin::same(10.0))
                                    .show(ui, |ui| {
                                    egui::ScrollArea::vertical()
                                    .id_salt("report_table")
                                    .max_height(430.0)
                                    .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    egui::Grid::new("deco_report_grid")
                                    .num_columns(4)
                                    .spacing([18.0, 10.0])
                                    .striped(true)
                                    .show(ui, |ui| {
                                    for col_name in ["Point", "IP", "Status", "Uptime"] {
                                    ui.label(
                                    egui::RichText::new(col_name)
                                    .color(NEON_LIME)
                                    .monospace()
                                    .strong(),
                                    );
                                    }
                                    ui.end_row();
                                    for node in &nodes_snapshot {
                                    ui.label(
                                    egui::RichText::new(&node.name)
                                    .color(egui::Color32::WHITE)
                                    .monospace(),
                                    );
                                    ui.label(
                                    egui::RichText::new(&node.ip)
                                    .color(NEON_LIME)
                                    .monospace(),
                                    );
                                    let (status_txt, status_col) =
                                    if node.total_checks == 0 {
                                    ("○ WAIT", egui::Color32::GRAY)
                                    } else if node.is_online {
                                    ("● ONLINE", NEON_LIME)
                                    } else {
                                    ("○ OFFLINE", NEON_RED)
                                    };
                                    ui.label(
                                    egui::RichText::new(status_txt)
                                    .color(status_col)
                                    .monospace()
                                    .strong(),
                                    );
                                    ui.label(
                                    egui::RichText::new(format!(
                                    "{}%",
                                    node.uptime_percent()
                                    ))
                                    .color(NEON_LIME)
                                    .monospace(),
                                    );
                                    ui.end_row();
                                    }
                                    });
                                    });
                                    });
                                    });
                                    });
                                    });
                                    if let Some(msg) = self.alert_message.clone() {
                                    egui::Window::new("SYSTEM MESSAGE")
                                    .collapsible(false)
                                    .resizable(false)
                                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                                    .fixed_size([360.0, 160.0])
                                    .show(ctx, |ui| {
                                    ui.vertical_centered(|ui| {
                                    ui.add_space(16.0);
                                    ui.label(
                                    egui::RichText::new(msg)
                                    .color(NEON_LIME)
                                    .strong()
                                    .size(13.5),
                                    );
                                    ui.add_space(22.0);
                                    let ok_btn = egui::Button::new(
                                    egui::RichText::new("ПРИНЯТО")
                                    .color(egui::Color32::WHITE)
                                    .strong(),
                                    )
                                    .fill(NEON_BG)
                                    .stroke(egui::Stroke::new(1.5, NEON_LIME))
                                    .min_size(egui::vec2(120.0, 35.0));
                                    if ui.add(ok_btn).clicked() {
                                    self.alert_message = None;
                                    }
                                    });
                                    });
                                    }
                                    }
                                    }
                                    fn load_config() -> (Vec, String) {
                                    let exe_dir = std::env::current_exe()
                                    .ok()
                                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                                    .unwrap_or_else(|| PathBuf::from("."));
                                    let cfg_path = exe_dir.join("config.json");
                                    if !cfg_path.exists() {
                                    let sample = "[\n {\n "MAC": "00-00-00-00-00-01",\n "Name": "Node_Alpha",\n "TargetIP": "192.168.1.101"\n }\n]";
                                    let _ = fs::write(&cfg_path, sample);
                                    return (
                                    vec![NodeState::from_config(NodeConfig {
                                    mac: "00-00-00-00-00-01".into(),
                                    name: "Node_Alpha".into(),
                                    target_ip: "192.168.1.101".into(),
                                    })],
                                    format!("Создан шаблон config.json: {}", cfg_path.display()),
                                    );
                                    }
                                    match fs::read_to_string(&cfg_path) {
                                    Ok(raw) => {
                                    let clean = raw.trim_start_matches('\u{feff}');
                                    match serde_json::from_str::<Vec>(clean) {
                                    Ok(list) => {
                                    let count = list.len();
                                    let nodes = list.into_iter().map(NodeState::from_config).collect();
                                    (nodes, format!("Загружено узлов из config.json: {}", count))
                                    }
                                    Err(e) => (vec![], format!("Ошибка парсинга config.json: {}", e)),
                                    }
                                    }
                                    Err(e) => (vec![], format!("Не удалось прочитать config.json: {}", e)),
                                    }
                                    }
                                    fn main() -> eframe::Result<()> {
                                    let (initial_nodes, init_msg) = load_config();
                                    let mut initial_state = SharedState {
                                    nodes: initial_nodes,
                                    logs: Vec::new(),
                                    is_scanning: false,
                                    scan_progress: 0.0,
                                    };
                                    initial_state.log("СИСТЕМА DECO SENTRY PRO v5.0 ЗАПУЩЕНА.");
                                    initial_state.log(init_msg);
                                    initial_state.log("ОЖИДАНИЕ КОМАНДЫ...");
                                    let state = Arc::new(Mutex::new(initial_state));
                                    let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::();
                                    let worker_state = Arc::clone(&state);
                                    std::thread::spawn(move || {
                                    let rt = tokio::runtime::Builder::new_multi_thread()
                                    .enable_all()
                                    .build()
                                    .expect("Failed to create Tokio runtime");
                                    rt.block_on(async move {
                                    while let Some(cmd) = cmd_rx.recv().await {
                                    match cmd {
                                    WorkerCmd::ScanNow { auto_export_1c } => {
                                    let arp_map = arp::get_arp_table();
                                    let targets: Vec<(usize, String)> = {
                                    let mut st = worker_state.lock().unwrap();
                                    if st.is_scanning || st.nodes.is_empty() {
                                    continue;
                                    }
                                    st.is_scanning = true;
                                    st.scan_progress = 0.25;
                                    let mut arp_logs = Vec::new();
                                    for node in &mut st.nodes {
                                    let norm_mac = arp::normalize_mac(&node.mac);
                                    if let Some(actual_ip) = arp_map.get(&norm_mac) {
                                    if &node.ip != actual_ip {
                                    arp_logs.push(format!(
                                    "ARP: {} ({}) сменил IP: {} -> {}",
                                    node.name, norm_mac, node.ip, actual_ip
                                    ));
                                    node.ip = actual_ip.clone();
                                    }
                                    }
                                    }
                                    for msg in arp_logs {
                                    st.log(msg);
                                    }
                                    st.nodes
                                    .iter()
                                    .enumerate()
                                    .map(|(i, n)| (i, n.ip.clone()))
                                    .collect()
                                    };
                                    let results = pinger::scan_all_nodes(targets).await;
                                    let mut st = worker_state.lock().unwrap();
                                    for (idx, rtt) in results {
                                    if let Some(node) = st.nodes.get_mut(idx) {
                                    node.total_checks += 1;
                                    node.last_latency_ms = rtt;
                                    if rtt.is_some() {
                                    node.is_online = true;
                                    node.successful_checks += 1;
                                    } else {
                                    node.is_online = false;
                                    }
                                    }
                                    }
                                    st.scan_progress = 1.0;
                                    st.is_scanning = false;
                                    if auto_export_1c {
                                    st.log("ФОНОВАЯ СИНХРОНИЗАЦИЯ: OK");
                                    match exporter::export_1c_json(&st.nodes) {
                                    Ok(_) => st.log("ФАЙЛ ДЛЯ 1С ОБНОВЛЕН: DECO_1C_EXCHANGE.json"),
                                    Err(e) => st.log(format!("ОШИБКА ВЫГРУЗКИ ДЛЯ 1С: {}", e)),
                                    }
                                    } else {
                                    st.log("СКАНИРОВАНИЕ ЗАВЕРШЕНО. ОТЧЕТ ОБНОВЛЕН.");
                                    }
                                    st.scan_progress = 0.0;
                                    }
                                    }
                                    }
                                    });
                                    });
                                    let options = eframe::NativeOptions {
                                    viewport: egui::ViewportBuilder::default()
                                    .with_inner_size([920.0, 560.0])
                                    .with_min_inner_size([840.0, 500.0])
                                    .with_title("Deco Sentry Pro v5.0"),
                                    ..Default::default()
                                    };
                                    eframe::run_native(
                                    "DecoSentryPro",
                                    options,
                                    Box::new(move |cc| Ok(Box::new(DecoSentryApp::new(cc, state, cmd_tx)))),
                                    )
                                    }
