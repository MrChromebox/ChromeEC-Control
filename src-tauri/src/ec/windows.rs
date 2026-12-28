use super::proto::{self, EcParamsReadMemmap};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

const FILE_DEVICE_CROS_EMBEDDED_CONTROLLER: u32 = 0x80EC;
const METHOD_BUFFERED: u32 = 0;
const FILE_READ_DATA: u32 = 0x0001;
const FILE_WRITE_DATA: u32 = 0x0002;
const CROSEC_CMD_HEADER: usize = 20;
// Protocol 3 packets are 256 bytes including an 8-byte header, so the
// CrosEC driver rejects ioctl buffers larger than 20 + 248.
const CROSEC_CMD_MAX: usize = 0xF8;
const CROSEC_IOCTL_LEN: usize = CROSEC_CMD_HEADER + CROSEC_CMD_MAX;
const COMMAND_RETRIES: usize = 5;

const fn ctl_code(device_type: u32, function: u32, method: u32, access: u32) -> u32 {
    (device_type << 16) | (access << 14) | (function << 2) | method
}

const IOCTL_CROSEC_XCMD: u32 = ctl_code(
    FILE_DEVICE_CROS_EMBEDDED_CONTROLLER,
    0x801,
    METHOD_BUFFERED,
    FILE_READ_DATA | FILE_WRITE_DATA,
);
const IOCTL_CROSEC_RDMEM: u32 = ctl_code(
    FILE_DEVICE_CROS_EMBEDDED_CONTROLLER,
    0x802,
    METHOD_BUFFERED,
    FILE_READ_DATA,
);

const DEVICE_PATHS: &[&str] = &[
    r"\\.\GLOBALROOT\Device\CrosEC",
    r"\\.\GOOG0004",
    r"\\.\CrosEC",
];

#[repr(C)]
struct CrosEcReadMem {
    offset: u32,
    bytes: u32,
    buffer: [u8; proto::EC_MEMMAP_SIZE],
}

pub struct WindowsEc {
    handle: OwnedHandle,
}

impl WindowsEc {
    pub fn open() -> Result<Self, String> {
        let mut last_error = String::from("CrosEC device not found");
        for path in DEVICE_PATHS {
            match open_device(path) {
                Ok(handle) => return Ok(Self { handle }),
                Err(err) => last_error = err,
            }
        }
        Err(last_error)
    }

    pub fn command(
        &self,
        version: u32,
        command: u16,
        out: &[u8],
        insize: usize,
    ) -> Result<Vec<u8>, String> {
        if !proto::command_allowed(command) {
            return Err(format!("Refusing forbidden EC command 0x{command:04x}"));
        }
        if out.len() > CROSEC_CMD_MAX || insize > CROSEC_CMD_MAX {
            return Err("EC command payload is too large".into());
        }

        let mut last_error = String::from("EC command failed");
        for attempt in 0..COMMAND_RETRIES {
            match self.command_once(version, command, out, insize) {
                Ok(bytes) => return Ok(bytes),
                Err(err) => {
                    last_error = err;
                    if attempt + 1 == COMMAND_RETRIES || !transient_ioctl_error(&last_error) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(2));
                }
            }
        }
        Err(last_error)
    }

    fn command_once(
        &self,
        version: u32,
        command: u16,
        out: &[u8],
        insize: usize,
    ) -> Result<Vec<u8>, String> {
        // Framework and ectool offer the full protocol window so the driver
        // can return the EC payload even when the caller only needs a prefix.
        let mut buf = vec![0u8; CROSEC_IOCTL_LEN];
        buf[0..4].copy_from_slice(&version.to_le_bytes());
        buf[4..8].copy_from_slice(&(command as u32).to_le_bytes());
        buf[8..12].copy_from_slice(&(out.len() as u32).to_le_bytes());
        buf[12..16].copy_from_slice(&(CROSEC_CMD_MAX as u32).to_le_bytes());
        buf[16..20].copy_from_slice(&0xffu32.to_le_bytes());
        buf[CROSEC_CMD_HEADER..CROSEC_CMD_HEADER + out.len()].copy_from_slice(out);

        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                self.raw_handle(),
                IOCTL_CROSEC_XCMD,
                buf.as_ptr() as *const _,
                buf.len() as u32,
                buf.as_mut_ptr() as *mut _,
                buf.len() as u32,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(format!(
                "EC command 0x{command:04x} failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let result = u32::from_le_bytes(buf[16..20].try_into().unwrap());
        if result != 0 {
            return Err(format!(
                "EC command 0x{command:04x} returned status {result}"
            ));
        }
        let available = if returned as usize > CROSEC_CMD_HEADER {
            (returned as usize - CROSEC_CMD_HEADER).min(CROSEC_CMD_MAX)
        } else {
            insize.min(CROSEC_CMD_MAX)
        };
        Ok(buf[CROSEC_CMD_HEADER..CROSEC_CMD_HEADER + available].to_vec())
    }

    pub fn read_memmap(&self, offset: u8, size: u8) -> Result<Vec<u8>, String> {
        let mut req = CrosEcReadMem {
            offset: offset as u32,
            bytes: size as u32,
            buffer: [0; proto::EC_MEMMAP_SIZE],
        };
        let mut returned = 0u32;
        let ok = unsafe {
            DeviceIoControl(
                self.raw_handle(),
                IOCTL_CROSEC_RDMEM,
                &req as *const _ as *const _,
                std::mem::size_of::<CrosEcReadMem>() as u32,
                &mut req as *mut _ as *mut _,
                std::mem::size_of::<CrosEcReadMem>() as u32,
                &mut returned,
                std::ptr::null_mut(),
            )
        };
        if ok != 0 {
            return Ok(req.buffer[..size as usize].to_vec());
        }
        let params = EcParamsReadMemmap { offset, size };
        self.command(
            0,
            proto::EC_CMD_READ_MEMMAP,
            proto::as_bytes(&params),
            size as usize,
        )
    }

    fn raw_handle(&self) -> HANDLE {
        self.handle.as_raw_handle() as HANDLE
    }
}

fn transient_ioctl_error(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("retry")
        || lower.contains("busy")
        || lower.contains("timeout")
        || lower.contains("more data")
        || lower.contains("os error 170")
        || lower.contains("os error 21")
        || lower.contains("os error 234")
        || lower.contains("os error 1460")
        || lower.contains("os error 1237")
}

fn open_device(path: &str) -> Result<OwnedHandle, String> {
    let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        return Err(format!(
            "Unable to open {path}: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(unsafe { OwnedHandle::from_raw_handle(handle as _) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ioctl_codes_match_crosec_driver() {
        assert_eq!(IOCTL_CROSEC_XCMD, 0x80EC_E004);
        assert_eq!(IOCTL_CROSEC_RDMEM, 0x80EC_6008);
    }

    #[test]
    fn ioctl_buffer_fits_protocol_v3_window() {
        assert_eq!(CROSEC_IOCTL_LEN, 268);
    }
}
