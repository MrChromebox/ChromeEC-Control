//! Packed Chrome EC host-command layouts used by the allowlisted GUI surface.
//! Structs follow chrome-ec / coreboot `ec_commands.h`.

#![allow(dead_code)]

/// Chrome EC host-command result codes from `enum ec_status`.
pub const EC_RES_SUCCESS: u32 = 0;
pub const EC_RES_INVALID_COMMAND: u32 = 1;
pub const EC_RES_ERROR: u32 = 2;
pub const EC_RES_INVALID_PARAM: u32 = 3;
pub const EC_RES_ACCESS_DENIED: u32 = 4;
pub const EC_RES_INVALID_RESPONSE: u32 = 5;
pub const EC_RES_INVALID_VERSION: u32 = 6;
pub const EC_RES_INVALID_CHECKSUM: u32 = 7;
pub const EC_RES_IN_PROGRESS: u32 = 8;
pub const EC_RES_UNAVAILABLE: u32 = 9;
pub const EC_RES_TIMEOUT: u32 = 10;
pub const EC_RES_OVERFLOW: u32 = 11;
pub const EC_RES_INVALID_HEADER: u32 = 12;
pub const EC_RES_REQUEST_TRUNCATED: u32 = 13;
pub const EC_RES_RESPONSE_TOO_BIG: u32 = 14;
pub const EC_RES_BUS_ERROR: u32 = 15;
pub const EC_RES_BUSY: u32 = 16;
pub const EC_RES_INVALID_HEADER_VERSION: u32 = 17;
pub const EC_RES_INVALID_HEADER_CRC: u32 = 18;
pub const EC_RES_INVALID_DATA_CRC: u32 = 19;
pub const EC_RES_DUP_UNAVAILABLE: u32 = 20;

pub const EC_CMD_HELLO: u16 = 0x0001;
pub const EC_CMD_GET_VERSION: u16 = 0x0002;
pub const EC_CMD_GET_CHIP_INFO: u16 = 0x0005;
pub const EC_CMD_READ_MEMMAP: u16 = 0x0007;
pub const EC_CMD_GET_CMD_VERSIONS: u16 = 0x0008;
pub const EC_CMD_GET_PROTOCOL_INFO: u16 = 0x000B;
pub const EC_CMD_GET_FEATURES: u16 = 0x000D;
pub const EC_CMD_PWM_GET_FAN_TARGET_RPM: u16 = 0x0020;
pub const EC_CMD_PWM_SET_FAN_TARGET_RPM: u16 = 0x0021;
pub const EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT: u16 = 0x0022;
pub const EC_CMD_PWM_SET_KEYBOARD_BACKLIGHT: u16 = 0x0023;
pub const EC_CMD_PWM_SET_FAN_DUTY: u16 = 0x0024;
pub const EC_CMD_PWM_GET_DUTY: u16 = 0x0026;
pub const EC_CMD_PWM_GET_FAN_DUTY: u16 = 0x0027;
pub const EC_CMD_LIGHTBAR_CMD: u16 = 0x0028;
pub const EC_CMD_LED_CONTROL: u16 = 0x0029;
pub const EC_CMD_USB_CHARGE_SET_MODE: u16 = 0x0030;
pub const EC_CMD_MOTION_SENSE_CMD: u16 = 0x002B;
pub const EC_CMD_MKBP_INFO: u16 = 0x0061;
pub const MOTIONSENSE_CMD_DUMP: u8 = 0;
pub const MOTIONSENSE_CMD_LID_ANGLE: u8 = 14;
pub const EC_MKBP_INFO_SUPPORTED: u8 = 1;
pub const EC_MKBP_INFO_CURRENT: u8 = 2;
pub const EC_MKBP_EVENT_SWITCH: u8 = 4;
pub const EC_MKBP_TABLET_MODE: u32 = 1 << 1;
pub const EC_CMD_THERMAL_AUTO_FAN_CTRL: u16 = 0x0052;
pub const EC_CMD_TEMP_SENSOR_GET_INFO: u16 = 0x0070;
pub const EC_CMD_CHARGE_CONTROL: u16 = 0x0096;
pub const EC_CMD_CONSOLE_SNAPSHOT: u16 = 0x0097;
pub const EC_CMD_CONSOLE_READ: u16 = 0x0098;
pub const EC_CMD_POWER_INFO: u16 = 0x009D;
pub const EC_CMD_CHARGE_STATE: u16 = 0x00A0;
pub const EC_CMD_CHARGE_CURRENT_LIMIT: u16 = 0x00A1;
pub const EC_CMD_GET_PANIC_INFO: u16 = 0x00D3;
pub const EC_CMD_USB_PD_CONTROL: u16 = 0x0101;
pub const EC_CMD_USB_PD_PORTS: u16 = 0x0102;
pub const EC_CMD_USB_PD_POWER_INFO: u16 = 0x0103;
pub const EC_CMD_CHARGE_PORT_COUNT: u16 = 0x0105;
pub const EC_CMD_GET_KEYBD_CONFIG: u16 = 0x012A;
pub const EC_CMD_KEYBD_TOP_ROW: u16 = 0x013F;
pub const KEYBD_TOP_ROW_ACTION: u8 = 0;
pub const KEYBD_TOP_ROW_FUNCTION: u8 = 1;
pub const EC_CMD_GET_CROS_BOARD_INFO: u16 = 0x011F;
pub const EC_CMD_TYPEC_STATUS: u16 = 0x0133;
pub const EC_CMD_DISPLAY_SOC: u16 = 0x0137;
pub const EC_CMD_RGBKBD: u16 = 0x013B;
pub const EC_CMD_BATTERY_GET_STATIC: u16 = 0x0600;

pub const EC_MEMMAP_TEMP_SENSOR: u8 = 0x00;
pub const EC_MEMMAP_FAN: u8 = 0x10;
pub const EC_MEMMAP_TEMP_SENSOR_B: u8 = 0x18;
pub const EC_MEMMAP_THERMAL_VERSION: u8 = 0x23;
pub const EC_MEMMAP_SWITCHES: u8 = 0x30;
pub const EC_MEMMAP_ACC_STATUS: u8 = 0x90;
pub const EC_MEMMAP_ACC_STATUS_PRESENCE_BIT: u8 = 1 << 7;
pub const EC_MEMMAP_ACC_DATA: u8 = 0x92;
pub const EC_LID_ANGLE_UNRELIABLE: u16 = 500;
pub const EC_TABLET_MODE_ANGLE: u16 = 180;
pub const EC_MEMMAP_BATT_VOLT: u8 = 0x40;
pub const EC_MEMMAP_BATT_RATE: u8 = 0x44;
pub const EC_MEMMAP_BATT_CAP: u8 = 0x48;
pub const EC_MEMMAP_BATT_FLAG: u8 = 0x4c;
pub const EC_MEMMAP_BATT_DCAP: u8 = 0x50;
pub const EC_MEMMAP_BATT_DVLT: u8 = 0x54;
pub const EC_MEMMAP_BATT_LFCC: u8 = 0x58;
pub const EC_MEMMAP_BATT_CCNT: u8 = 0x5c;
pub const EC_MEMMAP_BATT_MFGR: u8 = 0x60;
pub const EC_MEMMAP_BATT_MODEL: u8 = 0x68;
pub const EC_MEMMAP_BATT_SERIAL: u8 = 0x70;
pub const EC_MEMMAP_BATT_TYPE: u8 = 0x78;
pub const EC_MEMMAP_TEXT_MAX: u8 = 8;
pub const EC_MEMMAP_SIZE: usize = 255;
pub const EC_MEMMAP_BATT_UNKNOWN: i32 = -1;
pub const EC_COMM_TEXT_MAX: usize = 8;
pub const SBS_MAX_STR_OBJ_SIZE: usize = 32;

pub const EC_BATT_FLAG_AC_PRESENT: u8 = 0x01;
pub const EC_BATT_FLAG_BATT_PRESENT: u8 = 0x02;
pub const EC_BATT_FLAG_DISCHARGING: u8 = 0x04;
pub const EC_BATT_FLAG_CHARGING: u8 = 0x08;
pub const EC_BATT_FLAG_LEVEL_CRITICAL: u8 = 0x10;
pub const USB_PD_PORT_POWER_DISCONNECTED: u8 = 0;
pub const USB_PD_PORT_POWER_SOURCE: u8 = 1;
pub const USB_PD_PORT_POWER_SINK: u8 = 2;
pub const USB_PD_PORT_POWER_SINK_NOT_CHARGING: u8 = 3;
pub const PD_CTRL_RESP_ENABLED_CONNECTED: u8 = 1 << 1;
pub const PD_CTRL_RESP_ROLE_POWER: u8 = 1 << 0;
pub const PD_CTRL_RESP_ROLE_DATA: u8 = 1 << 1;
pub const USB_CHG_TYPE_DEDICATED: u8 = 10;
pub const PD_POWER_CHARGING_PORT: u8 = 0xff;
/// Protocol 3 payload max: 256-byte packet minus the 8-byte header.
/// LPC/eSPI host commands size `response_max` to this window, so variable
/// replies such as console, CBI, and panic data must offer the full buffer.
pub const EC_MAX_RESPONSE_SIZE: usize = 248;

pub const EC_TEMP_SENSOR_ENTRIES: usize = 16;
pub const EC_TEMP_SENSOR_B_ENTRIES: usize = 8;
pub const EC_FAN_SPEED_ENTRIES: usize = 4;
pub const EC_TEMP_SENSOR_NOT_PRESENT: u8 = 0xff;
pub const EC_TEMP_SENSOR_ERROR: u8 = 0xfe;
pub const EC_TEMP_SENSOR_NOT_POWERED: u8 = 0xfd;
pub const EC_TEMP_SENSOR_NOT_CALIBRATED: u8 = 0xfc;
pub const EC_FAN_SPEED_NOT_PRESENT: u16 = 0xffff;
pub const EC_FAN_SPEED_STALLED: u16 = 0xfffe;

pub const EC_FEATURE_PWM_FAN: u8 = 2;
pub const EC_FEATURE_PWM_KEYB: u8 = 3;
pub const EC_FEATURE_KEYB: u8 = 7;
pub const EC_FEATURE_LIGHTBAR: u8 = 4;
pub const EC_FEATURE_LED: u8 = 5;
pub const EC_FEATURE_THERMAL: u8 = 10;
pub const EC_FEATURE_CHARGER: u8 = 16;
pub const EC_FEATURE_BATTERY: u8 = 17;
pub const EC_FEATURE_USB_PD: u8 = 22;
pub const EC_FEATURE_MOTION_SENSE: u8 = 6;

pub const EC_RGBKBD_SUBCMD_CLEAR: u8 = 1;
pub const EC_RGBKBD_SUBCMD_DEMO: u8 = 2;
pub const EC_RGBKBD_SUBCMD_SET_SCALE: u8 = 3;
pub const EC_RGBKBD_SUBCMD_GET_CONFIG: u8 = 4;
pub const EC_RGBKBD_TYPE_UNKNOWN: u8 = 0;

pub const LIGHTBAR_CMD_VERSION: u8 = 12;
pub const LIGHTBAR_CMD_GET_BRIGHTNESS: u8 = 13;

pub const CHARGE_CONTROL_NORMAL: u32 = 0;
pub const CHARGE_CONTROL_IDLE: u32 = 1;
pub const CHARGE_CONTROL_DISCHARGE: u32 = 2;
pub const EC_CHARGE_CONTROL_CMD_SET: u8 = 0;
pub const EC_CHARGE_CONTROL_CMD_GET: u8 = 1;

pub const CHARGE_STATE_CMD_GET_STATE: u8 = 0;
pub const EC_AUTO_FAN_CONTROL_CMD_SET: u8 = 0;
pub const EC_AUTO_FAN_CONTROL_CMD_GET: u8 = 1;
pub const EC_PWM_TYPE_GENERIC: u8 = 0;
pub const EC_PWM_MAX_DUTY: u32 = 0xffff;

pub const EC_LED_COLOR_COUNT: usize = 6;
pub const EC_LED_FLAG_QUERY: u8 = 1;
pub const EC_LED_FLAG_AUTO: u8 = 2;
pub const EC_LED_ID_BATTERY: u8 = 0;
pub const EC_LED_ID_POWER: u8 = 1;
pub const EC_LED_COLOR_RED: usize = 0;
pub const EC_LED_COLOR_GREEN: usize = 1;
pub const EC_LED_COLOR_BLUE: usize = 2;
pub const EC_LED_COLOR_YELLOW: usize = 3;
pub const EC_LED_COLOR_WHITE: usize = 4;
pub const EC_LED_COLOR_AMBER: usize = 5;

/// Host commands the GUI may send. Flash, reboot, GPIO, I2C, CBI write,
/// battery cutoff, and raw passthrough stay off this list.
pub const ALLOWED_COMMANDS: &[u16] = &[
    EC_CMD_HELLO,
    EC_CMD_GET_VERSION,
    EC_CMD_GET_CHIP_INFO,
    EC_CMD_READ_MEMMAP,
    EC_CMD_GET_CMD_VERSIONS,
    EC_CMD_GET_PROTOCOL_INFO,
    EC_CMD_GET_FEATURES,
    EC_CMD_PWM_GET_FAN_TARGET_RPM,
    EC_CMD_PWM_SET_FAN_TARGET_RPM,
    EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT,
    EC_CMD_PWM_SET_KEYBOARD_BACKLIGHT,
    EC_CMD_PWM_SET_FAN_DUTY,
    EC_CMD_PWM_GET_DUTY,
    EC_CMD_PWM_GET_FAN_DUTY,
    EC_CMD_LIGHTBAR_CMD,
    EC_CMD_LED_CONTROL,
    EC_CMD_USB_CHARGE_SET_MODE,
    EC_CMD_THERMAL_AUTO_FAN_CTRL,
    EC_CMD_TEMP_SENSOR_GET_INFO,
    EC_CMD_CHARGE_CONTROL,
    EC_CMD_CONSOLE_SNAPSHOT,
    EC_CMD_CONSOLE_READ,
    EC_CMD_POWER_INFO,
    EC_CMD_CHARGE_STATE,
    EC_CMD_CHARGE_CURRENT_LIMIT,
    EC_CMD_GET_PANIC_INFO,
    EC_CMD_USB_PD_CONTROL,
    EC_CMD_USB_PD_PORTS,
    EC_CMD_USB_PD_POWER_INFO,
    EC_CMD_CHARGE_PORT_COUNT,
    EC_CMD_GET_CROS_BOARD_INFO,
    EC_CMD_MOTION_SENSE_CMD,
    EC_CMD_MKBP_INFO,
    EC_CMD_TYPEC_STATUS,
    EC_CMD_DISPLAY_SOC,
    EC_CMD_RGBKBD,
    EC_CMD_BATTERY_GET_STATIC,
    EC_CMD_KEYBD_TOP_ROW,
];

pub fn command_allowed(cmd: u16) -> bool {
    ALLOWED_COMMANDS.contains(&cmd)
}

fn command_label(cmd: u16) -> &'static str {
    match cmd {
        EC_CMD_HELLO => "the EC hello check",
        EC_CMD_GET_VERSION => "EC firmware versions",
        EC_CMD_GET_CHIP_INFO => "EC chip information",
        EC_CMD_READ_MEMMAP => "the EC memory map",
        EC_CMD_GET_CMD_VERSIONS => "EC command versions",
        EC_CMD_GET_PROTOCOL_INFO => "EC protocol information",
        EC_CMD_GET_FEATURES => "EC feature flags",
        EC_CMD_PWM_GET_FAN_TARGET_RPM | EC_CMD_PWM_SET_FAN_TARGET_RPM => "fan RPM control",
        EC_CMD_PWM_GET_KEYBOARD_BACKLIGHT | EC_CMD_PWM_SET_KEYBOARD_BACKLIGHT => {
            "keyboard backlight"
        }
        EC_CMD_PWM_SET_FAN_DUTY | EC_CMD_PWM_GET_DUTY | EC_CMD_PWM_GET_FAN_DUTY => {
            "fan duty control"
        }
        EC_CMD_LIGHTBAR_CMD => "the lightbar",
        EC_CMD_LED_CONTROL => "LED control",
        EC_CMD_USB_CHARGE_SET_MODE => "USB charge mode",
        EC_CMD_MOTION_SENSE_CMD => "motion sensors",
        EC_CMD_MKBP_INFO => "keyboard event info",
        EC_CMD_THERMAL_AUTO_FAN_CTRL => "automatic fan control",
        EC_CMD_TEMP_SENSOR_GET_INFO => "temperature sensor information",
        EC_CMD_CHARGE_CONTROL => "charge control",
        EC_CMD_CONSOLE_SNAPSHOT | EC_CMD_CONSOLE_READ => "the EC console log",
        EC_CMD_POWER_INFO => "power information",
        EC_CMD_CHARGE_STATE => "charge state",
        EC_CMD_CHARGE_CURRENT_LIMIT => "a charge current limit",
        EC_CMD_GET_PANIC_INFO => "panic information",
        EC_CMD_USB_PD_CONTROL
        | EC_CMD_USB_PD_PORTS
        | EC_CMD_USB_PD_POWER_INFO
        | EC_CMD_CHARGE_PORT_COUNT
        | EC_CMD_TYPEC_STATUS => "USB-C port status",
        EC_CMD_GET_KEYBD_CONFIG => "keyboard configuration",
        EC_CMD_KEYBD_TOP_ROW => "top-row key control",
        EC_CMD_GET_CROS_BOARD_INFO => "CBI",
        EC_CMD_DISPLAY_SOC => "display battery percentage",
        EC_CMD_RGBKBD => "RGB keyboard control",
        EC_CMD_BATTERY_GET_STATIC => "battery information",
        _ => "that command",
    }
}

/// Turn a non-zero Chrome EC result into a message the GUI can show.
pub fn command_result_error(command: u16, result: u32) -> String {
    let what = command_label(command);
    match result {
        EC_RES_INVALID_COMMAND => format!("This EC does not support {what}."),
        EC_RES_ERROR => format!("The EC reported an error while handling {what}."),
        EC_RES_INVALID_PARAM => format!("The EC rejected a parameter for {what}."),
        EC_RES_ACCESS_DENIED => format!("The EC denied access to {what}."),
        EC_RES_INVALID_RESPONSE => format!("The EC returned an invalid response for {what}."),
        EC_RES_INVALID_VERSION => {
            format!("This EC does not support the requested version of {what}.")
        }
        EC_RES_INVALID_CHECKSUM | EC_RES_INVALID_HEADER_CRC | EC_RES_INVALID_DATA_CRC => {
            format!("The EC communication checksum failed while handling {what}.")
        }
        EC_RES_IN_PROGRESS => format!("The EC is still processing {what}."),
        EC_RES_UNAVAILABLE => format!("The EC has no data for {what}."),
        EC_RES_TIMEOUT => format!("The EC timed out while handling {what}."),
        EC_RES_OVERFLOW => format!("The EC ran out of space while handling {what}."),
        EC_RES_INVALID_HEADER | EC_RES_INVALID_HEADER_VERSION => {
            format!("The EC rejected the request header for {what}.")
        }
        EC_RES_REQUEST_TRUNCATED => format!("The EC received an incomplete request for {what}."),
        EC_RES_RESPONSE_TOO_BIG => format!("The EC response for {what} was too large."),
        EC_RES_BUS_ERROR => format!("The EC communication bus failed while handling {what}."),
        EC_RES_BUSY => format!("The EC is busy. Try {what} again."),
        EC_RES_DUP_UNAVAILABLE => {
            format!("The EC could not resend the previous response for {what}.")
        }
        other => format!("The EC returned status {other} for {what}."),
    }
}

pub fn feature_set(flags: [u32; 2], bit: u8) -> bool {
    if bit < 32 {
        flags[0] & (1 << bit) != 0
    } else {
        flags[1] & (1 << (bit - 32)) != 0
    }
}

/// Trust GET_FEATURES when the EC returns a bitmap. A clear bit means the
/// SKU lacks the device even if shared firmware still registers the host
/// command. Probe the command only when GET_FEATURES is unavailable.
pub fn feature_or_command(features: Option<[u32; 2]>, bit: u8, command_present: bool) -> bool {
    match features {
        Some(flags) => feature_set(flags, bit),
        None => command_present,
    }
}

pub fn c_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).trim().to_string()
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsHello {
    pub in_data: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseHello {
    pub out_data: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseGetVersion {
    pub version_string_ro: [u8; 32],
    pub version_string_rw: [u8; 32],
    pub reserved: [u8; 32],
    pub current_image: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseChipInfo {
    pub vendor: [u8; 32],
    pub name: [u8; 32],
    pub revision: [u8; 32],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsReadMemmap {
    pub offset: u8,
    pub size: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsGetCmdVersionsV1 {
    pub cmd: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsMkbpInfo {
    pub info_type: u8,
    pub event_type: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsMotionSenseDump {
    pub cmd: u8,
    pub max_sensor_count: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsMotionSenseLidAngle {
    pub cmd: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseGetCmdVersions {
    pub version_mask: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseGetFeatures {
    pub flags: [u32; 2],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseProtocolInfo {
    pub protocol_versions: u32,
    pub max_request_packet_size: u16,
    pub max_response_packet_size: u16,
    pub flags: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseKeyboardBacklight {
    pub percent: u8,
    pub enabled: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsKeyboardBacklight {
    pub percent: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsKeybdTopRow {
    pub mode: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseKeybdTopRow {
    pub mode: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsFanDutyV1 {
    pub percent: u32,
    pub fan_idx: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsFanDutyV0 {
    pub percent: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsFanRpmV1 {
    pub rpm: u32,
    pub fan_idx: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsFanRpmV0 {
    pub rpm: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsGetFanDuty {
    pub fan_idx: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseGetFanRpm {
    pub rpm: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseGetFanDuty {
    pub percent: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsPwmGetDuty {
    pub pwm_type: u8,
    pub index: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponsePwmGetDuty {
    pub duty: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsAutoFanV1 {
    pub fan_idx: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsAutoFanV2 {
    pub fan_idx: u8,
    pub cmd: u8,
    pub set_auto: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseAutoFan {
    pub is_auto: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsTempSensorInfo {
    pub id: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseTempSensorInfo {
    pub sensor_name: [u8; 32],
    pub sensor_type: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsChargeControl {
    pub mode: u32,
    pub cmd: u8,
    pub flags: u8,
    pub sustain_lower: i8,
    pub sustain_upper: i8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseChargeControl {
    pub mode: u32,
    pub sustain_lower: i8,
    pub sustain_upper: i8,
    pub flags: u8,
    pub reserved: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsChargeState {
    pub cmd: u8,
    pub param: u32,
    pub value: u32,
    pub chgnum: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseChargeState {
    pub ac: i32,
    pub chg_voltage: i32,
    pub chg_current: i32,
    pub chg_input_current: i32,
    pub batt_state_of_charge: i32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsCurrentLimit {
    pub limit: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponsePowerInfoV1 {
    pub system_power_source: u8,
    pub battery_soc: u8,
    pub ac_adapter_100pct: u8,
    pub ac_adapter_10ms: u8,
    pub battery_1cd: u8,
    pub rop_avg: u8,
    pub rop_peak: u8,
    pub nominal_charger_eff: u8,
    pub rop_avg_eff: u8,
    pub rop_peak_eff: u8,
    pub soc_avg_eff: u8,
    pub soc_peak_eff: u8,
    pub batt_dbpt_support_level: u8,
    pub batt_dbpt_max_peak_power: u8,
    pub batt_dbpt_sus_peak_power: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseDisplaySoc {
    pub display_soc: i16,
    pub full_factor: i16,
    pub shutdown_soc: i16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsBatteryStatic {
    pub index: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct EcResponseBatteryStatic {
    pub design_capacity: u16,
    pub design_voltage: u16,
    pub manufacturer: [u8; EC_COMM_TEXT_MAX],
    pub model: [u8; EC_COMM_TEXT_MAX],
    pub serial: [u8; EC_COMM_TEXT_MAX],
    pub kind: [u8; EC_COMM_TEXT_MAX],
    pub cycle_count: u32,
}

impl Default for EcResponseBatteryStatic {
    fn default() -> Self {
        Self {
            design_capacity: 0,
            design_voltage: 0,
            manufacturer: [0; EC_COMM_TEXT_MAX],
            model: [0; EC_COMM_TEXT_MAX],
            serial: [0; EC_COMM_TEXT_MAX],
            kind: [0; EC_COMM_TEXT_MAX],
            cycle_count: 0,
        }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct EcResponseBatteryStaticV1 {
    pub design_capacity: u16,
    pub design_voltage: u16,
    pub cycle_count: u32,
    pub manufacturer: [u8; 12],
    pub model: [u8; 12],
    pub serial: [u8; 12],
    pub kind: [u8; 12],
}

impl Default for EcResponseBatteryStaticV1 {
    fn default() -> Self {
        Self {
            design_capacity: 0,
            design_voltage: 0,
            cycle_count: 0,
            manufacturer: [0; 12],
            model: [0; 12],
            serial: [0; 12],
            kind: [0; 12],
        }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct EcResponseBatteryStaticV2 {
    pub design_capacity: u16,
    pub design_voltage: u16,
    pub cycle_count: u32,
    pub manufacturer: [u8; SBS_MAX_STR_OBJ_SIZE],
    pub model: [u8; SBS_MAX_STR_OBJ_SIZE],
    pub serial: [u8; SBS_MAX_STR_OBJ_SIZE],
    pub chemistry: [u8; SBS_MAX_STR_OBJ_SIZE],
}

impl Default for EcResponseBatteryStaticV2 {
    fn default() -> Self {
        Self {
            design_capacity: 0,
            design_voltage: 0,
            cycle_count: 0,
            manufacturer: [0; SBS_MAX_STR_OBJ_SIZE],
            model: [0; SBS_MAX_STR_OBJ_SIZE],
            serial: [0; SBS_MAX_STR_OBJ_SIZE],
            chemistry: [0; SBS_MAX_STR_OBJ_SIZE],
        }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct RgbS {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct EcParamsRgbkbd {
    pub subcmd: u8,
    pub payload: [u8; 4],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseRgbkbd {
    pub rgbkbd_type: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseUsbPdPorts {
    pub num_ports: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsUsbPdPowerInfo {
    pub port: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct UsbChgMeasures {
    pub voltage_max: u16,
    pub voltage_now: u16,
    pub current_max: u16,
    pub current_lim: u16,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseUsbPdPowerInfo {
    pub role: u8,
    pub chg_type: u8,
    pub dualrole: u8,
    pub reserved1: u8,
    pub meas: UsbChgMeasures,
    pub max_power: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsUsbPdControl {
    pub port: u8,
    pub role: u8,
    pub mux: u8,
    pub swap: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseUsbPdControl {
    pub enabled: u8,
    pub role: u8,
    pub polarity: u8,
    pub state: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
pub struct EcResponseUsbPdControlV1 {
    pub enabled: u8,
    pub role: u8,
    pub polarity: u8,
    pub state: [u8; 32],
}

impl Default for EcResponseUsbPdControlV1 {
    fn default() -> Self {
        Self {
            enabled: 0,
            role: 0,
            polarity: 0,
            state: [0; 32],
        }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsTypecStatus {
    pub port: u8,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseTypecStatus {
    pub pd_enabled: u8,
    pub dev_connected: u8,
    pub sop_connected: u8,
    pub source_cap_count: u8,
    pub power_role: u8,
    pub data_role: u8,
    pub vconn_role: u8,
    pub sink_cap_count: u8,
    pub polarity: u8,
    pub cc_state: u8,
    pub dp_pin: u8,
    pub mux_state: u8,
    pub tc_state: [u8; 32],
    pub events: u32,
    pub sop_revision: u16,
    pub sop_prime_revision: u16,
    pub source_cap_pdos: [u32; 7],
    pub sink_cap_pdos: [u32; 7],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsGetCbi {
    pub tag: u32,
    pub flag: u32,
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsLedControl {
    pub led_id: u8,
    pub flags: u8,
    pub brightness: [u8; EC_LED_COLOR_COUNT],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcResponseLedControl {
    pub brightness_range: [u8; EC_LED_COLOR_COUNT],
}

#[repr(C, packed)]
#[derive(Clone, Copy, Default)]
pub struct EcParamsConsoleReadV1 {
    pub subcmd: u8,
}

pub fn as_bytes<T>(value: &T) -> &[u8] {
    unsafe {
        std::slice::from_raw_parts((value as *const T) as *const u8, std::mem::size_of::<T>())
    }
}

pub fn from_bytes<T: Copy + Default>(bytes: &[u8]) -> Result<T, String> {
    if bytes.len() < std::mem::size_of::<T>() {
        return Err(format!(
            "EC response too short: got {}, need {}",
            bytes.len(),
            std::mem::size_of::<T>()
        ));
    }
    let mut value = T::default();
    unsafe {
        std::ptr::copy_nonoverlapping(
            bytes.as_ptr(),
            (&mut value as *mut T) as *mut u8,
            std::mem::size_of::<T>(),
        );
    }
    Ok(value)
}

pub fn version_supported(mask: u32, version: u32) -> bool {
    mask & (1 << version) != 0
}

pub const CBI_TAGS: &[(u32, &str)] = &[
    (0, "Board version"),
    (1, "OEM ID"),
    (2, "SKU ID"),
    (3, "DRAM part number"),
    (4, "OEM name"),
    (5, "Model ID"),
    (6, "Firmware configuration"),
    (7, "PCB vendor"),
    (8, "SSFC"),
    (9, "Rework ID"),
    (10, "Factory calibration data"),
    (11, "Common control"),
    (12, "Battery config"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_blocks_flash_and_reboot() {
        assert!(!command_allowed(0x0012));
        assert!(!command_allowed(0x00D2));
        assert!(!command_allowed(0x0120));
        assert!(!command_allowed(0x0099));
        assert!(command_allowed(EC_CMD_HELLO));
        assert!(command_allowed(EC_CMD_CHARGE_CONTROL));
        assert!(command_allowed(EC_CMD_CHARGE_PORT_COUNT));
        assert!(command_allowed(EC_CMD_USB_PD_CONTROL));
        assert!(!command_allowed(0x0115));
        assert!(command_allowed(EC_CMD_MKBP_INFO));
        assert!(command_allowed(EC_CMD_MOTION_SENSE_CMD));
    }

    #[test]
    fn feature_bits() {
        assert!(feature_set(
            [1 << EC_FEATURE_PWM_FAN, 0],
            EC_FEATURE_PWM_FAN
        ));
        assert!(!feature_set([0, 0], EC_FEATURE_BATTERY));
    }

    #[test]
    fn clear_feature_bit_hides_command_only_hardware() {
        let flags = [1 << EC_FEATURE_PWM_FAN | 1 << EC_FEATURE_KEYB, 0];
        assert!(feature_or_command(Some(flags), EC_FEATURE_PWM_FAN, false));
        assert!(!feature_or_command(Some(flags), EC_FEATURE_PWM_KEYB, true));
        assert!(feature_or_command(None, EC_FEATURE_PWM_KEYB, true));
        assert!(!feature_or_command(None, EC_FEATURE_PWM_KEYB, false));
    }

    #[test]
    fn maps_known_ec_results_to_friendly_messages() {
        assert_eq!(
            command_result_error(EC_CMD_USB_PD_PORTS, EC_RES_INVALID_COMMAND),
            "This EC does not support USB-C port status."
        );
        assert_eq!(
            command_result_error(EC_CMD_GET_PANIC_INFO, EC_RES_UNAVAILABLE),
            "The EC has no data for panic information."
        );
        assert_eq!(
            command_result_error(EC_CMD_CHARGE_CONTROL, EC_RES_ACCESS_DENIED),
            "The EC denied access to charge control."
        );
        assert_eq!(
            command_result_error(EC_CMD_PWM_SET_FAN_DUTY, EC_RES_BUSY),
            "The EC is busy. Try fan duty control again."
        );
        assert_eq!(
            command_result_error(EC_CMD_HELLO, 99),
            "The EC returned status 99 for the EC hello check."
        );
    }
}
