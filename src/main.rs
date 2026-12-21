#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod monitor;
mod theme;
mod widgets;

use eframe::egui;
use monitor::{Monitor, Snapshot};
use std::time::{Duration, Instant};
use theme::*;
use widgets::*;

const APP_NAME: &str = "PC INFO";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([900.0, 600.0])
            .with_decorations(false)
            .with_resizable(true)
            .with_transparent(false)
            .with_title(APP_NAME),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(PcInfo::new(cc)))),
    )
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Cpu,
    Memory,
    Storage,
    Network,
    Temperature,
    Processes,
    System,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Cpu => "Processor",
            Self::Memory => "Memory",
            Self::Storage => "Storage",
            Self::Network => "Network",
            Self::Temperature => "Temperature",
            Self::Processes => "Processes",
            Self::System => "System Information",
            Self::Settings => "Settings",
        }
    }
}

struct PcInfo {
    monitor: Monitor,
    data: Snapshot,
    page: Page,
    dark_mode: bool,
    fahrenheit: bool,
    refresh_rate: u64,
    search: String,
    sort_by_memory: bool,
    paused: bool,
    last_update: Instant,
    always_on_top: bool,
}

impl PcInfo {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_theme(&cc.egui_ctx, true);

        Self {
            monitor: Monitor::new(),
            data: Snapshot::default(),
            page: Page::Overview,
            dark_mode: true,
            fahrenheit: false,
            refresh_rate: 1,
            search: String::new(),
            sort_by_memory: false,
            paused: false,
            last_update: Instant::now(),
            always_on_top: false,
        }
    }

    fn temperature(&self, value: f32) -> String {
        if self.fahrenheit {
            format!("{:.1} °F", value * 1.8 + 32.0)
        } else {
            format!("{:.1} °C", value)
        }
    }

    fn cpu_temperature(&self) -> String {
        self.data
            .cpu_temperature
            .map(|v| self.temperature(v))
            .unwrap_or_else(|| "N/A".to_owned())
    }

    fn title_bar(&mut self, ctx: &egui::Context, colors: Palette) {
        egui::TopBottomPanel::top("title_bar")
            .exact_height(48.0)
            .frame(
                egui::Frame::none()
                    .fill(colors.sidebar)
                    .inner_margin(egui::Margin::symmetric(16.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    if window_button(ui, RED, "Close") {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }

                    if window_button(ui, YELLOW, "Minimize") {
                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::Minimized(true),
                        );
                    }

                    if window_button(ui, GREEN, "Maximize") {
                        let maximized =
                            ctx.input(|i| i.viewport().maximized.unwrap_or(false));

                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::Maximized(!maximized),
                        );
                    }

                    ui.add_space(12.0);

                    ui.label(
                        egui::RichText::new(APP_NAME)
                            .size(15.0)
                            .strong()
                            .color(colors.text),
                    );

                    let available = (ui.available_width() - 180.0).max(10.0);

                    let response = ui.allocate_response(
                        egui::vec2(available, 38.0),
                        egui::Sense::click_and_drag(),
                    );

                    if response.drag_started() {
                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::StartDrag,
                        );
                    }

                    if response.double_clicked() {
                        let maximized =
                            ctx.input(|i| i.viewport().maximized.unwrap_or(false));

                        ctx.send_viewport_cmd(
                            egui::ViewportCommand::Maximized(!maximized),
                        );
                    }

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(
                                egui::RichText::new(
                                    chrono::Local::now()
                                        .format("%a  %H:%M:%S")
                                        .to_string(),
                                )
                                .size(13.0)
                                .color(colors.secondary),
                            );
                        },
                    );
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context, colors: Palette) {
        egui::SidePanel::left("sidebar")
            .exact_width(205.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(colors.sidebar)
                    .inner_margin(14.0),
            )
            .show(ctx, |ui| {
                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new("PC INFO")
                        .size(25.0)
                        .strong()
                        .color(colors.text),
                );

                ui.label(
                    egui::RichText::new("System Monitor")
                        .size(13.0)
                        .color(colors.secondary),
                );

                ui.add_space(26.0);

                section_label(ui, "MONITOR", colors);

                let monitor_pages = [
                    (Page::Overview, "Overview"),
                    (Page::Cpu, "CPU"),
                    (Page::Memory, "Memory / RAM"),
                    (Page::Storage, "Storage / ROM"),
                    (Page::Network, "Network"),
                    (Page::Temperature, "Temperature"),
                    (Page::Processes, "Processes"),
                ];

                for (page, label) in monitor_pages {
                    if navigation_button(
                        ui,
                        label,
                        self.page == page,
                        colors,
                    ) {
                        self.page = page;
                    }
                }

                ui.add_space(22.0);

                section_label(ui, "SYSTEM", colors);

                for (page, label) in [
                    (Page::System, "System Information"),
                    (Page::Settings, "Settings"),
                ] {
                    if navigation_button(
                        ui,
                        label,
                        self.page == page,
                        colors,
                    ) {
                        self.page = page;
                    }
                }

                ui.with_layout(
                    egui::Layout::bottom_up(egui::Align::LEFT),
                    |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "PC INFO  v{}",
                                VERSION
                            ))
                            .size(12.0)
                            .color(colors.secondary),
                        );

                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            status_dot(
                                ui,
                                if self.paused { YELLOW } else { GREEN },
                            );

                            ui.label(
                                egui::RichText::new(if self.paused {
                                    "Monitoring paused"
                                } else {
                                    "Live monitoring"
                                })
                                .size(12.0)
                                .color(colors.secondary),
                            );
                        });
                    },
                );
            });
    }

    fn header(&mut self, ui: &mut egui::Ui, colors: Palette) {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(self.page.title())
                    .size(29.0)
                    .strong()
                    .color(colors.text),
            );

            ui.with_layout(
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let label = if self.paused {
                        "Resume"
                    } else {
                        "Pause"
                    };

                    if ui
                        .add(
                            egui::Button::new(label)
                                .rounding(8.0)
                                .min_size(egui::vec2(85.0, 30.0)),
                        )
                        .clicked()
                    {
                        self.paused = !self.paused;
                        self.monitor.set_paused(self.paused);
                    }

                    ui.label(
                        egui::RichText::new(format!(
                            "Refresh: {}s",
                            self.refresh_rate
                        ))
                        .size(12.0)
                        .color(colors.secondary),
                    );
                },
            );
        });

        ui.add_space(6.0);

        ui.label(
            egui::RichText::new(format!(
                "{}  •  {}",
                self.data.hostname, self.data.os
            ))
            .size(14.0)
            .color(colors.secondary),
        );

        ui.add_space(22.0);
    }

    fn overview(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        ui.columns(2, |columns| {
            metric_card(
                &mut columns[0],
                "CPU Usage",
                &format!("{:.1}%", data.cpu_usage),
                &format!(
                    "{} logical cores  •  {:.2} GHz",
                    data.logical_cores,
                    data.frequency as f64 / 1000.0
                ),
                data.cpu_usage,
                BLUE,
                colors,
            );

            metric_card(
                &mut columns[1],
                "Memory",
                &format!("{:.1}%", data.memory_percent()),
                &format!(
                    "{} of {}",
                    format_bytes(data.used_memory),
                    format_bytes(data.total_memory)
                ),
                data.memory_percent(),
                PURPLE,
                colors,
            );
        });

        ui.add_space(14.0);

        ui.columns(2, |columns| {
            let total_storage = data.disk_total();
            let used_storage = data.disk_used();

            metric_card(
                &mut columns[0],
                "Storage",
                &format!("{:.1}%", percent(used_storage, total_storage)),
                &format!(
                    "{} of {} across mounted volumes",
                    format_bytes(used_storage),
                    format_bytes(total_storage)
                ),
                percent(used_storage, total_storage),
                ORANGE,
                colors,
            );

            let temp = data.cpu_temperature.unwrap_or(0.0);

            metric_card(
                &mut columns[1],
                "CPU Temperature",
                &self.cpu_temperature(),
                if data.cpu_temperature.is_some() {
                    temperature_status(temp)
                } else {
                    "CPU sensor unavailable"
                },
                temp,
                temperature_color(temp),
                colors,
            );
        });

        ui.add_space(16.0);

        ui.columns(2, |columns| {
            chart_card(
                &mut columns[0],
                "CPU Activity",
                &data.cpu_history,
                100.0,
                BLUE,
                colors,
            );

            chart_card(
                &mut columns[1],
                "Memory Activity",
                &data.memory_history,
                100.0,
                PURPLE,
                colors,
            );
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "System Summary", colors);

            info_row(ui, "Processor", &data.cpu_name, colors);
            info_row(ui, "Operating System", &data.os, colors);
            info_row(ui, "Architecture", &data.architecture, colors);
            info_row(ui, "System Uptime", &format_uptime(data.uptime), colors);

            info_row(
                ui,
                "Download",
                &format_speed(data.download_speed),
                colors,
            );

            info_row(
                ui,
                "Upload",
                &format_speed(data.upload_speed),
                colors,
            );

            info_row(
                ui,
                "Running Processes",
                &data.processes.len().to_string(),
                colors,
            );
        });
    }

    fn cpu(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        card(ui, colors, |ui| {
            card_title(ui, &data.cpu_name, colors);

            info_row(ui, "Manufacturer", &data.cpu_vendor, colors);

            info_row(
                ui,
                "CPU Usage",
                &format!("{:.2}%", data.cpu_usage),
                colors,
            );

            info_row(
                ui,
                "Physical Cores",
                &data.physical_cores.to_string(),
                colors,
            );

            info_row(
                ui,
                "Logical Processors",
                &data.logical_cores.to_string(),
                colors,
            );

            info_row(
                ui,
                "Average Frequency",
                &format!("{:.2} GHz", data.frequency as f64 / 1000.0),
                colors,
            );

            info_row(
                ui,
                "Temperature",
                &self.cpu_temperature(),
                colors,
            );

            info_row(
                ui,
                "Architecture",
                &data.architecture,
                colors,
            );
        });

        ui.add_space(16.0);

        chart_card(
            ui,
            "Real-Time CPU Usage",
            &data.cpu_history,
            100.0,
            BLUE,
            colors,
        );

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "Logical Core Activity", colors);

            for (index, core) in data.cores.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [75.0, 22.0],
                        egui::Label::new(
                            egui::RichText::new(format!("Core {}", index + 1))
                                .color(colors.text),
                        ),
                    );

                    let width = (ui.available_width() - 155.0).max(40.0);

                    progress_bar(
                        ui,
                        core.usage,
                        width,
                        BLUE,
                        colors,
                    );

                    ui.label(
                        egui::RichText::new(format!(
                            "{:5.1}%   {} MHz",
                            core.usage, core.frequency
                        ))
                        .size(12.0)
                        .color(colors.secondary),
                    );
                });

                ui.add_space(5.0);
            }
        });
    }

    fn memory(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        ui.columns(2, |columns| {
            metric_card(
                &mut columns[0],
                "Physical Memory",
                &format_bytes(data.total_memory),
                "Total detected RAM",
                data.memory_percent(),
                PURPLE,
                colors,
            );

            metric_card(
                &mut columns[1],
                "Available Memory",
                &format_bytes(data.available_memory),
                "Available for applications",
                percent(data.available_memory, data.total_memory),
                GREEN,
                colors,
            );
        });

        ui.add_space(16.0);

        chart_card(
            ui,
            "Memory Usage History",
            &data.memory_history,
            100.0,
            PURPLE,
            colors,
        );

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "RAM Information", colors);

            info_row(
                ui,
                "Total RAM",
                &format_bytes(data.total_memory),
                colors,
            );

            info_row(
                ui,
                "Used RAM",
                &format_bytes(data.used_memory),
                colors,
            );

            info_row(
                ui,
                "Available RAM",
                &format_bytes(data.available_memory),
                colors,
            );

            info_row(
                ui,
                "Free RAM",
                &format_bytes(data.free_memory),
                colors,
            );

            info_row(
                ui,
                "Memory Usage",
                &format!("{:.2}%", data.memory_percent()),
                colors,
            );
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "Swap / Virtual Memory", colors);

            info_row(
                ui,
                "Total Swap",
                &format_bytes(data.total_swap),
                colors,
            );

            info_row(
                ui,
                "Used Swap",
                &format_bytes(data.used_swap),
                colors,
            );

            info_row(
                ui,
                "Available Swap",
                &format_bytes(data.total_swap.saturating_sub(data.used_swap)),
                colors,
            );

            progress_bar(
                ui,
                percent(data.used_swap, data.total_swap),
                ui.available_width(),
                ORANGE,
                colors,
            );
        });
    }

    fn storage(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        let total = data.disk_total();
        let used = data.disk_used();

        metric_card(
            ui,
            "Mounted Storage",
            &format_bytes(total),
            &format!(
                "{} used  •  {} available  •  {} volumes",
                format_bytes(used),
                format_bytes(total.saturating_sub(used)),
                data.disks.len()
            ),
            percent(used, total),
            ORANGE,
            colors,
        );

        ui.add_space(15.0);

        for disk in &data.disks {
            let used = disk.total.saturating_sub(disk.available);
            let usage = percent(used, disk.total);

            card(ui, colors, |ui| {
                card_title(
                    ui,
                    &format!("{}   {}", disk.name, disk.mount),
                    colors,
                );

                ui.label(
                    egui::RichText::new(format!(
                        "{}  •  {}  •  {:.1}% used",
                        disk.kind, disk.filesystem, usage
                    ))
                    .color(colors.secondary),
                );

                ui.add_space(12.0);

                progress_bar(
                    ui,
                    usage,
                    ui.available_width(),
                    if usage > 90.0 { RED } else { ORANGE },
                    colors,
                );

                ui.add_space(12.0);

                info_row(
                    ui,
                    "Total Capacity",
                    &format_bytes(disk.total),
                    colors,
                );

                info_row(
                    ui,
                    "Used Space",
                    &format_bytes(used),
                    colors,
                );

                info_row(
                    ui,
                    "Available Space",
                    &format_bytes(disk.available),
                    colors,
                );

                info_row(
                    ui,
                    "File System",
                    &disk.filesystem,
                    colors,
                );

                info_row(
                    ui,
                    "Drive Type",
                    &disk.kind,
                    colors,
                );

                info_row(
                    ui,
                    "Mount Point",
                    &disk.mount,
                    colors,
                );

                info_row(
                    ui,
                    "Removable",
                    if disk.removable { "Yes" } else { "No" },
                    colors,
                );
            });

            ui.add_space(14.0);
        }

        card(ui, colors, |ui| {
            card_title(ui, "Firmware / ROM", colors);

            info_row(
                ui,
                "BIOS Manufacturer",
                &data.bios_vendor,
                colors,
            );

            info_row(
                ui,
                "BIOS Version",
                &data.bios_version,
                colors,
            );

            info_row(
                ui,
                "BIOS Release Date",
                &data.bios_date,
                colors,
            );

            ui.add_space(8.0);

            ui.label(
                egui::RichText::new(
                    "Firmware ROM is separate from SSD and HDD storage. \
                     Physical ROM capacity may not be exposed by the operating system.",
                )
                .size(12.0)
                .color(colors.secondary),
            );
        });
    }

    fn network(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        ui.columns(2, |columns| {
            metric_card(
                &mut columns[0],
                "Download Speed",
                &format_speed(data.download_speed),
                &format!(
                    "{} received",
                    format_bytes(data.total_download)
                ),
                relative_speed(
                    data.download_speed,
                    &data.download_history,
                ),
                GREEN,
                colors,
            );

            metric_card(
                &mut columns[1],
                "Upload Speed",
                &format_speed(data.upload_speed),
                &format!(
                    "{} transmitted",
                    format_bytes(data.total_upload)
                ),
                relative_speed(
                    data.upload_speed,
                    &data.upload_history,
                ),
                BLUE,
                colors,
            );
        });

        ui.add_space(16.0);

        chart_card(
            ui,
            "Download Activity",
            &data.download_history,
            history_max(&data.download_history),
            GREEN,
            colors,
        );

        ui.add_space(16.0);

        chart_card(
            ui,
            "Upload Activity",
            &data.upload_history,
            history_max(&data.upload_history),
            BLUE,
            colors,
        );

        ui.add_space(16.0);

        for network in &data.networks {
            card(ui, colors, |ui| {
                card_title(ui, &network.name, colors);

                info_row(
                    ui,
                    "MAC Address",
                    &network.mac,
                    colors,
                );

                info_row(
                    ui,
                    "Download",
                    &format_speed(network.download),
                    colors,
                );

                info_row(
                    ui,
                    "Upload",
                    &format_speed(network.upload),
                    colors,
                );

                info_row(
                    ui,
                    "Total Received",
                    &format_bytes(network.received),
                    colors,
                );

                info_row(
                    ui,
                    "Total Transmitted",
                    &format_bytes(network.transmitted),
                    colors,
                );
            });

            ui.add_space(14.0);
        }
    }

    fn temperatures(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        let value = data.cpu_temperature.unwrap_or(0.0);

        metric_card(
            ui,
            "CPU Temperature",
            &self.cpu_temperature(),
            if data.cpu_temperature.is_some() {
                temperature_status(value)
            } else {
                "No supported CPU temperature sensor detected"
            },
            value,
            temperature_color(value),
            colors,
        );

        ui.add_space(16.0);

        if !data.temperature_history.is_empty() {
            chart_card(
                ui,
                "CPU Temperature History (°C)",
                &data.temperature_history,
                110.0,
                ORANGE,
                colors,
            );

            ui.add_space(16.0);
        }

        card(ui, colors, |ui| {
            card_title(ui, "Hardware Sensors", colors);

            if data.sensors.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "No temperature sensors are available through the operating system.",
                    )
                    .color(colors.secondary),
                );

                ui.add_space(12.0);

                #[cfg(target_os = "windows")]
                ui.label(
                    egui::RichText::new(
                        "On Windows, run LibreHardwareMonitor as administrator \
                         to expose supported temperature sensors through WMI.",
                    )
                    .color(colors.secondary),
                );

                #[cfg(target_os = "linux")]
                ui.label(
                    egui::RichText::new(
                        "On Linux, ensure the appropriate hardware monitoring \
                         drivers and hwmon sensors are available.",
                    )
                    .color(colors.secondary),
                );
            }

            for sensor in &data.sensors {
                ui.horizontal(|ui| {
                    status_dot(ui, temperature_color(sensor.temperature));

                    ui.label(
                        egui::RichText::new(&sensor.name)
                            .size(14.0)
                            .color(colors.text),
                    );

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(
                                egui::RichText::new(
                                    self.temperature(sensor.temperature),
                                )
                                .strong()
                                .color(temperature_color(sensor.temperature)),
                            );
                        },
                    );
                });

                ui.add_space(7.0);

                progress_bar(
                    ui,
                    sensor.temperature,
                    ui.available_width(),
                    temperature_color(sensor.temperature),
                    colors,
                );

                ui.add_space(16.0);
            }
        });
    }

    fn processes(&mut self, ui: &mut egui::Ui, colors: Palette) {
        ui.horizontal(|ui| {
            ui.add_sized(
                [270.0, 34.0],
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Search processes..."),
            );

            ui.add_space(10.0);

            ui.selectable_value(
                &mut self.sort_by_memory,
                false,
                "CPU Usage",
            );

            ui.selectable_value(
                &mut self.sort_by_memory,
                true,
                "Memory",
            );
        });

        ui.add_space(16.0);

        let search = self.search.to_lowercase();

        let mut processes: Vec<_> = self
            .data
            .processes
            .iter()
            .filter(|process| {
                process.name.to_lowercase().contains(&search)
                    || process.pid.contains(&search)
            })
            .collect();

        if self.sort_by_memory {
            processes.sort_by(|a, b| b.memory.cmp(&a.memory));
        } else {
            processes.sort_by(|a, b| b.cpu.total_cmp(&a.cpu));
        }

        card(ui, colors, |ui| {
            card_title(
                ui,
                &format!("Running Processes ({})", processes.len()),
                colors,
            );

            egui::Grid::new("process_grid")
                .striped(true)
                .num_columns(4)
                .spacing([30.0, 12.0])
                .min_col_width(85.0)
                .show(ui, |ui| {
                    ui.strong("Process");
                    ui.strong("PID");
                    ui.strong("CPU");
                    ui.strong("Memory");
                    ui.end_row();

                    for process in processes {
                        let name = if process.name.chars().count() > 35 {
                            format!(
                                "{}...",
                                process.name.chars().take(32).collect::<String>()
                            )
                        } else {
                            process.name.clone()
                        };

                        ui.label(name).on_hover_text(&process.name);
                        ui.label(&process.pid);

                        ui.label(
                            egui::RichText::new(format!(
                                "{:.2}%",
                                process.cpu
                            ))
                            .color(if process.cpu > 50.0 {
                                RED
                            } else {
                                BLUE
                            }),
                        );

                        ui.label(format_bytes(process.memory));

                        ui.end_row();
                    }
                });
        });
    }

    fn system(&self, ui: &mut egui::Ui, colors: Palette) {
        let data = &self.data;

        card(ui, colors, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(14.0);

                computer_icon(ui, colors);

                ui.add_space(12.0);

                ui.label(
                    egui::RichText::new(&data.hostname)
                        .size(27.0)
                        .strong()
                        .color(colors.text),
                );

                ui.label(
                    egui::RichText::new(&data.os)
                        .size(15.0)
                        .color(colors.secondary),
                );

                ui.add_space(15.0);
            });
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "About This PC", colors);

            info_row(ui, "Computer Name", &data.hostname, colors);
            info_row(ui, "Manufacturer", &data.manufacturer, colors);
            info_row(ui, "Model", &data.model, colors);
            info_row(ui, "Operating System", &data.os, colors);
            info_row(ui, "Kernel Version", &data.kernel, colors);
            info_row(ui, "Architecture", &data.architecture, colors);
            info_row(ui, "Processor", &data.cpu_name, colors);

            info_row(
                ui,
                "Installed Memory",
                &format_bytes(data.total_memory),
                colors,
            );

            info_row(
                ui,
                "Mounted Storage",
                &format_bytes(data.disk_total()),
                colors,
            );

            info_row(
                ui,
                "System Uptime",
                &format_uptime(data.uptime),
                colors,
            );

            info_row(
                ui,
                "Last Boot",
                &data.boot_time,
                colors,
            );
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "Motherboard & Firmware", colors);

            info_row(
                ui,
                "Board Manufacturer",
                &data.board_vendor,
                colors,
            );

            info_row(
                ui,
                "Motherboard",
                &data.board_name,
                colors,
            );

            info_row(
                ui,
                "BIOS Vendor",
                &data.bios_vendor,
                colors,
            );

            info_row(
                ui,
                "BIOS Version",
                &data.bios_version,
                colors,
            );

            info_row(
                ui,
                "BIOS Date",
                &data.bios_date,
                colors,
            );
        });
    }

    fn settings(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        colors: Palette,
    ) {
        card(ui, colors, |ui| {
            card_title(ui, "Appearance", colors);

            if ui
                .checkbox(&mut self.dark_mode, "Dark Mode")
                .changed()
            {
                apply_theme(ctx, self.dark_mode);
            }

            ui.add_space(14.0);

            ui.checkbox(
                &mut self.fahrenheit,
                "Display temperature in Fahrenheit",
            );

            ui.add_space(14.0);

            if ui
                .checkbox(&mut self.always_on_top, "Always on Top")
                .changed()
            {
                let level = if self.always_on_top {
                    egui::WindowLevel::AlwaysOnTop
                } else {
                    egui::WindowLevel::Normal
                };

                ctx.send_viewport_cmd(
                    egui::ViewportCommand::WindowLevel(level),
                );
            }
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "Monitoring", colors);

            ui.label("Refresh Interval");

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                for seconds in [1_u64, 2, 3, 5, 10] {
                    if ui
                        .selectable_value(
                            &mut self.refresh_rate,
                            seconds,
                            format!("{}s", seconds),
                        )
                        .changed()
                    {
                        self.monitor.set_interval(seconds);
                    }
                }
            });

            ui.add_space(16.0);

            if ui
                .checkbox(&mut self.paused, "Pause Monitoring")
                .changed()
            {
                self.monitor.set_paused(self.paused);
            }

            ui.add_space(12.0);

            if ui.button("Clear Graph History").clicked() {
                self.monitor.clear_history();
                self.data.clear_history();
            }
        });

        ui.add_space(16.0);

        card(ui, colors, |ui| {
            card_title(ui, "About PC INFO", colors);

            info_row(ui, "Application", APP_NAME, colors);
            info_row(ui, "Version", VERSION, colors);
            info_row(ui, "Language", "Rust", colors);
            info_row(ui, "Interface", "egui / eframe", colors);
            info_row(ui, "System Monitoring", "sysinfo", colors);
            info_row(ui, "License", "MIT", colors);
        });
    }
}

impl eframe::App for PcInfo {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        if !self.paused {
            if let Some(snapshot) = self.monitor.latest() {
                self.data = snapshot;
                self.last_update = Instant::now();
            }
        }

        let colors = Palette::new(self.dark_mode);

        self.title_bar(ctx, colors);
        self.sidebar(ctx, colors);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(colors.background)
                    .inner_margin(24.0),
            )
            .show(ctx, |ui| {
                self.header(ui, colors);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if !self.data.ready {
                            ui.vertical_centered(|ui| {
                                ui.add_space(150.0);
                                ui.spinner();
                                ui.add_space(12.0);
                                ui.label("Reading hardware information...");
                            });

                            return;
                        }

                        match self.page {
                            Page::Overview => self.overview(ui, colors),
                            Page::Cpu => self.cpu(ui, colors),
                            Page::Memory => self.memory(ui, colors),
                            Page::Storage => self.storage(ui, colors),
                            Page::Network => self.network(ui, colors),
                            Page::Temperature => {
                                self.temperatures(ui, colors)
                            }
                            Page::Processes => self.processes(ui, colors),
                            Page::System => self.system(ui, colors),
                            Page::Settings => {
                                self.settings(ui, ctx, colors)
                            }
                        }

                        ui.add_space(24.0);
                    });
            });

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
