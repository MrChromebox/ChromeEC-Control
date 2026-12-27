use hidapi::{HidApi, HidDevice};

pub fn set_color(color: String) -> Result<(), String> {
    let hid_dev = HidApi::new().map_err(|e| e.to_string())?;
    let device: HidDevice = HidApi::open(&hid_dev, 0x04d8, 0x0b28)
        .or_else(|_| HidApi::open(&hid_dev, 0x046d, 0xc33c))
        .map_err(|e| format!("Activity light not found: {e}"))?;
    let color_data: [u8; 4] = match color.as_str() {
        "Red" => [17, 1, 127, 32],
        "Green" => [17, 2, 146, 32],
        "Blue" => [17, 3, 165, 32],
        "Yellow" => [17, 4, 184, 32],
        "Magenta" => [17, 5, 203, 32],
        "Cyan" => [17, 6, 222, 32],
        "White" => [17, 7, 241, 32],
        "Black" | "Off" => [17, 8, 5, 32],
        _ => return Err(format!("Unknown activity light color: {color}")),
    };
    let mut command = [0u8; 64];
    command[..4].copy_from_slice(&color_data);
    command[4..].fill(255);
    device.write(&command).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn present() -> bool {
    HidApi::new()
        .ok()
        .map(|api| {
            api.device_list().any(|dev| {
                matches!(
                    (dev.vendor_id(), dev.product_id()),
                    (0x04d8, 0x0b28) | (0x046d, 0xc33c)
                )
            })
        })
        .unwrap_or(false)
}
