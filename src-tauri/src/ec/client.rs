use super::proto::*;
use crate::execute;
use serde::{Deserialize, Serialize};

#[cfg(target_os = "linux")]
use super::linux::LinuxEc;
#[cfg(windows)]
use super::windows::WindowsEc;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct TempReading {
    pub name: String,
    pub celsius: Option<i16>,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct FanReading {
    pub index: u8,
    pub rpm: Option<u16>,
    pub target_rpm: Option<u32>,
    pub duty: Option<u8>,
    pub auto: Option<bool>,
    pub mode: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct ChargeControl {
    pub supported: bool,
    pub version: u8,
    pub mode: String,
    pub sustain_enabled: bool,
    pub lower: i8,
    pub upper: i8,
    pub flags: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct BatteryStatus {
    pub present: bool,
    pub ac: bool,
    pub soc: i32,
    pub voltage_mv: i32,
    pub current_ma: Option<i32>,
    pub charger_current_ma: Option<i32>,
    pub adapter_watts: Option<u8>,
    /// Measured input voltage from the active charge port, in mV.
    pub adapter_voltage_mv: Option<u16>,
    /// "barrel jack" or "USB-PD" when a charge port is sinking.
    pub adapter_type: String,
    pub remaining_mah: Option<i32>,
    pub full_charge_mah: Option<i32>,
    pub design_capacity_mah: Option<i32>,
    pub design_voltage_mv: Option<i32>,
    pub cycle_count: Option<u32>,
    pub manufacturer: String,
    pub model: String,
    pub serial: String,
    pub chemistry: String,
    pub state: String,
    /// Chrome display SoC in tenths of a percent. 1000 is 100.0%.
    pub display_soc: Option<i16>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct UsbPortStatus {
    pub port: u8,
    pub connected: bool,
    pub power_role: String,
    pub data_role: String,
    pub tc_state: String,
    pub voltage_mv: u16,
    pub current_ma: u16,
    pub max_power_mw: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct CbiEntry {
    pub tag: u32,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Capabilities {
    pub connected: bool,
    pub transport: String,
    pub board: String,
    pub version_ro: String,
    pub version_rw: String,
    pub current_image: String,
    pub chip: String,
    pub fans: bool,
    pub fan_count: u8,
    /// EC has a keyboard controller. Separate from backlight and RGB.
    pub keyboard: bool,
    pub keyboard_backlight: bool,
    pub rgb: bool,
    pub rgb_type: String,
    pub battery: bool,
    pub charger: bool,
    pub usb_pd: bool,
    pub led: bool,
    pub lightbar: bool,
    pub thermal: bool,
    pub charge_control: bool,
    pub charge_control_version: u8,
    pub charge_current_limit: bool,
    pub charge_current_limit_version: u8,
    pub activity_light: bool,
    pub fan_rpm_control: bool,
    pub fan_duty_control: bool,
    pub top_row_control: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct StatusSnapshot {
    pub temps: Vec<TempReading>,
    pub max_temp: Option<i16>,
    pub fans: Vec<FanReading>,
    pub keyboard_backlight: Option<u8>,
    /// "vivaldi" or "fn" when the EC top-row toggle is present.
    pub top_row_mode: Option<String>,
    pub battery: BatteryStatus,
    pub charge: ChargeControl,
}

pub enum Transport {
    #[cfg(target_os = "linux")]
    Linux(LinuxEc),
    #[cfg(windows)]
    Windows(WindowsEc),
    Ectool,
}

pub struct EcClient {
    pub transport: Transport,
}

impl EcClient {
    pub fn connect() -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        {
            if let Ok(dev) = LinuxEc::open() {
                let client = Self {
                    transport: Transport::Linux(dev),
                };
                if client.alive() {
                    return Ok(client);
                }
            }
        }
        #[cfg(windows)]
        {
            if let Ok(dev) = WindowsEc::open() {
                let client = Self {
                    transport: Transport::Windows(dev),
                };
                if client.alive() {
                    return Ok(client);
                }
            }
        }
        let client = Self {
            transport: Transport::Ectool,
        };
        client.hello()?;
        Ok(client)
    }

    pub fn alive(&self) -> bool {
        self.hello().is_ok() || self.version_ok()
    }

    fn is_native(&self) -> bool {
        match &self.transport {
            #[cfg(target_os = "linux")]
            Transport::Linux(_) => true,
            #[cfg(windows)]
            Transport::Windows(_) => true,
            Transport::Ectool => false,
        }
    }

    fn cmd(
        &self,
        version: u32,
        command: u16,
        out: &[u8],
        insize: usize,
    ) -> Result<Vec<u8>, String> {
        if !command_allowed(command) {
            return Err("Forbidden EC command".into());
        }
        match &self.transport {
            #[cfg(target_os = "linux")]
            Transport::Linux(dev) => dev.command(version, command, out, insize),
            #[cfg(windows)]
            Transport::Windows(dev) => dev.command(version, command, out, insize),
            Transport::Ectool => Err("Raw host commands require the native transport".into()),
        }
    }

    fn memmap(&self, offset: u8, size: u8) -> Result<Vec<u8>, String> {
        match &self.transport {
            #[cfg(target_os = "linux")]
            Transport::Linux(dev) => dev.read_memmap(offset, size),
            #[cfg(windows)]
            Transport::Windows(dev) => dev.read_memmap(offset, size),
            Transport::Ectool => Err("memmap requires native transport".into()),
        }
    }

    fn cmd_versions(&self, command: u16) -> u32 {
        let params = EcParamsGetCmdVersionsV1 { cmd: command };
        if let Some(mask) = self
            .cmd(
                1,
                EC_CMD_GET_CMD_VERSIONS,
                as_bytes(&params),
                std::mem::size_of::<EcResponseGetCmdVersions>(),
            )
            .ok()
            .and_then(|bytes| from_bytes::<EcResponseGetCmdVersions>(&bytes).ok())
            .map(|resp| resp.version_mask)
        {
            if mask != 0 {
                return mask;
            }
        }
        // Haswell-era firmware such as Wolf only implements GET_CMD_VERSIONS v0
        // with an 8-bit command number.
        if command > 0xff {
            return 0;
        }
        self.cmd(
            0,
            EC_CMD_GET_CMD_VERSIONS,
            &[command as u8],
            std::mem::size_of::<EcResponseGetCmdVersions>(),
        )
        .ok()
        .and_then(|bytes| from_bytes::<EcResponseGetCmdVersions>(&bytes).ok())
        .map(|resp| resp.version_mask)
        .unwrap_or(0)
    }

    fn highest_version(&self, command: u16, max: u32) -> Option<u32> {
        let mask = self.cmd_versions(command);
        (0..=max).rev().find(|ver| version_supported(mask, *ver))
    }

    pub fn hello(&self) -> Result<(), String> {
        if self.is_native() {
            let mut last = String::from("EC hello failed");
            for _ in 0..3 {
                match self.hello_once() {
                    Ok(()) => return Ok(()),
                    Err(err) => last = err,
                }
            }
            if self.version_ok() {
                Ok(())
            } else {
                Err(last)
            }
        } else {
            ectool_hello()
        }
    }

    fn hello_once(&self) -> Result<(), String> {
        let params = EcParamsHello {
            in_data: 0xa0b0c0d0,
        };
        let bytes = self.cmd(
            0,
            EC_CMD_HELLO,
            as_bytes(&params),
            std::mem::size_of::<EcResponseHello>(),
        )?;
        let resp: EcResponseHello = from_bytes(&bytes)?;
        if resp.out_data == 0xa0b0c0d0u32.wrapping_add(0x01020304) {
            Ok(())
        } else {
            Err("EC hello mismatch".into())
        }
    }

    fn version_ok(&self) -> bool {
        self.cmd(
            0,
            EC_CMD_GET_VERSION,
            &[],
            std::mem::size_of::<EcResponseGetVersion>(),
        )
        .ok()
        .and_then(|bytes| from_bytes::<EcResponseGetVersion>(&bytes).ok())
        .map(|ver| {
            !c_string(&ver.version_string_ro).is_empty()
                || !c_string(&ver.version_string_rw).is_empty()
        })
        .unwrap_or(false)
    }

    pub fn transport_name(&self) -> &'static str {
        match &self.transport {
            #[cfg(target_os = "linux")]
            Transport::Linux(_) => "linux-cros-ec",
            #[cfg(windows)]
            Transport::Windows(_) => "windows-cros-ec",
            Transport::Ectool => "ectool",
        }
    }

    pub fn probe(&self) -> Capabilities {
        let mut caps = Capabilities {
            connected: self.alive(),
            transport: self.transport_name().into(),
            board: board_name(),
            activity_light: crate::activity_light::present(),
            ..Default::default()
        };
        if !caps.connected {
            return caps;
        }

        match &self.transport {
            _ if self.is_native() => {
                self.fill_identity(&mut caps);
                // GET_FEATURES is authoritative when the EC returns a bitmap.
                // Shared firmware can keep a host command for SKUs that lack
                // the device, so a clear bit hides fans or keyboard backlight.
                // Fall back to the command only when GET_FEATURES is missing.
                let features = self.get_features();
                caps.fans = self.feature_or(features, EC_FEATURE_PWM_FAN, || self.fan_supported());
                caps.keyboard =
                    self.feature_or(features, EC_FEATURE_KEYB, || self.keyboard_supported());
                caps.keyboard_backlight =
                    self.feature_or(features, EC_FEATURE_PWM_KEYB, || self.backlight_supported());
                caps.lightbar = self.feature_or(features, EC_FEATURE_LIGHTBAR, || {
                    self.command_supported(EC_CMD_LIGHTBAR_CMD)
                        || self
                            .cmd(0, EC_CMD_LIGHTBAR_CMD, &[LIGHTBAR_CMD_VERSION], 8)
                            .is_ok()
                        || self
                            .cmd(0, EC_CMD_LIGHTBAR_CMD, &[LIGHTBAR_CMD_GET_BRIGHTNESS], 1)
                            .is_ok()
                });
                caps.led = self.feature_or(features, EC_FEATURE_LED, || {
                    if self.command_supported(EC_CMD_LED_CONTROL) {
                        return true;
                    }
                    let params = EcParamsLedControl {
                        led_id: EC_LED_ID_POWER,
                        flags: EC_LED_FLAG_QUERY,
                        brightness: [0; EC_LED_COLOR_COUNT],
                    };
                    self.cmd(1, EC_CMD_LED_CONTROL, as_bytes(&params), EC_LED_COLOR_COUNT)
                        .is_ok()
                        || self
                            .cmd(0, EC_CMD_LED_CONTROL, as_bytes(&params), EC_LED_COLOR_COUNT)
                            .is_ok()
                });
                caps.thermal = self.feature_or(features, EC_FEATURE_THERMAL, || {
                    self.command_supported(EC_CMD_TEMP_SENSOR_GET_INFO)
                        || !self.temps_native().is_empty()
                });
                caps.charger = self.feature_or(features, EC_FEATURE_CHARGER, || {
                    self.command_supported(EC_CMD_POWER_INFO)
                        || self.command_supported(EC_CMD_CHARGE_STATE)
                        || self.command_supported(EC_CMD_USB_PD_POWER_INFO)
                        || self.command_supported(EC_CMD_CHARGE_PORT_COUNT)
                        || self.charge_state_ok()
                });
                caps.battery = self.feature_or(features, EC_FEATURE_BATTERY, || {
                    self.command_supported(EC_CMD_CHARGE_STATE) || self.charge_state_ok()
                });
                // ChromeOS device USB-C ports imply PD. Presence comes from
                // EC_CMD_USB_PD_PORTS so the USB-C page can appear when
                // the EC reports at least one port.
                caps.usb_pd = self.pd_port_count() > 0;
                if let Ok(bytes) = self.cmd(0, EC_CMD_RGBKBD, &[EC_RGBKBD_SUBCMD_GET_CONFIG], 1) {
                    let rgb_type = bytes.first().copied().unwrap_or(0);
                    if rgb_type != EC_RGBKBD_TYPE_UNKNOWN {
                        caps.rgb = true;
                        caps.rgb_type = rgb_type_name(rgb_type);
                    }
                }
                if let Some(ver) = self.highest_version(EC_CMD_CHARGE_CONTROL, 3) {
                    caps.charge_control = ver >= 1;
                    caps.charge_control_version = ver as u8;
                } else if self.charge_control_get_ok(1) {
                    // GET_CMD_VERSIONS can fail on a busy probe. A v1 GET still
                    // means charge mode exists; sustainer/limits need v2 from
                    // the version mask.
                    caps.charge_control = true;
                    caps.charge_control_version = 1;
                }
                if let Some(ver) = self.highest_version(EC_CMD_CHARGE_CURRENT_LIMIT, 1) {
                    caps.charge_current_limit = true;
                    caps.charge_current_limit_version = ver as u8;
                }
                if caps.keyboard_backlight || caps.rgb {
                    caps.keyboard = true;
                }
            }
            Transport::Ectool => {
                if let Ok(text) = execute::run_ectool(&["version"]) {
                    caps.version_ro = capture_line(&text, "RO version:");
                    caps.version_rw = capture_line(&text, "RW version:");
                    caps.current_image = capture_line(&text, "Firmware copy:");
                }
                if let Ok(text) = execute::run_ectool(&["chipinfo"]) {
                    caps.chip = text.replace('\n', " ");
                }
                caps.fans = execute::run_ectool(&["pwmgetfanrpm", "all"])
                    .map(|t| t.contains("Fan"))
                    .unwrap_or(false);
                caps.keyboard_backlight = execute::run_ectool(&["pwmgetkblight"])
                    .map(|t| {
                        t.to_lowercase().contains("percent")
                            || t.to_lowercase().contains("disabled")
                    })
                    .unwrap_or(false);
                if let Ok(text) = execute::run_ectool(&["rgbkbd", "getconfig"]) {
                    let rgb_type = text.split(':').nth(1).unwrap_or("").trim().to_string();
                    if !rgb_type.is_empty() && !rgb_type.eq_ignore_ascii_case("unknown") {
                        caps.rgb = true;
                        caps.rgb_type = rgb_type;
                    }
                }
                caps.battery = execute::run_ectool(&["battery"]).is_ok();
                caps.charger = caps.battery;
                caps.usb_pd = execute::run_ectool(&["pdports"])
                    .map(|t| t.to_lowercase().contains("port"))
                    .unwrap_or_else(|_| execute::run_ectool(&["pdlog"]).is_ok());
                caps.thermal = true;
                if let Ok(text) = execute::run_ectool(&["chargecontrol"]) {
                    caps.charge_control = text.to_lowercase().contains("charge mode");
                    caps.charge_control_version = if text.contains('~') { 2 } else { 1 };
                }
                caps.keyboard = caps.keyboard_backlight || caps.rgb;
                if execute::run_ectool(&["toprow"]).is_ok() {
                    caps.keyboard = true;
                }
            }
            _ => unreachable!("native transport is handled above"),
        }
        caps.fan_count = self.fans().len() as u8;
        if !caps.fans && caps.fan_count > 0 && (!self.is_native() || self.get_features().is_none())
        {
            caps.fans = true;
        }
        if caps.fans {
            if self.is_native() {
                caps.fan_rpm_control = self.command_supported(EC_CMD_PWM_SET_FAN_TARGET_RPM);
                caps.fan_duty_control = self.command_supported(EC_CMD_PWM_SET_FAN_DUTY);
            } else {
                caps.fan_rpm_control = true;
                caps.fan_duty_control = true;
            }
        }
        // GET succeeds only when the EC has Vivaldi and the top-row command.
        caps.top_row_control = self.top_row_mode().is_some();
        if caps.top_row_control {
            caps.keyboard = true;
        }
        caps
    }

    pub fn fill_identity(&self, caps: &mut Capabilities) {
        for _ in 0..3 {
            if let Ok(bytes) = self.cmd(
                0,
                EC_CMD_GET_VERSION,
                &[],
                std::mem::size_of::<EcResponseGetVersion>(),
            ) {
                if let Ok(ver) = from_bytes::<EcResponseGetVersion>(&bytes) {
                    caps.version_ro = c_string(&ver.version_string_ro);
                    caps.version_rw = c_string(&ver.version_string_rw);
                    caps.current_image = match ver.current_image {
                        1 => "RO".into(),
                        2 => "RW".into(),
                        other => format!("image {other}"),
                    };
                    if !caps.version_ro.is_empty() || !caps.version_rw.is_empty() {
                        break;
                    }
                }
            }
        }
        for _ in 0..3 {
            if let Ok(bytes) = self.cmd(
                0,
                EC_CMD_GET_CHIP_INFO,
                &[],
                std::mem::size_of::<EcResponseChipInfo>(),
            ) {
                if let Ok(chip) = from_bytes::<EcResponseChipInfo>(&bytes) {
                    caps.chip = format!(
                        "{} {} {}",
                        c_string(&chip.vendor),
                        c_string(&chip.name),
                        c_string(&chip.revision)
                    )
                    .trim()
                    .to_string();
                    if !caps.chip.is_empty() {
                        break;
                    }
                }
            }
        }
    }

    fn get_features(&self) -> Option<[u32; 2]> {
        self.cmd(
            0,
            EC_CMD_GET_FEATURES,
            &[],
            std::mem::size_of::<EcResponseGetFeatures>(),
        )
        .ok()
        .and_then(|bytes| from_bytes::<EcResponseGetFeatures>(&bytes).ok())
        .map(|feat| feat.flags)
    }

    fn feature_or(
        &self,
        features: Option<[u32; 2]>,
        bit: u8,
        fallback: impl FnOnce() -> bool,
    ) -> bool {
        match features {
            Some(_) => feature_or_command(features, bit, false),
            None => fallback(),
        }
    }

    /// GET_CMD_VERSIONS reports a command the EC actually registered.
    /// Version 0 only names commands below 0x100, so try it when v1 is absent.
    fn command_supported(&self, command: u16) -> bool {
        if self.cmd_versions(command) != 0 {
            return true;
        }
        if command > 0xff {
            return false;
        }
        self.cmd(
            0,
            EC_CMD_GET_CMD_VERSIONS,
            &[command as u8],
            std::mem::size_of::<EcResponseGetCmdVersions>(),
        )
        .ok()
        .and_then(|bytes| from_bytes::<EcResponseGetCmdVersions>(&bytes).ok())
        .is_some_and(|resp| resp.version_mask != 0)
    }

    fn has_fan(&self) -> bool {
        if !self.is_native() {
            return true;
        }
        self.feature_or(self.get_features(), EC_FEATURE_PWM_FAN, || {
            self.fan_supported()
        })
    }

    fn has_keyboard_backlight(&self) -> bool {
        if !self.is_native() {
            return true;
        }
        self.feature_or(self.get_features(), EC_FEATURE_PWM_KEYB, || {
            self.backlight_supported()
        })
    }

    fn fan_supported(&self) -> bool {
        self.command_supported(EC_CMD_PWM_GET_FAN_TARGET_RPM)
            || self.command_supported(EC_CMD_PWM_GET_FAN_DUTY)
            || self.command_supported(EC_CMD_PWM_SET_FAN_DUTY)
            || self.fan_read_test()
    }

    fn backlight_supported(&self) -> bool {
        self.command_supported(EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT)
            || self.command_supported(EC_CMD_PWM_SET_KEYBOARD_BACKLIGHT)
            || self
                .cmd(
                    0,
                    EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT,
                    &[],
                    std::mem::size_of::<EcResponseKeyboardBacklight>(),
                )
                .is_ok()
    }

    fn keyboard_supported(&self) -> bool {
        // MKBP is present on chromeboxes for the power button, so it is not
        // evidence of a keyboard. Prefer the keyboard config / top-row commands.
        // Bay Trail firmware such as Swanky scans an 8042 keyboard and never
        // grew GET_FEATURES or those host commands.
        self.command_supported(EC_CMD_GET_KEYBD_CONFIG)
            || self.command_supported(EC_CMD_KEYBD_TOP_ROW)
            || host_builtin_keyboard()
    }

    fn fan_read_test(&self) -> bool {
        let params = EcParamsGetFanDuty { fan_idx: 0 };
        self.cmd(
            0,
            EC_CMD_PWM_GET_FAN_TARGET_RPM,
            as_bytes(&params),
            std::mem::size_of::<EcResponseGetFanRpm>(),
        )
        .is_ok()
    }

    fn charge_state_ok(&self) -> bool {
        self.charge_state().is_some() || self.battery_memmap().present
    }

    fn pd_port_count(&self) -> u8 {
        self.cmd(0, EC_CMD_USB_PD_PORTS, &[], 1)
            .ok()
            .and_then(|bytes| bytes.first().copied())
            .unwrap_or(0)
    }

    /// Charge-manager port count includes dedicated barrel-jack ports.
    /// USB_PD_PORTS reports only the USB-C ports.
    fn charge_port_count(&self) -> u8 {
        self.cmd(0, EC_CMD_CHARGE_PORT_COUNT, &[], 1)
            .ok()
            .and_then(|bytes| bytes.first().copied())
            .filter(|count| *count > 0)
            .unwrap_or_else(|| self.pd_port_count())
    }

    pub fn temps(&self) -> Vec<TempReading> {
        match &self.transport {
            _ if self.is_native() => {
                let native = self.temps_native();
                if native.is_empty() {
                    #[cfg(target_os = "linux")]
                    {
                        return super::sysfs::temps();
                    }
                }
                native
            }
            Transport::Ectool => {
                let parsed = parse_ectool_temps();
                #[cfg(target_os = "linux")]
                if parsed.is_empty() {
                    return super::sysfs::temps();
                }
                parsed
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn temps_native(&self) -> Vec<TempReading> {
        let thermal_ver = self
            .memmap(EC_MEMMAP_THERMAL_VERSION, 1)
            .ok()
            .and_then(|b| b.first().copied())
            .unwrap_or(0);
        let mut raw = self.memmap(EC_MEMMAP_TEMP_SENSOR, 16).unwrap_or_default();
        if thermal_ver >= 2 {
            raw.extend(self.memmap(EC_MEMMAP_TEMP_SENSOR_B, 8).unwrap_or_default());
        }
        raw.into_iter()
            .enumerate()
            .filter_map(|(id, value)| {
                let (celsius, status) = temp_from_memmap(value)?;
                Some(TempReading {
                    name: self.temp_name(id as u8),
                    celsius,
                    status,
                })
            })
            .collect()
    }

    fn temp_name(&self, id: u8) -> String {
        let params = EcParamsTempSensorInfo { id };
        self.cmd(
            0,
            EC_CMD_TEMP_SENSOR_GET_INFO,
            as_bytes(&params),
            std::mem::size_of::<EcResponseTempSensorInfo>(),
        )
        .ok()
        .and_then(|bytes| from_bytes::<EcResponseTempSensorInfo>(&bytes).ok())
        .map(|info| c_string(&info.sensor_name))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("sensor{id}"))
    }

    pub fn fans(&self) -> Vec<FanReading> {
        // Fanless ECs leave the fan memmap as zeros. That is a stalled
        // reading, so require the PWM fan feature, or a successful fan
        // command when the feature bitmap is missing.
        if !self.has_fan() {
            return Vec::new();
        }
        match &self.transport {
            _ if self.is_native() => {
                let native = self.fans_native();
                if native.is_empty() {
                    #[cfg(target_os = "linux")]
                    {
                        return super::sysfs::fans();
                    }
                }
                native
            }
            Transport::Ectool => {
                let parsed = parse_ectool_fans();
                #[cfg(target_os = "linux")]
                if parsed.is_empty() {
                    return super::sysfs::fans();
                }
                parsed
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn fans_native(&self) -> Vec<FanReading> {
        let raw = self.memmap(EC_MEMMAP_FAN, 8).unwrap_or_default();
        let auto_ver = self.highest_version(EC_CMD_THERMAL_AUTO_FAN_CTRL, 2);
        (0..EC_FAN_SPEED_ENTRIES)
            .filter_map(|idx| {
                let off = idx * 2;
                if raw.len() < off + 2 {
                    return None;
                }
                let rpm = u16::from_le_bytes([raw[off], raw[off + 1]]);
                if rpm == EC_FAN_SPEED_NOT_PRESENT {
                    return None;
                }
                let status = if rpm == EC_FAN_SPEED_STALLED {
                    "stalled"
                } else if rpm == 0 {
                    "stopped"
                } else {
                    "spinning"
                };
                // AUTO_FAN v1 enables thermal control; only v2 can read it.
                let auto = if auto_ver == Some(2) {
                    self.fan_is_auto(idx as u8).ok()
                } else {
                    None
                };
                let target_rpm = self.fan_target_rpm(idx as u8).ok();
                let duty = self.fan_duty(idx as u8).ok();
                let mode = if target_rpm.is_some() { "RPM" } else { "duty" };
                Some(FanReading {
                    index: idx as u8,
                    rpm: Some(rpm),
                    target_rpm,
                    duty,
                    auto,
                    mode: mode.into(),
                    status: status.into(),
                })
            })
            .collect()
    }

    fn fan_duty(&self, idx: u8) -> Result<u8, String> {
        let params = EcParamsGetFanDuty { fan_idx: idx };
        if let Ok(bytes) = self.cmd(
            0,
            EC_CMD_PWM_GET_FAN_DUTY,
            as_bytes(&params),
            std::mem::size_of::<EcResponseGetFanDuty>(),
        ) {
            return Ok(from_bytes::<EcResponseGetFanDuty>(&bytes)?.percent.min(100) as u8);
        }
        let params = EcParamsPwmGetDuty {
            pwm_type: EC_PWM_TYPE_GENERIC,
            index: fan_pwm_index(idx),
        };
        let bytes = self.cmd(
            0,
            EC_CMD_PWM_GET_DUTY,
            as_bytes(&params),
            std::mem::size_of::<EcResponsePwmGetDuty>(),
        )?;
        let duty = from_bytes::<EcResponsePwmGetDuty>(&bytes)?.duty as u32;
        Ok(((duty * 100 + EC_PWM_MAX_DUTY / 2) / EC_PWM_MAX_DUTY).min(100) as u8)
    }

    fn fan_is_auto(&self, idx: u8) -> Result<bool, String> {
        let params = EcParamsAutoFanV2 {
            fan_idx: idx,
            cmd: EC_AUTO_FAN_CONTROL_CMD_GET,
            set_auto: 0,
        };
        let bytes = self.cmd(2, EC_CMD_THERMAL_AUTO_FAN_CTRL, as_bytes(&params), 1)?;
        Ok(bytes.first().copied().unwrap_or(0) != 0)
    }

    fn fan_target_rpm(&self, idx: u8) -> Result<u32, String> {
        let params = EcParamsGetFanDuty { fan_idx: idx };
        let bytes = self
            .cmd(
                1,
                EC_CMD_PWM_GET_FAN_TARGET_RPM,
                as_bytes(&params),
                std::mem::size_of::<EcResponseGetFanRpm>(),
            )
            .or_else(|_| {
                self.cmd(
                    0,
                    EC_CMD_PWM_GET_FAN_TARGET_RPM,
                    as_bytes(&params),
                    std::mem::size_of::<EcResponseGetFanRpm>(),
                )
            })
            .or_else(|_| {
                self.cmd(
                    0,
                    EC_CMD_PWM_GET_FAN_TARGET_RPM,
                    &[],
                    std::mem::size_of::<EcResponseGetFanRpm>(),
                )
            })?;
        Ok(from_bytes::<EcResponseGetFanRpm>(&bytes)?.rpm)
    }

    pub fn set_fan_auto(&self) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                self.cmd(0, EC_CMD_THERMAL_AUTO_FAN_CTRL, &[], 0)?;
                Ok(())
            }
            Transport::Ectool => execute::run_ectool(&["autofanctrl"]).map(|_| ()),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_fan_rpm(&self, rpm: u32) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                if self.highest_version(EC_CMD_PWM_SET_FAN_TARGET_RPM, 1) == Some(1) {
                    for fan in self.fans() {
                        let params = EcParamsFanRpmV1 {
                            rpm,
                            fan_idx: fan.index,
                        };
                        self.cmd(1, EC_CMD_PWM_SET_FAN_TARGET_RPM, as_bytes(&params), 0)?;
                    }
                } else {
                    let params = EcParamsFanRpmV0 { rpm };
                    self.cmd(0, EC_CMD_PWM_SET_FAN_TARGET_RPM, as_bytes(&params), 0)?;
                }
                Ok(())
            }
            Transport::Ectool => execute::run_ectool(&["fanset", &rpm.to_string()]).map(|_| ()),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_fan_duty(&self, percent: u8) -> Result<(), String> {
        let percent = percent.min(100);
        match &self.transport {
            _ if self.is_native() => {
                if self.highest_version(EC_CMD_PWM_SET_FAN_DUTY, 1) == Some(1) {
                    for fan in self.fans() {
                        let params = EcParamsFanDutyV1 {
                            percent: percent as u32,
                            fan_idx: fan.index,
                        };
                        self.cmd(1, EC_CMD_PWM_SET_FAN_DUTY, as_bytes(&params), 0)?;
                    }
                } else {
                    let params = EcParamsFanDutyV0 {
                        percent: percent as u32,
                    };
                    self.cmd(0, EC_CMD_PWM_SET_FAN_DUTY, as_bytes(&params), 0)?;
                }
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["fanduty", &percent.to_string()]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn keyboard_backlight(&self) -> Option<u8> {
        if !self.has_keyboard_backlight() {
            return None;
        }
        match &self.transport {
            _ if self.is_native() => {
                let native = self
                    .cmd(
                        0,
                        EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT,
                        &[],
                        std::mem::size_of::<EcResponseKeyboardBacklight>(),
                    )
                    .ok()
                    .and_then(|bytes| from_bytes::<EcResponseKeyboardBacklight>(&bytes).ok())
                    .map(keyboard_backlight_percent);
                #[cfg(target_os = "linux")]
                {
                    native.or_else(super::sysfs::keyboard_backlight)
                }
                #[cfg(not(target_os = "linux"))]
                {
                    native
                }
            }
            Transport::Ectool => execute::run_ectool(&["pwmgetkblight"])
                .ok()
                .and_then(|text| text.split_whitespace().last().and_then(|v| v.parse().ok()))
                .or_else(|| {
                    #[cfg(target_os = "linux")]
                    {
                        super::sysfs::keyboard_backlight()
                    }
                    #[cfg(not(target_os = "linux"))]
                    None
                }),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn top_row_mode(&self) -> Option<String> {
        match &self.transport {
            _ if self.is_native() => {
                let bytes = self
                    .cmd(
                        0,
                        EC_CMD_KEYBD_TOP_ROW,
                        &[],
                        std::mem::size_of::<EcResponseKeybdTopRow>(),
                    )
                    .ok()?;
                let resp = from_bytes::<EcResponseKeybdTopRow>(&bytes).ok()?;
                top_row_mode_name(resp.mode)
            }
            Transport::Ectool => execute::run_ectool(&["toprow"])
                .ok()
                .and_then(|text| parse_ectool_top_row(&text)),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_top_row_mode(&self, mode: &str) -> Result<(), String> {
        let value = match mode {
            "vivaldi" | "action" => KEYBD_TOP_ROW_ACTION,
            "fn" | "function" => KEYBD_TOP_ROW_FUNCTION,
            _ => return Err("Unknown top-row mode".into()),
        };
        match &self.transport {
            _ if self.is_native() => {
                let params = EcParamsKeybdTopRow { mode: value };
                self.cmd(
                    0,
                    EC_CMD_KEYBD_TOP_ROW,
                    as_bytes(&params),
                    std::mem::size_of::<EcResponseKeybdTopRow>(),
                )?;
                Ok(())
            }
            Transport::Ectool => {
                let arg = if value == KEYBD_TOP_ROW_FUNCTION {
                    "function"
                } else {
                    "action"
                };
                execute::run_ectool(&["toprow", arg]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_keyboard_backlight(&self, percent: u8) -> Result<(), String> {
        let percent = percent.min(100);
        match &self.transport {
            _ if self.is_native() => {
                let params = EcParamsKeyboardBacklight { percent };
                self.cmd(0, EC_CMD_PWM_SET_KEYBOARD_BACKLIGHT, as_bytes(&params), 0)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["pwmsetkblight", &percent.to_string()]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_rgb_clear(&self, rgb: u32) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let payload = [
                    EC_RGBKBD_SUBCMD_CLEAR,
                    ((rgb >> 16) & 0xff) as u8,
                    ((rgb >> 8) & 0xff) as u8,
                    (rgb & 0xff) as u8,
                ];
                self.cmd(0, EC_CMD_RGBKBD, &payload, 1)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["rgbkbd", "clear", &format!("0x{rgb:06x}")]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_rgb_demo(&self, demo: u8) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let payload = [EC_RGBKBD_SUBCMD_DEMO, demo];
                self.cmd(0, EC_CMD_RGBKBD, &payload, 1)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["rgbkbd", "demo", &demo.to_string()]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_rgb_brightness(&self, percent: u8) -> Result<(), String> {
        let scale = ((percent.min(100) as u16 * 255) / 100) as u8;
        match &self.transport {
            _ if self.is_native() => {
                // SET_SCALE for key 0 with uniform scale; boards vary, so also try demo-independent clear path.
                let mut payload = [0u8; 5];
                payload[0] = EC_RGBKBD_SUBCMD_SET_SCALE;
                payload[1] = 0;
                payload[2] = scale;
                payload[3] = scale;
                payload[4] = scale;
                let _ = self.cmd(0, EC_CMD_RGBKBD, &payload, 1);
                Ok(())
            }
            Transport::Ectool => {
                let packed = ((scale as u32) << 16) | ((scale as u32) << 8) | scale as u32;
                execute::run_ectool(&["rgbkbd", "scale", "0", &format!("0x{packed:06x}")])
                    .map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn charge_control(&self) -> ChargeControl {
        match &self.transport {
            _ if self.is_native() => self.charge_native(),
            Transport::Ectool => parse_ectool_charge(),
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn charge_control_get_ok(&self, version: u32) -> bool {
        let params = EcParamsChargeControl {
            cmd: EC_CHARGE_CONTROL_CMD_GET,
            ..Default::default()
        };
        self.cmd(
            version,
            EC_CMD_CHARGE_CONTROL,
            as_bytes(&params),
            std::mem::size_of::<EcResponseChargeControl>(),
        )
        .is_ok()
    }

    fn charge_native(&self) -> ChargeControl {
        let version = self.highest_version(EC_CMD_CHARGE_CONTROL, 3).or_else(|| {
            // Older firmware still answers CHARGE_CONTROL even when
            // GET_CMD_VERSIONS fails during a busy probe. Do not treat that
            // GET as v2: charge limits require the version mask.
            self.charge_control_get_ok(1).then_some(1)
        });
        let Some(version) = version else {
            return ChargeControl::default();
        };
        if version < 2 {
            return ChargeControl {
                supported: true,
                version: version as u8,
                mode: "unknown".into(),
                ..Default::default()
            };
        }
        let params = EcParamsChargeControl {
            cmd: EC_CHARGE_CONTROL_CMD_GET,
            ..Default::default()
        };
        match self.cmd(
            version,
            EC_CMD_CHARGE_CONTROL,
            as_bytes(&params),
            std::mem::size_of::<EcResponseChargeControl>(),
        ) {
            Ok(bytes) => {
                if let Ok(resp) = from_bytes::<EcResponseChargeControl>(&bytes) {
                    ChargeControl {
                        supported: true,
                        version: version as u8,
                        mode: charge_mode_name(resp.mode),
                        sustain_enabled: resp.sustain_lower >= 0 && resp.sustain_upper >= 0,
                        lower: resp.sustain_lower,
                        upper: resp.sustain_upper,
                        flags: resp.flags,
                    }
                } else {
                    ChargeControl::default()
                }
            }
            Err(_) => ChargeControl::default(),
        }
    }

    pub fn set_charge_mode(&self, mode: &str) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let version = self
                    .highest_version(EC_CMD_CHARGE_CONTROL, 3)
                    .ok_or("Charge control is not supported")?;
                let params = EcParamsChargeControl {
                    mode: match mode {
                        "idle" => CHARGE_CONTROL_IDLE,
                        "discharge" => CHARGE_CONTROL_DISCHARGE,
                        _ => CHARGE_CONTROL_NORMAL,
                    },
                    cmd: EC_CHARGE_CONTROL_CMD_SET,
                    sustain_lower: -1,
                    sustain_upper: -1,
                    ..Default::default()
                };
                self.cmd(version, EC_CMD_CHARGE_CONTROL, as_bytes(&params), 0)?;
                Ok(())
            }
            Transport::Ectool => execute::run_ectool(&["chargecontrol", mode]).map(|_| ()),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_charge_limits(&self, lower: i8, upper: i8) -> Result<(), String> {
        let (lower, upper) = crate::custom_fan::validate_charge_limits(lower, upper)?;
        self.apply_charge_limits(Some((lower, upper)))
    }

    pub fn clear_charge_limits(&self) -> Result<(), String> {
        self.apply_charge_limits(None)
    }

    fn apply_charge_limits(&self, limits: Option<(i8, i8)>) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let version = self
                    .highest_version(EC_CMD_CHARGE_CONTROL, 3)
                    .ok_or("Charge control is not supported")?;
                if version < 2 {
                    return Err("Battery sustainer requires charge control v2+".into());
                }
                let current = self.charge_native();
                let (lower, upper) = limits.unwrap_or((-1, -1));
                if current.sustain_enabled == limits.is_some()
                    && current.lower == lower
                    && current.upper == upper
                    && (version < 3 || current.flags == 0)
                {
                    return Ok(());
                }
                // Coreboot clears the sustainer before applying new limits.
                let clear = EcParamsChargeControl {
                    mode: CHARGE_CONTROL_NORMAL,
                    cmd: EC_CHARGE_CONTROL_CMD_SET,
                    flags: 0,
                    sustain_lower: -1,
                    sustain_upper: -1,
                };
                self.cmd(version, EC_CMD_CHARGE_CONTROL, as_bytes(&clear), 0)?;
                if limits.is_none() {
                    return Ok(());
                }
                let params = EcParamsChargeControl {
                    mode: CHARGE_CONTROL_NORMAL,
                    cmd: EC_CHARGE_CONTROL_CMD_SET,
                    flags: 0,
                    sustain_lower: lower,
                    sustain_upper: upper,
                };
                self.cmd(version, EC_CMD_CHARGE_CONTROL, as_bytes(&params), 0)?;
                Ok(())
            }
            Transport::Ectool => {
                if let Some((lower, upper)) = limits {
                    execute::run_ectool(&[
                        "chargecontrol",
                        "normal",
                        &lower.to_string(),
                        &upper.to_string(),
                    ])
                    .map(|_| ())
                } else {
                    execute::run_ectool(&["chargecontrol", "normal"]).map(|_| ())
                }
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_charge_current(&self, milliamps: u32) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                if self
                    .highest_version(EC_CMD_CHARGE_CURRENT_LIMIT, 1)
                    .is_none()
                {
                    return Err("Charge current limit is not supported".into());
                }
                let params = EcParamsCurrentLimit { limit: milliamps };
                self.cmd(0, EC_CMD_CHARGE_CURRENT_LIMIT, as_bytes(&params), 0)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["chargecurrentlimit", &milliamps.to_string()]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    /// Chrome EC treats 0xffffffff as "no user current limit".
    pub fn clear_charge_current(&self) -> Result<(), String> {
        self.set_charge_current(u32::MAX)
    }

    pub fn battery(&self) -> BatteryStatus {
        match &self.transport {
            _ if self.is_native() => self.battery_native(),
            Transport::Ectool => {
                let parsed = parse_ectool_battery();
                #[cfg(target_os = "linux")]
                if !parsed.present {
                    return super::sysfs::battery();
                }
                parsed
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn battery_native(&self) -> BatteryStatus {
        let mut status = self.battery_memmap();
        if let Some(resp) = self.charge_state() {
            let charge_looks_live =
                resp.chg_voltage > 0 || resp.batt_state_of_charge > 0 || resp.ac != 0;
            if charge_looks_live {
                status.present = true;
                status.ac = resp.ac != 0 || status.ac;
                if resp.batt_state_of_charge > 0 || status.soc == 0 {
                    status.soc = resp.batt_state_of_charge;
                }
                if status.voltage_mv == 0 {
                    status.voltage_mv = resp.chg_voltage;
                }
                status.charger_current_ma = Some(resp.chg_current);
                if status.current_ma.unwrap_or(0) == 0 && resp.chg_current != 0 {
                    status.current_ma = Some(resp.chg_current);
                }
            }
        }
        if status.adapter_watts.is_none() {
            status.adapter_watts = self.adapter_watts_from_pd();
        }
        if status.adapter_voltage_mv.is_none() {
            status.adapter_voltage_mv = self.adapter_voltage_mv();
        }
        if status.adapter_type.is_empty() {
            status.adapter_type = self.adapter_type();
        }
        if let Some(info) = self.power_info() {
            if info.ac_adapter_100pct > 0 {
                status.adapter_watts = Some(info.ac_adapter_100pct);
            }
            if status.soc == 0 && info.battery_soc > 0 {
                status.soc = info.battery_soc as i32;
            }
            if info.system_power_source == 2 || info.system_power_source == 3 {
                status.ac = true;
            }
            if info.battery_soc > 0
                || info.system_power_source == 1
                || info.system_power_source == 3
            {
                status.present = true;
            }
        }
        if status.present && status.state.is_empty() {
            status.state = if status.ac {
                "idle".into()
            } else {
                "discharging".into()
            };
        }
        self.fill_battery_identity(&mut status);
        if let Some(display) = self.display_soc() {
            status.display_soc = Some(display);
        }
        status
    }

    fn charge_state(&self) -> Option<EcResponseChargeState> {
        let full = EcParamsChargeState {
            cmd: CHARGE_STATE_CMD_GET_STATE,
            ..Default::default()
        };
        let attempts: [(u32, &[u8]); 3] = [
            (0, &[CHARGE_STATE_CMD_GET_STATE]),
            (1, &[CHARGE_STATE_CMD_GET_STATE]),
            (0, as_bytes(&full)),
        ];
        for (version, params) in attempts {
            if let Ok(bytes) = self.cmd(
                version,
                EC_CMD_CHARGE_STATE,
                params,
                std::mem::size_of::<EcResponseChargeState>(),
            ) {
                if let Ok(resp) = from_bytes::<EcResponseChargeState>(&bytes) {
                    return Some(resp);
                }
            }
        }
        None
    }

    fn power_info(&self) -> Option<EcResponsePowerInfoV1> {
        for version in [1, 0] {
            if let Ok(bytes) = self.cmd(version, EC_CMD_POWER_INFO, &[], 32) {
                if bytes.len() >= 3 {
                    let mut padded = [0u8; 32];
                    let n = bytes.len().min(32);
                    padded[..n].copy_from_slice(&bytes[..n]);
                    if let Ok(info) = from_bytes::<EcResponsePowerInfoV1>(&padded) {
                        return Some(info);
                    }
                }
            }
        }
        None
    }

    fn battery_memmap(&self) -> BatteryStatus {
        let mut status = BatteryStatus::default();
        // Read the dynamic battery block in one shot so voltage, rate,
        // capacity, and flags stay consistent.
        let block = self.memmap(EC_MEMMAP_BATT_VOLT, 13).ok();
        let flag = block
            .as_ref()
            .and_then(|bytes| bytes.get(12).copied())
            .or_else(|| {
                self.memmap(EC_MEMMAP_BATT_FLAG, 1)
                    .ok()
                    .and_then(|b| b.first().copied())
            })
            .unwrap_or(0);
        status.present = flag & EC_BATT_FLAG_BATT_PRESENT != 0;
        status.ac = flag & EC_BATT_FLAG_AC_PRESENT != 0;
        status.state = battery_state(flag, status.present);
        let voltage = block
            .as_ref()
            .and_then(|bytes| le_i32(bytes, 0))
            .or_else(|| self.memmap_i32(EC_MEMMAP_BATT_VOLT));
        if let Some(voltage) = voltage {
            if voltage != EC_MEMMAP_BATT_UNKNOWN {
                status.voltage_mv = voltage;
            }
        }
        let rate = block
            .as_ref()
            .and_then(|bytes| le_i32(bytes, 4))
            .or_else(|| self.memmap_i32(EC_MEMMAP_BATT_RATE));
        if let Some(rate) = rate {
            if rate != EC_MEMMAP_BATT_UNKNOWN {
                // EC memmap stores the absolute present rate; flags give sign.
                let magnitude = rate.abs();
                status.current_ma = Some(if flag & EC_BATT_FLAG_DISCHARGING != 0 {
                    -magnitude
                } else {
                    magnitude
                });
            }
        }
        let cap = block
            .as_ref()
            .and_then(|bytes| le_i32(bytes, 8))
            .or_else(|| self.memmap_i32(EC_MEMMAP_BATT_CAP));
        let full = self
            .memmap_i32(EC_MEMMAP_BATT_LFCC)
            .filter(|v| *v > 0)
            .or_else(|| self.memmap_i32(EC_MEMMAP_BATT_DCAP).filter(|v| *v > 0));
        if let Some(cap) = cap {
            if cap >= 0 && cap != EC_MEMMAP_BATT_UNKNOWN {
                status.remaining_mah = Some(cap);
            }
        }
        if let Some(full) = self.memmap_i32(EC_MEMMAP_BATT_LFCC).filter(|v| *v > 0) {
            status.full_charge_mah = Some(full);
        }
        if let (Some(cap), Some(full)) = (cap, full) {
            if cap >= 0 && cap != EC_MEMMAP_BATT_UNKNOWN {
                status.soc = ((cap as i64) * 100 / (full as i64)).clamp(0, 100) as i32;
                status.present = true;
            }
        }
        self.fill_battery_static_memmap(&mut status);
        status
    }

    fn fill_battery_static_memmap(&self, status: &mut BatteryStatus) {
        if let Some(design) = self
            .memmap_i32(EC_MEMMAP_BATT_DCAP)
            .filter(|v| *v > 0 && *v != EC_MEMMAP_BATT_UNKNOWN)
        {
            status.design_capacity_mah = Some(design);
        }
        if let Some(voltage) = self
            .memmap_i32(EC_MEMMAP_BATT_DVLT)
            .filter(|v| *v > 0 && *v != EC_MEMMAP_BATT_UNKNOWN)
        {
            status.design_voltage_mv = Some(voltage);
        }
        if let Some(cycles) = self
            .memmap_i32(EC_MEMMAP_BATT_CCNT)
            .filter(|v| *v >= 0 && *v != EC_MEMMAP_BATT_UNKNOWN)
        {
            status.cycle_count = Some(cycles as u32);
        }
        status.manufacturer = self.memmap_text(EC_MEMMAP_BATT_MFGR);
        status.model = self.memmap_text(EC_MEMMAP_BATT_MODEL);
        status.serial = self.memmap_text(EC_MEMMAP_BATT_SERIAL);
        status.chemistry = self.memmap_text(EC_MEMMAP_BATT_TYPE);
    }

    fn fill_battery_identity(&self, status: &mut BatteryStatus) {
        if let Some(info) = self.battery_static() {
            if info.design_capacity_mah.is_some() {
                status.design_capacity_mah = info.design_capacity_mah;
            }
            if info.design_voltage_mv.is_some() {
                status.design_voltage_mv = info.design_voltage_mv;
            }
            if info.cycle_count.is_some() {
                status.cycle_count = info.cycle_count;
            }
            if !info.manufacturer.is_empty() {
                status.manufacturer = info.manufacturer;
            }
            if !info.model.is_empty() {
                status.model = info.model;
            }
            if !info.serial.is_empty() {
                status.serial = info.serial;
            }
            if !info.chemistry.is_empty() {
                status.chemistry = info.chemistry;
            }
        }
    }

    fn battery_static(&self) -> Option<BatteryStatus> {
        let params = EcParamsBatteryStatic { index: 0 };
        if let Some(version) = self.highest_version(EC_CMD_BATTERY_GET_STATIC, 2) {
            let size = match version {
                2 => std::mem::size_of::<EcResponseBatteryStaticV2>(),
                1 => std::mem::size_of::<EcResponseBatteryStaticV1>(),
                _ => std::mem::size_of::<EcResponseBatteryStatic>(),
            };
            if let Ok(bytes) = self.cmd(version, EC_CMD_BATTERY_GET_STATIC, as_bytes(&params), size)
            {
                if let Some(info) = parse_battery_static(version, &bytes) {
                    return Some(info);
                }
            }
        }
        for version in [2, 1, 0] {
            let size = match version {
                2 => std::mem::size_of::<EcResponseBatteryStaticV2>(),
                1 => std::mem::size_of::<EcResponseBatteryStaticV1>(),
                _ => std::mem::size_of::<EcResponseBatteryStatic>(),
            };
            if let Ok(bytes) = self.cmd(version, EC_CMD_BATTERY_GET_STATIC, as_bytes(&params), size)
            {
                if let Some(info) = parse_battery_static(version, &bytes) {
                    return Some(info);
                }
            }
        }
        None
    }

    fn display_soc(&self) -> Option<i16> {
        let bytes = self
            .cmd(
                0,
                EC_CMD_DISPLAY_SOC,
                &[],
                std::mem::size_of::<EcResponseDisplaySoc>(),
            )
            .ok()?;
        from_bytes::<EcResponseDisplaySoc>(&bytes)
            .ok()
            .map(|resp| resp.display_soc)
    }

    fn memmap_text(&self, offset: u8) -> String {
        self.memmap(offset, EC_MEMMAP_TEXT_MAX)
            .ok()
            .map(|bytes| c_string(&bytes))
            .unwrap_or_default()
    }

    fn adapter_watts_from_pd(&self) -> Option<u8> {
        let mut best_mw = 0u32;
        for port in 0..self.charge_port_count() {
            best_mw = best_mw.max(self.charge_port_power_mw(port).unwrap_or(0));
        }
        if best_mw == 0 {
            best_mw = self
                .charge_port_power_mw(PD_POWER_CHARGING_PORT)
                .unwrap_or(0);
        }
        let watts = best_mw / 1000;
        if watts == 0 {
            None
        } else {
            Some(watts.min(u8::MAX as u32) as u8)
        }
    }

    fn adapter_type(&self) -> String {
        if let Some(kind) = self.port_adapter_type(PD_POWER_CHARGING_PORT) {
            return kind;
        }
        for port in 0..self.charge_port_count() {
            if let Some(kind) = self.port_adapter_type(port) {
                return kind;
            }
        }
        // Haswell-era firmware such as Wolf has a barrel jack and no
        // USB_PD_PORTS or USB_PD_POWER_INFO commands.
        if self.pd_port_count() == 0 {
            return "barrel jack".into();
        }
        String::new()
    }

    fn port_adapter_type(&self, port: u8) -> Option<String> {
        let info = self.charge_port_info(port)?;
        if !Self::port_is_sinking(&info) {
            return None;
        }
        if info.chg_type == USB_CHG_TYPE_DEDICATED {
            Some("barrel jack".into())
        } else {
            Some("USB-PD".into())
        }
    }

    fn adapter_voltage_mv(&self) -> Option<u16> {
        if let Some(info) = self.charge_port_info(PD_POWER_CHARGING_PORT) {
            if Self::port_is_sinking(&info) && info.meas.voltage_now > 0 {
                return Some(info.meas.voltage_now);
            }
        }
        let mut best = 0u16;
        for port in 0..self.charge_port_count() {
            if let Some(info) = self.charge_port_info(port) {
                if Self::port_is_sinking(&info) {
                    best = best.max(info.meas.voltage_now);
                }
            }
        }
        (best > 0).then_some(best)
    }

    fn charge_port_power_mw(&self, port: u8) -> Option<u32> {
        let info = self.charge_port_info(port)?;
        if !Self::port_is_sinking(&info) {
            return None;
        }
        // Dedicated barrel-jack current and wattage come from a board/SKU
        // table, not from the attached adapter. Only USB-C contracts are
        // treated as a measured rating.
        if info.chg_type == USB_CHG_TYPE_DEDICATED {
            return None;
        }
        Some(pd_max_power_mw(&info))
    }

    fn charge_port_info(&self, port: u8) -> Option<EcResponseUsbPdPowerInfo> {
        let params = EcParamsUsbPdPowerInfo { port };
        let bytes = self
            .cmd(
                0,
                EC_CMD_USB_PD_POWER_INFO,
                as_bytes(&params),
                std::mem::size_of::<EcResponseUsbPdPowerInfo>(),
            )
            .ok()?;
        from_bytes::<EcResponseUsbPdPowerInfo>(&bytes).ok()
    }

    fn port_is_sinking(info: &EcResponseUsbPdPowerInfo) -> bool {
        info.role == USB_PD_PORT_POWER_SINK || info.role == USB_PD_PORT_POWER_SINK_NOT_CHARGING
    }

    fn memmap_i32(&self, offset: u8) -> Option<i32> {
        let bytes = self.memmap(offset, 4).ok()?;
        le_i32(&bytes, 0)
    }

    pub fn usb_ports(&self) -> Vec<UsbPortStatus> {
        match &self.transport {
            _ if self.is_native() => self.usb_native(),
            Transport::Ectool => parse_ectool_usb(),
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn fill_typec_status(&self, port: u8, status: &mut UsbPortStatus) -> bool {
        let params = EcParamsTypecStatus { port };
        let Ok(bytes) = self.cmd(
            0,
            EC_CMD_TYPEC_STATUS,
            as_bytes(&params),
            std::mem::size_of::<EcResponseTypecStatus>(),
        ) else {
            return false;
        };
        let Ok(resp) = from_bytes::<EcResponseTypecStatus>(&bytes) else {
            return false;
        };
        status.connected = resp.dev_connected != 0;
        status.power_role = power_role_name(resp.power_role);
        status.data_role = data_role_name(resp.data_role);
        status.tc_state = c_string(&resp.tc_state);
        true
    }

    fn fill_usb_pd_control(&self, port: u8, status: &mut UsbPortStatus) -> bool {
        // Older firmware, including Fizz, has USB_PD_CONTROL and no TYPEC_STATUS.
        // Role/mux/swap stay at NO_CHANGE so this is a status read.
        let params = EcParamsUsbPdControl {
            port,
            role: 0,
            mux: 0,
            swap: 0,
        };
        let Some(version) = self.highest_version(EC_CMD_USB_PD_CONTROL, 2) else {
            return false;
        };
        if version >= 1 {
            let insize = if version >= 2 {
                41
            } else {
                std::mem::size_of::<EcResponseUsbPdControlV1>()
            };
            let Ok(bytes) = self.cmd(version, EC_CMD_USB_PD_CONTROL, as_bytes(&params), insize)
            else {
                return false;
            };
            let Ok(resp) = from_bytes::<EcResponseUsbPdControlV1>(&bytes) else {
                return false;
            };
            let enabled = resp.enabled;
            let role = resp.role;
            status.connected = enabled & PD_CTRL_RESP_ENABLED_CONNECTED != 0;
            status.power_role = if role & PD_CTRL_RESP_ROLE_POWER != 0 {
                "source".into()
            } else {
                "sink".into()
            };
            status.data_role = if role & PD_CTRL_RESP_ROLE_DATA != 0 {
                "DFP".into()
            } else {
                "UFP".into()
            };
            status.tc_state = c_string(&resp.state);
            return true;
        }
        let Ok(bytes) = self.cmd(
            0,
            EC_CMD_USB_PD_CONTROL,
            as_bytes(&params),
            std::mem::size_of::<EcResponseUsbPdControl>(),
        ) else {
            return false;
        };
        let Ok(resp) = from_bytes::<EcResponseUsbPdControl>(&bytes) else {
            return false;
        };
        status.power_role = power_role_name(resp.role);
        status.tc_state = format!("state {}", resp.state);
        true
    }

    fn usb_native(&self) -> Vec<UsbPortStatus> {
        let count = self
            .cmd(0, EC_CMD_USB_PD_PORTS, &[], 1)
            .ok()
            .and_then(|b| b.first().copied())
            .unwrap_or(0);
        (0..count)
            .map(|port| {
                let mut status = UsbPortStatus {
                    port,
                    ..Default::default()
                };
                if !self.fill_typec_status(port, &mut status) {
                    self.fill_usb_pd_control(port, &mut status);
                }
                let pd = EcParamsUsbPdPowerInfo { port };
                if let Ok(bytes) = self.cmd(
                    0,
                    EC_CMD_USB_PD_POWER_INFO,
                    as_bytes(&pd),
                    std::mem::size_of::<EcResponseUsbPdPowerInfo>(),
                ) {
                    if let Ok(info) = from_bytes::<EcResponseUsbPdPowerInfo>(&bytes) {
                        status.voltage_mv = info.meas.voltage_now;
                        status.current_ma = info.meas.current_lim;
                        status.max_power_mw = pd_max_power_mw(&info);
                        if status.power_role.is_empty() {
                            status.power_role = pd_power_role_name(info.role);
                        }
                        if !status.connected && info.role != USB_PD_PORT_POWER_DISCONNECTED {
                            status.connected = true;
                        }
                    }
                }
                status
            })
            .collect()
    }

    pub fn cbi(&self) -> Vec<CbiEntry> {
        CBI_TAGS
            .iter()
            .filter_map(|(tag, name)| {
                let value = match &self.transport {
                    _ if self.is_native() => {
                        let params = EcParamsGetCbi { tag: *tag, flag: 0 };
                        self.cmd(
                            0,
                            EC_CMD_GET_CROS_BOARD_INFO,
                            as_bytes(&params),
                            EC_MAX_RESPONSE_SIZE,
                        )
                        .ok()
                        .map(|bytes| decode_cbi(&bytes))
                    }
                    Transport::Ectool => execute::run_ectool(&["cbi", "get", &tag.to_string()])
                        .ok()
                        .map(|s| s.trim().to_string()),
                    _ => unreachable!("native transport is handled above"),
                }?;
                if value.is_empty() {
                    None
                } else {
                    Some(CbiEntry {
                        tag: *tag,
                        name: (*name).into(),
                        value,
                    })
                }
            })
            .collect()
    }

    pub fn console(&self) -> Result<String, String> {
        match &self.transport {
            _ if self.is_native() => {
                self.cmd(0, EC_CMD_CONSOLE_SNAPSHOT, &[], 0)?;
                let mut out = String::new();
                // Read until the snapshot is drained. Chunks can be up to the
                // protocol window; a 128-byte offer makes the Windows driver
                // report ERROR_MORE_DATA once the EC returns a full packet.
                for _ in 0..128 {
                    let params = EcParamsConsoleReadV1 { subcmd: 0 };
                    let chunk = self
                        .cmd(
                            1,
                            EC_CMD_CONSOLE_READ,
                            as_bytes(&params),
                            EC_MAX_RESPONSE_SIZE,
                        )
                        .or_else(|_| self.cmd(0, EC_CMD_CONSOLE_READ, &[], EC_MAX_RESPONSE_SIZE))?;
                    let text = c_string(&chunk);
                    if text.is_empty() {
                        break;
                    }
                    out.push_str(&text);
                }
                Ok(out)
            }
            Transport::Ectool => execute::run_ectool(&["console"]),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn protocol_text(&self) -> Result<String, String> {
        match &self.transport {
            _ if self.is_native() => {
                let bytes = self.cmd(
                    0,
                    EC_CMD_GET_PROTOCOL_INFO,
                    &[],
                    std::mem::size_of::<EcResponseProtocolInfo>(),
                )?;
                let info = from_bytes::<EcResponseProtocolInfo>(&bytes)?;
                Ok(format!(
                    "protocol versions: 0x{:x}\nmax request: {}\nmax response: {}\nflags: 0x{:x}",
                    { info.protocol_versions },
                    { info.max_request_packet_size },
                    { info.max_response_packet_size },
                    { info.flags }
                ))
            }
            Transport::Ectool => execute::run_ectool(&["protoinfo"]),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn panic_text(&self) -> Result<String, String> {
        match &self.transport {
            _ if self.is_native() => {
                let bytes = self.cmd(0, EC_CMD_GET_PANIC_INFO, &[], EC_MAX_RESPONSE_SIZE)?;
                Ok(format!("{bytes:02x?}"))
            }
            Transport::Ectool => execute::run_ectool(&["panicinfo"]),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_lightbar(&self, on: bool) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let cmd = if on { 2u8 } else { 1u8 };
                self.cmd(0, EC_CMD_LIGHTBAR_CMD, &[cmd], 0)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["lightbar", if on { "on" } else { "off" }]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn chipinfo_text(&self) -> Result<String, String> {
        match &self.transport {
            _ if self.is_native() => {
                let bytes = self.cmd(
                    0,
                    EC_CMD_GET_CHIP_INFO,
                    &[],
                    std::mem::size_of::<EcResponseChipInfo>(),
                )?;
                let chip = from_bytes::<EcResponseChipInfo>(&bytes)?;
                Ok(format!(
                    "vendor: {}\nname: {}\nrevision: {}",
                    c_string(&chip.vendor),
                    c_string(&chip.name),
                    c_string(&chip.revision)
                ))
            }
            Transport::Ectool => execute::run_ectool(&["chipinfo"]),
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn set_usb_charge_mode(&self, port: u8, mode: u8) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let payload = [port, mode & 0x7f];
                self.cmd(0, EC_CMD_USB_CHARGE_SET_MODE, &payload, 0)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["usbchargemode", &port.to_string(), &mode.to_string()])
                    .map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    fn led_brightness_range(&self, led_id: u8) -> Option<[u8; EC_LED_COLOR_COUNT]> {
        let params = EcParamsLedControl {
            led_id,
            flags: EC_LED_FLAG_QUERY,
            brightness: [0; EC_LED_COLOR_COUNT],
        };
        let bytes = self
            .cmd(1, EC_CMD_LED_CONTROL, as_bytes(&params), EC_LED_COLOR_COUNT)
            .ok()?;
        from_bytes::<EcResponseLedControl>(&bytes)
            .ok()
            .map(|resp| resp.brightness_range)
    }

    fn led_on_brightness(range: [u8; EC_LED_COLOR_COUNT]) -> [u8; EC_LED_COLOR_COUNT] {
        let mut brightness = [0; EC_LED_COLOR_COUNT];
        // Prefer a lit "on" color the board actually supports. Fizz power is
        // green at 100; Banshee power is white; some battery LEDs are blue.
        for color in [
            EC_LED_COLOR_WHITE,
            EC_LED_COLOR_GREEN,
            EC_LED_COLOR_BLUE,
            EC_LED_COLOR_AMBER,
            EC_LED_COLOR_YELLOW,
            EC_LED_COLOR_RED,
        ] {
            if range[color] > 0 {
                brightness[color] = range[color];
                break;
            }
        }
        brightness
    }

    pub fn set_power_led(&self, on: bool) -> Result<(), String> {
        match &self.transport {
            _ if self.is_native() => {
                let (led_id, range) =
                    if let Some(range) = self.led_brightness_range(EC_LED_ID_POWER) {
                        (EC_LED_ID_POWER, range)
                    } else if let Some(range) = self.led_brightness_range(EC_LED_ID_BATTERY) {
                        (EC_LED_ID_BATTERY, range)
                    } else {
                        return Err("No controllable LED".into());
                    };
                let brightness = if on {
                    Self::led_on_brightness(range)
                } else {
                    [0; EC_LED_COLOR_COUNT]
                };
                if on && brightness.iter().all(|value| *value == 0) {
                    return Err("LED has no supported color".into());
                }
                let params = EcParamsLedControl {
                    led_id,
                    flags: 0,
                    brightness,
                };
                self.cmd(1, EC_CMD_LED_CONTROL, as_bytes(&params), EC_LED_COLOR_COUNT)?;
                Ok(())
            }
            Transport::Ectool => {
                execute::run_ectool(&["led", "power", if on { "auto" } else { "off" }]).map(|_| ())
            }
            _ => unreachable!("native transport is handled above"),
        }
    }

    pub fn tablet_mode(&self) -> Option<bool> {
        // Shared firmware images can expose GOOG0006, VBTN, and an MKBP
        // tablet switch on clamshell SKUs such as CRET. Runtime sensor
        // count and a reliable lid angle show whether this unit actually
        // has the tablet hardware stuffed.
        if !self.tablet_sensors_stuffed() {
            return None;
        }
        let lid_tablet = self.tablet_mode_from_lid_angle()?;
        if let Some(supported) = self.mkbp_switches(EC_MKBP_INFO_SUPPORTED) {
            if supported & EC_MKBP_TABLET_MODE != 0 {
                if let Some(current) = self.mkbp_switches(EC_MKBP_INFO_CURRENT) {
                    return Some(current & EC_MKBP_TABLET_MODE != 0);
                }
            }
        }
        Some(lid_tablet)
    }

    fn tablet_sensors_stuffed(&self) -> bool {
        if let Some(count) = self.motion_sensor_count() {
            return count > 0;
        }
        self.memmap(EC_MEMMAP_ACC_STATUS, 1)
            .ok()
            .and_then(|v| v.first().copied())
            .is_some_and(|status| status & EC_MEMMAP_ACC_STATUS_PRESENCE_BIT != 0)
    }

    fn motion_sensor_count(&self) -> Option<u8> {
        if !self.is_native() {
            return None;
        }
        let version = self
            .highest_version(EC_CMD_MOTION_SENSE_CMD, 4)
            .unwrap_or(1);
        let params = EcParamsMotionSenseDump {
            cmd: MOTIONSENSE_CMD_DUMP,
            max_sensor_count: 0,
        };
        let bytes = self
            .cmd(version, EC_CMD_MOTION_SENSE_CMD, as_bytes(&params), 2)
            .ok()?;
        bytes.get(1).copied()
    }

    fn tablet_mode_from_lid_angle(&self) -> Option<bool> {
        let angle = self.lid_angle()?;
        if angle == EC_LID_ANGLE_UNRELIABLE || angle > 360 {
            return None;
        }
        Some(angle > EC_TABLET_MODE_ANGLE)
    }

    fn lid_angle(&self) -> Option<u16> {
        if let Some(angle) = self.lid_angle_from_hostcmd() {
            return Some(angle);
        }
        let bytes = self.memmap(EC_MEMMAP_ACC_DATA, 2).ok()?;
        let raw: [u8; 2] = bytes.get(..2)?.try_into().ok()?;
        Some(u16::from_le_bytes(raw))
    }

    fn lid_angle_from_hostcmd(&self) -> Option<u16> {
        if !self.is_native() {
            return None;
        }
        let version = self
            .highest_version(EC_CMD_MOTION_SENSE_CMD, 4)
            .unwrap_or(1);
        let params = EcParamsMotionSenseLidAngle {
            cmd: MOTIONSENSE_CMD_LID_ANGLE,
        };
        let bytes = self
            .cmd(version, EC_CMD_MOTION_SENSE_CMD, as_bytes(&params), 2)
            .ok()?;
        let raw: [u8; 2] = bytes.get(..2)?.try_into().ok()?;
        Some(u16::from_le_bytes(raw))
    }

    fn mkbp_switches(&self, info_type: u8) -> Option<u32> {
        if !self.is_native() {
            return None;
        }
        let version = self.highest_version(EC_CMD_MKBP_INFO, 1)?;
        if version < 1 {
            return None;
        }
        let params = EcParamsMkbpInfo {
            info_type,
            event_type: EC_MKBP_EVENT_SWITCH,
        };
        let bytes = self
            .cmd(version, EC_CMD_MKBP_INFO, as_bytes(&params), 4)
            .ok()?;
        let raw: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
        Some(u32::from_le_bytes(raw))
    }

    pub fn snapshot(&self) -> StatusSnapshot {
        let temps = self.temps();
        let max_temp = temps.iter().filter_map(|t| t.celsius).max();
        StatusSnapshot {
            temps,
            max_temp,
            fans: self.fans(),
            keyboard_backlight: self.keyboard_backlight(),
            top_row_mode: self.top_row_mode(),
            battery: self.battery(),
            charge: self.charge_control(),
        }
    }
}

fn fan_pwm_index(fan_idx: u8) -> u8 {
    // Brya baseboards place the fan on PWM channel 4, after the LEDs and
    // keyboard backlight. Other boards usually map fan N to generic PWM N.
    const BRYA_BOARDS: &[&str] = &[
        "agah",
        "anahera",
        "anahera4es",
        "banshee",
        "brya0",
        "crota",
        "dochi",
        "felwinter",
        "gimble",
        "gimble4es",
        "kano",
        "marasov",
        "mithrax",
        "omnigul",
        "osiris",
        "primus",
        "redrix",
        "redrix4es",
        "skolas",
        "skolas4es",
        "taeko",
        "taeko4es",
        "taniks",
        "vell",
        "volmar",
        "xol",
        "zydron",
    ];
    if fan_idx == 0 {
        let board = board_name().to_ascii_lowercase();
        if BRYA_BOARDS.iter().any(|name| *name == board) {
            return 4;
        }
    }
    fan_idx
}

fn pd_max_power_mw(info: &EcResponseUsbPdPowerInfo) -> u32 {
    // USB_PD_POWER_INFO reports max_power in microwatts: mV * mA.
    if info.max_power > 0 {
        info.max_power / 1000
    } else {
        u32::from(info.meas.voltage_max) * u32::from(info.meas.current_max) / 1000
    }
}

fn le_i32(bytes: &[u8], offset: usize) -> Option<i32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(i32::from_le_bytes(slice.try_into().ok()?))
}

fn ectool_hello() -> Result<(), String> {
    let output = execute::run_ectool(&["hello"])?;
    if output.to_lowercase().contains("hello") {
        Ok(())
    } else {
        Err(format!("Unexpected hello response: {output}"))
    }
}

/// Current firmware reports live enable state separately from brightness.
/// A successful GET still has a usable percent when the light is off.
fn keyboard_backlight_percent(resp: EcResponseKeyboardBacklight) -> u8 {
    resp.percent.min(100)
}

/// Convert an EC temperature memmap byte. Unstuffed and uncalibrated
/// sensors are omitted: Link's TMP006 object channels stay at 0xfc, and
/// Linux hwmon already hides those as "No data available".
fn temp_from_memmap(value: u8) -> Option<(Option<i16>, String)> {
    match value {
        EC_TEMP_SENSOR_NOT_PRESENT | EC_TEMP_SENSOR_NOT_CALIBRATED => None,
        EC_TEMP_SENSOR_ERROR => Some((None, "error".into())),
        EC_TEMP_SENSOR_NOT_POWERED => Some((None, "not powered".into())),
        v => Some((Some(v as i16 - 73), "ok".into())),
    }
}

/// SMBIOS chassis types that ship with a built-in keyboard.
fn chassis_has_keyboard(chassis_type: u8) -> bool {
    matches!(chassis_type, 8 | 9 | 10 | 14 | 31 | 32)
}

fn host_builtin_keyboard() -> bool {
    chassis_type().is_some_and(chassis_has_keyboard)
}

fn chassis_type() -> Option<u8> {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/sys/class/dmi/id/chassis_type")
            .ok()
            .and_then(|text| text.trim().parse().ok())
    }
    #[cfg(windows)]
    {
        windows_chassis_type()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

#[cfg(windows)]
fn windows_chassis_type() -> Option<u8> {
    use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;

    const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
    let size = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if size < 8 {
        return None;
    }
    let mut buf = vec![0u8; size as usize];
    let written = unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr(), size) };
    if written < 8 || written > size {
        return None;
    }
    let table_len = u32::from_le_bytes(buf[4..8].try_into().ok()?) as usize;
    let table = buf.get(8..8 + table_len.min(buf.len().saturating_sub(8)))?;
    smbios_chassis_type(table)
}

#[cfg(any(windows, test))]
fn smbios_chassis_type(table: &[u8]) -> Option<u8> {
    let mut offset = 0;
    while offset + 4 <= table.len() {
        let kind = table[offset];
        let len = table[offset + 1] as usize;
        if len < 4 || offset + len > table.len() {
            return None;
        }
        if kind == 3 && len > 5 {
            return Some(table[offset + 5] & 0x7f);
        }
        offset += len;
        while offset + 1 < table.len() && !(table[offset] == 0 && table[offset + 1] == 0) {
            offset += 1;
        }
        offset = offset.saturating_add(2);
        if kind == 127 {
            break;
        }
    }
    None
}

pub fn board_name() -> String {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        use winreg::RegKey;
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        return hklm
            .open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS")
            .and_then(|bios| bios.get_value::<String, _>("BaseBoardProduct"))
            .unwrap_or_else(|_| "Unknown".into());
    }
    #[cfg(target_os = "linux")]
    {
        std::fs::read_to_string("/sys/class/dmi/id/product_name")
            .unwrap_or_else(|_| "Unknown".into())
            .trim()
            .to_string()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        "Unknown".into()
    }
}

fn rgb_type_name(value: u8) -> String {
    match value {
        1 => "PER_KEY".into(),
        2 => "FOUR_ZONES_40_LEDS".into(),
        3 => "FOUR_ZONES_12_LEDS".into(),
        4 => "FOUR_ZONES_4_LEDS".into(),
        _ => "UNKNOWN".into(),
    }
}

fn charge_mode_name(mode: u32) -> String {
    match mode {
        0 => "normal".into(),
        1 => "idle".into(),
        2 => "discharge".into(),
        _ => "unknown".into(),
    }
}

fn power_role_name(role: u8) -> String {
    match role {
        0 => "sink".into(),
        1 => "source".into(),
        _ => format!("role {role}"),
    }
}

fn pd_power_role_name(role: u8) -> String {
    match role {
        USB_PD_PORT_POWER_DISCONNECTED => "disconnected".into(),
        USB_PD_PORT_POWER_SOURCE => "source".into(),
        USB_PD_PORT_POWER_SINK | USB_PD_PORT_POWER_SINK_NOT_CHARGING => "sink".into(),
        _ => format!("role {role}"),
    }
}

fn data_role_name(role: u8) -> String {
    match role {
        0 => "UFP".into(),
        1 => "DFP".into(),
        _ => format!("role {role}"),
    }
}

fn decode_cbi(bytes: &[u8]) -> String {
    if bytes
        .iter()
        .all(|b| b.is_ascii_graphic() || *b == 0 || *b == b' ')
    {
        c_string(bytes)
    } else if bytes.len() >= 4 {
        u32::from_le_bytes(bytes[..4].try_into().unwrap()).to_string()
    } else {
        format!("{bytes:?}")
    }
}

fn capture_line(text: &str, prefix: &str) -> String {
    text.lines()
        .find(|line| line.contains(prefix))
        .map(|line| line.split(':').nth(1).unwrap_or("").trim().to_string())
        .unwrap_or_default()
}

fn parse_ectool_temps() -> Vec<TempReading> {
    execute::run_ectool(&["temps", "all"])
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() || line.starts_with("--") {
                return None;
            }
            let name = line.split_whitespace().next()?.to_string();
            let celsius = line
                .split("C)")
                .next()
                .and_then(|s| s.split_whitespace().last())
                .and_then(|s| s.parse().ok());
            Some(TempReading {
                name,
                celsius,
                status: "ok".into(),
            })
        })
        .collect()
}

fn parse_ectool_fans() -> Vec<FanReading> {
    execute::run_ectool(&["pwmgetfanrpm", "all"])
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            if parts.len() >= 4 && parts[0] == "Fan" {
                Some(FanReading {
                    index: parts[1].parse().unwrap_or(0),
                    rpm: parts[3].parse().ok(),
                    status: "ok".into(),
                    ..Default::default()
                })
            } else if line.contains("stalled") {
                Some(FanReading {
                    status: "stalled".into(),
                    ..Default::default()
                })
            } else {
                None
            }
        })
        .collect()
}

fn parse_ectool_charge() -> ChargeControl {
    match execute::run_ectool(&["chargecontrol"]) {
        Ok(text) => {
            let mut charge = ChargeControl {
                supported: true,
                version: 2,
                ..Default::default()
            };
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("Charge mode = ") {
                    charge.mode = rest
                        .split_whitespace()
                        .next()
                        .unwrap_or("unknown")
                        .to_lowercase();
                }
                if line.contains("Battery sustainer") {
                    charge.sustain_enabled = line.contains("on");
                    if let Some(range) = line.split('(').nth(1) {
                        let nums: Vec<i8> = range
                            .split(|c: char| !c.is_ascii_digit() && c != '-')
                            .filter_map(|s| s.parse().ok())
                            .collect();
                        if nums.len() >= 2 {
                            charge.lower = nums[0];
                            charge.upper = nums[1];
                        }
                    }
                }
            }
            charge
        }
        Err(_) => ChargeControl::default(),
    }
}

fn parse_ectool_usb() -> Vec<UsbPortStatus> {
    let mut ports = Vec::new();
    for port in 0..4u8 {
        let Ok(text) = execute::run_ectool(&["typecstatus", &port.to_string()])
            .or_else(|_| execute::run_ectool(&["pd", &port.to_string()]))
        else {
            break;
        };
        let lower = text.to_lowercase();
        ports.push(UsbPortStatus {
            port,
            connected: lower.contains("connected") && !lower.contains("disconnected"),
            power_role: if lower.contains("source") {
                "source".into()
            } else {
                "sink".into()
            },
            data_role: if lower.contains("dfp") {
                "DFP".into()
            } else {
                "UFP".into()
            },
            tc_state: text.lines().next().unwrap_or("").trim().to_string(),
            ..Default::default()
        });
    }
    ports
}

fn parse_ectool_battery() -> BatteryStatus {
    let text = execute::run_ectool(&["battery"]).unwrap_or_default();
    let mut status = BatteryStatus {
        present: !text.is_empty(),
        ..Default::default()
    };
    for line in text.lines() {
        let lower = line.to_lowercase();
        let value = line.split(':').nth(1).unwrap_or("").trim();
        if lower.contains("state of charge") {
            status.soc = line
                .split_whitespace()
                .find_map(|p| p.trim_end_matches('%').parse().ok())
                .unwrap_or(0);
        } else if lower.contains("design capacity") {
            status.design_capacity_mah = parse_leading_i32(value);
        } else if lower.contains("last full charge") || lower.contains("full capacity") {
            status.full_charge_mah = parse_leading_i32(value);
        } else if lower.contains("remaining capacity") || lower.contains("present capacity") {
            status.remaining_mah = parse_leading_i32(value);
        } else if lower.contains("design voltage") {
            status.design_voltage_mv = parse_leading_i32(value);
        } else if lower.contains("cycle count") {
            status.cycle_count = parse_leading_i32(value).map(|v| v as u32);
        } else if lower.contains("manufacturer") {
            status.manufacturer = value.to_string();
        } else if lower.contains("device name") || lower.contains("model") {
            status.model = value.to_string();
        } else if lower.contains("serial") {
            status.serial = value.to_string();
        } else if lower.contains("chemistry") || lower.contains("battery type") {
            status.chemistry = value.to_string();
        }
    }
    status
}

fn parse_leading_i32(value: &str) -> Option<i32> {
    value
        .split_whitespace()
        .next()
        .and_then(|part| part.parse().ok())
}

fn battery_state(flag: u8, present: bool) -> String {
    if !present {
        return String::new();
    }
    if flag & EC_BATT_FLAG_LEVEL_CRITICAL != 0 {
        "critical".into()
    } else if flag & EC_BATT_FLAG_CHARGING != 0 {
        "charging".into()
    } else if flag & EC_BATT_FLAG_DISCHARGING != 0 {
        "discharging".into()
    } else {
        "idle".into()
    }
}

fn parse_battery_static(version: u32, bytes: &[u8]) -> Option<BatteryStatus> {
    let mut status = BatteryStatus::default();
    match version {
        2 => {
            let info = from_bytes::<EcResponseBatteryStaticV2>(bytes).ok()?;
            status.design_capacity_mah = nonzero_u16(info.design_capacity);
            status.design_voltage_mv = nonzero_u16(info.design_voltage);
            status.cycle_count = Some(info.cycle_count);
            status.manufacturer = c_string(&info.manufacturer);
            status.model = c_string(&info.model);
            status.serial = c_string(&info.serial);
            status.chemistry = c_string(&info.chemistry);
        }
        1 => {
            let info = from_bytes::<EcResponseBatteryStaticV1>(bytes).ok()?;
            status.design_capacity_mah = nonzero_u16(info.design_capacity);
            status.design_voltage_mv = nonzero_u16(info.design_voltage);
            status.cycle_count = Some(info.cycle_count);
            status.manufacturer = c_string(&info.manufacturer);
            status.model = c_string(&info.model);
            status.serial = c_string(&info.serial);
            status.chemistry = c_string(&info.kind);
        }
        _ => {
            let info = from_bytes::<EcResponseBatteryStatic>(bytes).ok()?;
            status.design_capacity_mah = nonzero_u16(info.design_capacity);
            status.design_voltage_mv = nonzero_u16(info.design_voltage);
            status.cycle_count = Some(info.cycle_count);
            status.manufacturer = c_string(&info.manufacturer);
            status.model = c_string(&info.model);
            status.serial = c_string(&info.serial);
            status.chemistry = c_string(&info.kind);
        }
    }
    // Link firmware accepts BATTERY_GET_STATIC v0 and returns design
    // capacity 2 with no voltage or strings. That stub must not replace
    // the live memmap values, or health becomes last-full / 2.
    if battery_static_usable(&status) {
        Some(status)
    } else {
        None
    }
}

fn battery_static_usable(status: &BatteryStatus) -> bool {
    let voltage_ok = status
        .design_voltage_mv
        .is_some_and(|mv| (2500..=20000).contains(&mv));
    let capacity_ok = status
        .design_capacity_mah
        .is_some_and(|mah| (100..=200_000).contains(&mah));
    voltage_ok && capacity_ok
}

fn nonzero_u16(value: u16) -> Option<i32> {
    if value == 0 {
        None
    } else {
        Some(value as i32)
    }
}

fn top_row_mode_name(mode: u8) -> Option<String> {
    match mode {
        KEYBD_TOP_ROW_ACTION => Some("vivaldi".into()),
        KEYBD_TOP_ROW_FUNCTION => Some("fn".into()),
        _ => None,
    }
}

fn parse_ectool_top_row(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    if lower.contains("function") || lower.contains("f1") {
        Some("fn".into())
    } else if lower.contains("action") || lower.contains("vivaldi") {
        Some("vivaldi".into())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laptop_chassis_types_have_a_keyboard() {
        assert!(chassis_has_keyboard(9));
        assert!(chassis_has_keyboard(10));
        assert!(chassis_has_keyboard(31));
        assert!(!chassis_has_keyboard(3));
        assert!(!chassis_has_keyboard(13));
    }

    #[test]
    fn reads_chassis_type_from_smbios_enclosure() {
        // Type 3, length 9, handle 0, manufacturer 1, chassis type 9 (laptop).
        let table = [
            3, 9, 0, 0, 1, 9, 0, 0, 0, // formatted area
            b'G', b'O', b'O', b'G', 0, // manufacturer string
            0, // end of strings
            127, 4, 0, 0, // end of table
            0, 0,
        ];
        assert_eq!(smbios_chassis_type(&table), Some(9));
    }

    #[test]
    fn hides_uncalibrated_temperature_sensors() {
        assert_eq!(temp_from_memmap(0x76), Some((Some(45), "ok".into())));
        assert_eq!(temp_from_memmap(EC_TEMP_SENSOR_NOT_PRESENT), None);
        assert_eq!(temp_from_memmap(EC_TEMP_SENSOR_NOT_CALIBRATED), None);
        assert_eq!(
            temp_from_memmap(EC_TEMP_SENSOR_ERROR),
            Some((None, "error".into()))
        );
        assert_eq!(
            temp_from_memmap(EC_TEMP_SENSOR_NOT_POWERED),
            Some((None, "not powered".into()))
        );
    }

    #[test]
    fn keyboard_backlight_uses_percent_when_disabled() {
        let mut off = EcResponseKeyboardBacklight::default();
        off.percent = 0;
        off.enabled = 0;
        assert_eq!(keyboard_backlight_percent(off), 0);

        let mut lid_closed = EcResponseKeyboardBacklight::default();
        lid_closed.percent = 40;
        lid_closed.enabled = 0;
        assert_eq!(keyboard_backlight_percent(lid_closed), 40);

        let mut on = EcResponseKeyboardBacklight::default();
        on.percent = 70;
        on.enabled = 1;
        assert_eq!(keyboard_backlight_percent(on), 70);
    }

    #[test]
    fn rejects_stub_battery_static_info() {
        // Link returns SUCCESS for v0 with design capacity 2 and zeros.
        let mut stub = vec![0u8; std::mem::size_of::<EcResponseBatteryStatic>()];
        stub[0] = 2;
        assert!(parse_battery_static(0, &stub).is_none());

        let mut real = EcResponseBatteryStatic::default();
        real.design_capacity = 8500;
        real.design_voltage = 7400;
        let parsed = parse_battery_static(0, as_bytes(&real)).expect("usable static info");
        assert_eq!(parsed.design_capacity_mah, Some(8500));
        assert_eq!(parsed.design_voltage_mv, Some(7400));
    }
}
