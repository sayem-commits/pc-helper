use chrono::{DateTime, Local};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::{Components, Disks, Networks, System};

const HISTORY_SIZE: usize = 60;

#[derive(Clone, Default)]
pub struct CoreInfo {
    pub usage: f32,
    pub frequency: u64,
}

#[derive(Clone, Default)]
pub struct DiskInfo {
    pub name: String,
    pub mount: String,
    pub filesystem: String,
    pub kind: String,
    pub total: u64,
    pub available: u64,
    pub removable: bool,
}

#[derive(Clone, Default)]
pub struct NetworkInfo {
    pub name: String,
    pub mac: String,
    pub download: f64,
    pub upload: f64,
    pub received: u64,
    pub transmitted: u64,
}

#[derive(Clone, Default)]
pub struct SensorInfo {
    pub name: String,
    pub temperature: f32,
}

#[derive(Clone, Default)]
pub struct ProcessInfo {
    pub pid: String,
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
}

#[derive(Clone, Default)]
pub struct Snapshot {
    pub ready: bool,

    pub hostname: String,
    pub os: String,
    pub kernel: String,
    pub architecture: String,
    pub uptime: u64,
    pub boot_time: String,

    pub manufacturer: String,
    pub model: String,
    pub board_vendor: String,
    pub board_name: String,
    pub bios_vendor: String,
    pub bios_version: String,
    pub bios_date: String,

    pub cpu_name: String,
    pub cpu_vendor: String,
    pub cpu_usage: f32,
    pub frequency: u64,
    pub logical_cores: usize,
    pub physical_cores: usize,
    pub cpu_temperature: Option<f32>,
    pub cores: Vec<CoreInfo>,

    pub total_memory: u64,
    pub used_memory: u64,
    pub free_memory: u64,
    pub available_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,

    pub download_speed: f64,
    pub upload_speed: f64,
    pub total_download: u64,
    pub total_upload: u64,

    pub disks: Vec<DiskInfo>,
    pub networks: Vec<NetworkInfo>,
    pub sensors: Vec<SensorInfo>,
    pub processes: Vec<ProcessInfo>,

    pub cpu_history: Vec<f32>,
    pub memory_history: Vec<f32>,
    pub download_history: Vec<f32>,
    pub upload_history: Vec<f32>,
    pub temperature_history: Vec<f32>,
}

impl Snapshot {
    pub fn memory_percent(&self) -> f32 {
        if self.total_memory == 0 {
            0.0
        } else {
            self.used_memory as f32 / self.total_memory as f32 * 100.0
        }
    }

    pub fn disk_total(&self) -> u64 {
        self.disks
            .iter()
            .fold(0_u64, |total, disk| {
                total.saturating_add(disk.total)
            })
    }

    pub fn disk_used(&self) -> u64 {
        self.disks
            .iter()
            .fold(0_u64, |total, disk| {
                total.saturating_add(
                    disk.total.saturating_sub(disk.available),
                )
            })
    }

    pub fn clear_history(&mut self) {
        self.cpu_history.clear();
        self.memory_history.clear();
        self.download_history.clear();
        self.upload_history.clear();
        self.temperature_history.clear();
    }
}

pub struct Monitor {
    snapshot: Arc<Mutex<Option<Snapshot>>>,
    interval: Arc<AtomicU64>,
    paused: Arc<AtomicBool>,
    clear: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
}

impl Monitor {
    pub fn new() -> Self {
        let snapshot = Arc::new(Mutex::new(None));
        let interval = Arc::new(AtomicU64::new(1));
        let paused = Arc::new(AtomicBool::new(false));
        let clear = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));

        let output = Arc::clone(&snapshot);
        let refresh_interval = Arc::clone(&interval);
        let pause_monitor = Arc::clone(&paused);
        let clear_history = Arc::clone(&clear);
        let is_running = Arc::clone(&running);

        thread::spawn(move || {
            let mut system = System::new_all();
            let mut disks = Disks::new_with_refreshed_list();
            let mut networks = Networks::new_with_refreshed_list();
            let mut components = Components::new_with_refreshed_list();

            let mut data = Snapshot::default();

            read_static_information(&mut data);

            let mut last_network_refresh = Instant::now();
            let mut last_device_refresh = Instant::now();

            #[cfg(target_os = "windows")]
            let mut windows_sensors = WindowsSensors::new();

            thread::sleep(Duration::from_millis(350));

            while is_running.load(Ordering::Relaxed) {
                if clear_history.swap(false, Ordering::Relaxed) {
                    data.clear_history();

                    if let Ok(mut latest) = output.lock() {
                        *latest = None;
                    }
                }

                if pause_monitor.load(Ordering::Relaxed) {
                    thread::sleep(Duration::from_millis(150));
                    continue;
                }

                let refresh_started = Instant::now();

                system.refresh_all();

                if last_device_refresh.elapsed() >= Duration::from_secs(30) {
                    disks.refresh_list();
                    networks.refresh_list();

                    components = Components::new_with_refreshed_list();

                    last_device_refresh = Instant::now();
                }

                disks.refresh();
                networks.refresh();
                components.refresh();

                let network_elapsed = last_network_refresh
                    .elapsed()
                    .as_secs_f64()
                    .max(0.01);

                last_network_refresh = Instant::now();

                data.uptime = System::uptime();

                data.cpu_usage = system
                    .global_cpu_info()
                    .cpu_usage()
                    .clamp(0.0, 100.0);

                data.logical_cores = system.cpus().len();

                data.physical_cores = system
                    .physical_core_count()
                    .unwrap_or(data.logical_cores);

                if let Some(cpu) = system.cpus().first() {
                    data.cpu_name = cpu.brand().trim().to_owned();
                    data.cpu_vendor = cpu.vendor_id().to_owned();

                    if data.cpu_name.is_empty() {
                        data.cpu_name = "Unknown Processor".to_owned();
                    }
                }

                data.cores = system
                    .cpus()
                    .iter()
                    .map(|cpu| CoreInfo {
                        usage: cpu.cpu_usage().clamp(0.0, 100.0),
                        frequency: cpu.frequency(),
                    })
                    .collect();

                data.frequency = if data.cores.is_empty() {
                    0
                } else {
                    data.cores
                        .iter()
                        .map(|core| core.frequency)
                        .sum::<u64>()
                        / data.cores.len() as u64
                };

                data.total_memory = system.total_memory();
                data.used_memory = system.used_memory();
                data.free_memory = system.free_memory();
                data.available_memory = system.available_memory();

                data.total_swap = system.total_swap();
                data.used_swap = system.used_swap();

                data.disks = disks
                    .iter()
                    .filter(|disk| disk.total_space() > 0)
                    .map(|disk| {
                        let mut name =
                            disk.name().to_string_lossy().to_string();

                        if name.is_empty() {
                            name = "Local Disk".to_owned();
                        }

                        DiskInfo {
                            name,
                            mount: disk
                                .mount_point()
                                .to_string_lossy()
                                .to_string(),
                            filesystem: disk
                                .file_system()
                                .to_string_lossy()
                                .to_string(),
                            kind: format!("{:?}", disk.kind()),
                            total: disk.total_space(),
                            available: disk.available_space(),
                            removable: disk.is_removable(),
                        }
                    })
                    .collect();

                data.download_speed = 0.0;
                data.upload_speed = 0.0;
                data.total_download = 0;
                data.total_upload = 0;
                data.networks.clear();

                for (name, network) in networks.iter() {
                    let download =
                        network.received() as f64 / network_elapsed;

                    let upload =
                        network.transmitted() as f64 / network_elapsed;

                    data.download_speed += download;
                    data.upload_speed += upload;

                    data.total_download = data
                        .total_download
                        .saturating_add(network.total_received());

                    data.total_upload = data
                        .total_upload
                        .saturating_add(network.total_transmitted());

                    data.networks.push(NetworkInfo {
                        name: name.clone(),
                        mac: network.mac_address().to_string(),
                        download,
                        upload,
                        received: network.total_received(),
                        transmitted: network.total_transmitted(),
                    });
                }

                data.networks.sort_by(|a, b| {
                    (b.download + b.upload)
                        .total_cmp(&(a.download + a.upload))
                });

                data.sensors = components
                    .iter()
                    .filter_map(|component| {
                        let temperature = component.temperature();

                        if valid_temperature(temperature) {
                            Some(SensorInfo {
                                name: component.label().to_owned(),
                                temperature,
                            })
                        } else {
                            None
                        }
                    })
                    .collect();

                #[cfg(target_os = "windows")]
                {
                    data.sensors.extend(windows_sensors.read());
                }

                data.cpu_temperature = find_cpu_temperature(
                    &data.sensors,
                );

                let logical_cores = data.logical_cores.max(1) as f32;

                data.processes = system
                    .processes()
                    .iter()
                    .map(|(pid, process)| ProcessInfo {
                        pid: pid.to_string(),
                        name: process.name().to_owned(),
                        cpu: (process.cpu_usage() / logical_cores)
                            .clamp(0.0, 100.0),
                        memory: process.memory(),
                    })
                    .collect();

                let memory_percentage = data.memory_percent();

                push_history(
                    &mut data.cpu_history,
                    data.cpu_usage,
                );

                push_history(
                    &mut data.memory_history,
                    memory_percentage,
                );

                push_history(
                    &mut data.download_history,
                    data.download_speed as f32,
                );

                push_history(
                    &mut data.upload_history,
                    data.upload_speed as f32,
                );

                if let Some(temperature) = data.cpu_temperature {
                    push_history(
                        &mut data.temperature_history,
                        temperature,
                    );
                }

                data.ready = true;

                if let Ok(mut latest) = output.lock() {
                    *latest = Some(data.clone());
                }

                loop {
                    if !is_running.load(Ordering::Relaxed)
                        || pause_monitor.load(Ordering::Relaxed)
                        || clear_history.load(Ordering::Relaxed)
                    {
                        break;
                    }

                    let interval = Duration::from_secs(
                        refresh_interval.load(Ordering::Relaxed),
                    );

                    if refresh_started.elapsed() >= interval {
                        break;
                    }

                    thread::sleep(Duration::from_millis(50));
                }
            }
        });

        Self {
            snapshot,
            interval,
            paused,
            clear,
            running,
        }
    }

    pub fn latest(&self) -> Option<Snapshot> {
        self.snapshot.lock().ok()?.take()
    }

    pub fn set_interval(&self, seconds: u64) {
        self.interval.store(
            seconds.clamp(1, 60),
            Ordering::Relaxed,
        );
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
    }

    pub fn clear_history(&self) {
        self.clear.store(true, Ordering::Relaxed);
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

fn push_history(history: &mut Vec<f32>, value: f32) {
    if !value.is_finite() {
        return;
    }

    if history.len() >= HISTORY_SIZE {
        history.remove(0);
    }

    history.push(value);
}

fn valid_temperature(temperature: f32) -> bool {
    temperature.is_finite()
        && temperature > 0.0
        && temperature < 150.0
}

fn find_cpu_temperature(sensors: &[SensorInfo]) -> Option<f32> {
    let priority = [
        "cpu package",
        "package id",
        "tctl",
        "tdie",
        "cpu die",
        "cpu core",
        "coretemp",
        "k10temp",
        "cpu",
        "core ",
    ];

    for keyword in priority {
        let temperature = sensors
            .iter()
            .filter(|sensor| {
                let label = sensor.name.to_lowercase();

                label.contains(keyword)
                    && !label.contains("gpu")
                    && !label.contains("ssd")
                    && !label.contains("nvme")
            })
            .map(|sensor| sensor.temperature)
            .filter(|value| valid_temperature(*value))
            .max_by(|a, b| a.total_cmp(b));

        if temperature.is_some() {
            return temperature;
        }
    }

    None
}

fn read_static_information(data: &mut Snapshot) {
    data.hostname = System::host_name()
        .unwrap_or_else(|| "Unknown Computer".to_owned());

    data.os = System::long_os_version()
        .or_else(System::name)
        .unwrap_or_else(|| "Unknown OS".to_owned());

    data.kernel = System::kernel_version()
        .unwrap_or_else(|| "Unknown".to_owned());

    data.architecture = std::env::consts::ARCH.to_owned();

    data.boot_time = DateTime::from_timestamp(
        System::boot_time() as i64,
        0,
    )
    .map(|time| {
        time.with_timezone(&Local)
            .format("%d %B %Y, %H:%M:%S")
            .to_string()
    })
    .unwrap_or_else(|| "Unknown".to_owned());

    data.manufacturer = "Not available".to_owned();
    data.model = "Not available".to_owned();
    data.board_vendor = "Not available".to_owned();
    data.board_name = "Not available".to_owned();
    data.bios_vendor = "Not available".to_owned();
    data.bios_version = "Not available".to_owned();
    data.bios_date = "Not available".to_owned();

    #[cfg(target_os = "windows")]
    read_windows_hardware(data);

    #[cfg(target_os = "linux")]
    read_linux_hardware(data);

    #[cfg(target_os = "macos")]
    {
        data.manufacturer = "Apple".to_owned();
        data.board_vendor = "Apple".to_owned();
    }
}

#[cfg(target_os = "linux")]
fn read_linux_hardware(data: &mut Snapshot) {
    fn read_dmi(name: &str) -> String {
        let path = format!("/sys/class/dmi/id/{}", name);

        std::fs::read_to_string(path)
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "Not available".to_owned())
    }

    data.manufacturer = read_dmi("sys_vendor");
    data.model = read_dmi("product_name");
    data.board_vendor = read_dmi("board_vendor");
    data.board_name = read_dmi("board_name");
    data.bios_vendor = read_dmi("bios_vendor");
    data.bios_version = read_dmi("bios_version");
    data.bios_date = read_dmi("bios_date");
}

#[cfg(target_os = "windows")]
fn read_windows_hardware(data: &mut Snapshot) {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let local_machine = RegKey::predef(HKEY_LOCAL_MACHINE);

    let Ok(bios) = local_machine.open_subkey(
        r"HARDWARE\DESCRIPTION\System\BIOS",
    ) else {
        return;
    };

    let read = |name: &str| -> String {
        bios.get_value::<String, _>(name)
            .unwrap_or_else(|_| "Not available".to_owned())
    };

    data.manufacturer = read("SystemManufacturer");
    data.model = read("SystemProductName");
    data.board_vendor = read("BaseBoardManufacturer");
    data.board_name = read("BaseBoardProduct");
    data.bios_vendor = read("BIOSVendor");
    data.bios_version = read("BIOSVersion");
    data.bios_date = read("BIOSReleaseDate");
}

#[cfg(target_os = "windows")]
struct WindowsSensors {
    connection: Option<wmi::WMIConnection>,
    last_attempt: Option<Instant>,
}

#[cfg(target_os = "windows")]
#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "PascalCase")]
struct WmiSensor {
    name: String,
    value: Option<f64>,
    identifier: String,
}

#[cfg(target_os = "windows")]
impl WindowsSensors {
    fn new() -> Self {
        Self {
            connection: None,
            last_attempt: None,
        }
    }

    fn connect(&mut self) {
        use wmi::{COMLibrary, WMIConnection};

        if self
            .last_attempt
            .is_some_and(|time| time.elapsed() < Duration::from_secs(15))
        {
            return;
        }

        self.last_attempt = Some(Instant::now());

        let Ok(com) = COMLibrary::new() else {
            return;
        };

        self.connection = WMIConnection::with_namespace_path(
            r"ROOT\LibreHardwareMonitor",
            com.into(),
        )
        .ok();
    }

    fn read(&mut self) -> Vec<SensorInfo> {
        if self.connection.is_none() {
            self.connect();
        }

        let Some(connection) = self.connection.as_ref() else {
            return Vec::new();
        };

        let query = "SELECT Name, Value, Identifier FROM Sensor \
                     WHERE SensorType = 'Temperature'";

        let results: Result<Vec<WmiSensor>, _> =
            connection.raw_query(query);

        match results {
            Ok(sensors) => sensors
                .into_iter()
                .filter_map(|sensor| {
                    let temperature = sensor.value? as f32;

                    if !valid_temperature(temperature) {
                        return None;
                    }

                    let identifier = sensor.identifier.to_lowercase();

                    let name = if identifier.contains("cpu")
                        && !sensor.name.to_lowercase().contains("cpu")
                    {
                        format!("CPU {}", sensor.name)
                    } else if identifier.contains("gpu")
                        && !sensor.name.to_lowercase().contains("gpu")
                    {
                        format!("GPU {}", sensor.name)
                    } else {
                        sensor.name
                    };

                    Some(SensorInfo {
                        name,
                        temperature,
                    })
                })
                .collect(),

            Err(_) => {
                self.connection = None;
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_is_limited() {
        let mut history = Vec::new();

        for value in 0..100 {
            push_history(&mut history, value as f32);
        }

        assert_eq!(history.len(), HISTORY_SIZE);
        assert_eq!(history[0], 40.0);
        assert_eq!(history[59], 99.0);
    }

    #[test]
    fn detects_cpu_package_temperature() {
        let sensors = vec![
            SensorInfo {
                name: "GPU Core".to_owned(),
                temperature: 85.0,
            },
            SensorInfo {
                name: "CPU Package".to_owned(),
                temperature: 53.5,
            },
        ];

        assert_eq!(find_cpu_temperature(&sensors), Some(53.5));
    }

    #[test]
    fn does_not_use_gpu_as_cpu_temperature() {
        let sensors = vec![SensorInfo {
            name: "GPU Core".to_owned(),
            temperature: 70.0,
        }];

        assert_eq!(find_cpu_temperature(&sensors), None);
    }

    #[test]
    fn memory_percentage_handles_zero() {
        let data = Snapshot::default();
        assert_eq!(data.memory_percent(), 0.0);
    }

    #[test]
    fn memory_percentage_is_correct() {
        let data = Snapshot {
            total_memory: 16000,
            used_memory: 8000,
            ..Default::default()
        };

        assert_eq!(data.memory_percent(), 50.0);
    }
}
