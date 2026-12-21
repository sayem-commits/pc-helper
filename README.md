# PC INFO

A native desktop system monitoring application written in Rust with a
macOS-inspired interface.

## Features

- Real-time CPU usage
- Individual CPU core monitoring
- CPU frequency
- CPU temperature monitoring
- Physical RAM monitoring
- Virtual memory and swap monitoring
- SSD and HDD information
- Storage capacity and available space
- BIOS and firmware information
- Motherboard information
- Network download and upload speeds
- Network interface information
- Hardware temperature sensors
- Running processes
- Process search
- CPU and memory sorting
- Live activity graphs
- System uptime
- Operating system information
- Dark and light mode
- Adjustable refresh interval
- Celsius and Fahrenheit
- Always-on-top mode
- Pause and resume monitoring
- macOS-style window controls

## Project Structure

```text
PC-INFO/
├── .github/
│   └── workflows/
│       └── build.yml
├── macos/
│   └── Info.plist
├── src/
│   ├── main.rs
│   ├── monitor.rs
│   ├── theme.rs
│   └── widgets.rs
├── Cargo.toml
├── rust-toolchain.toml
├── rustfmt.toml
├── .gitignore
└── README.md
```

## Build Using GitHub Only

1. Create a new GitHub repository.
2. Add all the project files using the structure above.
3. Commit the files to the main branch.
4. Open the Actions tab.
5. Select Build PC INFO.
6. Select Run workflow if a build has not started automatically.
7. Wait for the build jobs to complete.
8. Download the application from Artifacts.

No local Rust installation is required when using GitHub Actions.

## Build Outputs

| Platform | Application |
|----------|-------------|
| Windows | PC-INFO-Windows-x64.exe |
| Linux | PC-INFO-Linux-x64 |
| macOS | PC-INFO-macOS.zip |

## Local Development

```bash
cargo run
```

## Release Build

```bash
cargo build --release
```

## Run Tests

```bash
cargo test
```

## Windows Temperature Monitoring

Windows does not expose CPU temperature through a universally supported
standard system API.

For supported hardware, the application can read temperature sensors
from LibreHardwareMonitor through its WMI provider.

https://github.com/LibreHardwareMonitor/LibreHardwareMonitor

Run LibreHardwareMonitor as administrator and keep it running while
using PC INFO.

The PC INFO application itself is written in Rust.

## Linux Temperature Monitoring

Temperature sensors depend on available kernel hardware monitoring
drivers and permissions.

On Ubuntu or Debian:

```bash
sudo apt install lm-sensors
sudo sensors-detect
sensors
```

## macOS Temperature Monitoring

Sensor availability depends on hardware and operating system support.
Unavailable sensor values are displayed as N/A.

## Storage and ROM

Storage usage represents mounted volumes reported by the operating
system.

Firmware ROM is separate from SSD and HDD storage. BIOS and firmware
information is displayed where available.

## Automatic GitHub Releases

Create and push a version tag such as:

```bash
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions will build the application and publish the release
artifacts.

## Technology

- Rust
- eframe
- egui
- sysinfo
- chrono
- Windows Registry
- Windows WMI
- GitHub Actions

## License

MIT
