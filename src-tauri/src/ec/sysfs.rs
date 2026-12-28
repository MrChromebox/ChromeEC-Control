use super::client::{BatteryStatus, FanReading, TempReading};
use std::fs;
use std::path::{Path, PathBuf};

fn read_trim(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn hwmon_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(entries) = fs::read_dir("/sys/class/hwmon") {
        for entry in entries.flatten() {
            dirs.push(entry.path());
        }
    }
    dirs
}

pub fn temps() -> Vec<TempReading> {
    let mut out = Vec::new();
    for dir in hwmon_dirs() {
        let name = read_trim(dir.join("name")).unwrap_or_else(|| "hwmon".into());
        if name != "cros_ec" && !name.contains("coretemp") && !name.contains("cpu") {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let file = entry.file_name();
                let file = file.to_string_lossy();
                if file.starts_with("temp") && file.ends_with("_input") {
                    if let Some(raw) = read_trim(entry.path()).and_then(|v| v.parse::<i32>().ok()) {
                        let label_name = file.replace("_input", "_label");
                        let label =
                            read_trim(dir.join(label_name)).unwrap_or_else(|| file.to_string());
                        out.push(TempReading {
                            name: format!("{name}:{label}"),
                            celsius: Some((raw / 1000) as i16),
                            status: "ok".into(),
                        });
                    }
                }
            }
        }
    }
    out
}

pub fn fans() -> Vec<FanReading> {
    let mut out = Vec::new();
    for dir in hwmon_dirs() {
        let name = read_trim(dir.join("name")).unwrap_or_default();
        if name != "cros_ec" {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let file = entry.file_name();
                let file = file.to_string_lossy();
                if file.starts_with("fan") && file.ends_with("_input") {
                    let index = file
                        .trim_start_matches("fan")
                        .trim_end_matches("_input")
                        .parse::<u8>()
                        .unwrap_or(1);
                    let rpm = read_trim(entry.path()).and_then(|v| v.parse().ok());
                    let target_rpm = read_trim(dir.join(format!("fan{index}_target")))
                        .and_then(|v| v.parse().ok());
                    out.push(FanReading {
                        index: index.saturating_sub(1),
                        rpm,
                        target_rpm,
                        status: "ok".into(),
                        ..Default::default()
                    });
                }
            }
        }
    }
    out
}

pub fn keyboard_backlight() -> Option<u8> {
    let path = Path::new("/sys/class/leds/chromeos::kbd_backlight");
    let brightness = read_trim(path.join("brightness"))?.parse::<u32>().ok()?;
    let max = read_trim(path.join("max_brightness"))
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(100)
        .max(1);
    Some(((brightness * 100) / max) as u8)
}

pub fn battery() -> BatteryStatus {
    let mut status = BatteryStatus::default();
    let bat = Path::new("/sys/class/power_supply/BAT0");
    let ac = Path::new("/sys/class/power_supply/AC");
    if bat.exists() {
        status.present = true;
        status.soc = read_trim(bat.join("capacity"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        status.voltage_mv = read_trim(bat.join("voltage_now"))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000)
            .unwrap_or(0);
        status.current_ma = read_trim(bat.join("current_now"))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000);
        status.remaining_mah = read_trim(bat.join("charge_now"))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000);
        status.full_charge_mah = read_trim(bat.join("charge_full"))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000);
        status.design_capacity_mah = read_trim(bat.join("charge_full_design"))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000);
        status.design_voltage_mv = read_trim(bat.join("voltage_min_design"))
            .or_else(|| read_trim(bat.join("voltage_max_design")))
            .and_then(|v| v.parse::<i32>().ok())
            .map(|v| v / 1000);
        status.cycle_count = read_trim(bat.join("cycle_count")).and_then(|v| v.parse().ok());
        status.manufacturer = read_trim(bat.join("manufacturer")).unwrap_or_default();
        status.model = read_trim(bat.join("model_name")).unwrap_or_default();
        status.serial = read_trim(bat.join("serial_number")).unwrap_or_default();
        status.chemistry = read_trim(bat.join("technology")).unwrap_or_default();
        status.state = read_trim(bat.join("status"))
            .unwrap_or_default()
            .to_lowercase();
    }
    if ac.exists() {
        status.ac = read_trim(ac.join("online")).as_deref() == Some("1");
    } else if Path::new("/sys/class/power_supply/ACAD").exists() {
        status.ac = read_trim("/sys/class/power_supply/ACAD/online").as_deref() == Some("1");
    }
    status
}
