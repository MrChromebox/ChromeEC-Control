use super::proto::{self, EcParamsReadMemmap};
use std::fs::{File, OpenOptions};
use std::os::unix::io::AsRawFd;

const CROS_EC_DEV_IOC: u32 = 0xEC;
const IOC_READ: u32 = 2;
const IOC_WRITE: u32 = 1;

const fn ioc(dir: u32, ty: u32, nr: u32, size: u32) -> u32 {
    (dir << 30) | (size << 16) | (ty << 8) | nr
}

const CROS_EC_DEV_IOCXCMD: u32 = ioc(IOC_READ | IOC_WRITE, CROS_EC_DEV_IOC, 0, 20);

#[repr(C)]
struct CrosEcReadMem {
    offset: u32,
    bytes: u32,
    buffer: [u8; proto::EC_MEMMAP_SIZE],
}

// Kernel ioctl numbers use sizeof(struct cros_ec_readmem). The 255-byte
// buffer is padded to 264 bytes; 8+255=263 does not match and returns ENOTTY.
const CROS_EC_DEV_IOCRDMEM: u32 = ioc(
    IOC_READ | IOC_WRITE,
    CROS_EC_DEV_IOC,
    1,
    std::mem::size_of::<CrosEcReadMem>() as u32,
);

pub struct LinuxEc {
    file: File,
}

impl LinuxEc {
    pub fn open() -> Result<Self, String> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/cros_ec")
            .map_err(|e| format!("Unable to open /dev/cros_ec: {e}"))?;
        Ok(Self { file })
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
        let payload = out.len().max(insize);
        let mut buf = vec![0u8; 20 + payload];
        buf[0..4].copy_from_slice(&version.to_le_bytes());
        buf[4..8].copy_from_slice(&(command as u32).to_le_bytes());
        buf[8..12].copy_from_slice(&(out.len() as u32).to_le_bytes());
        buf[12..16].copy_from_slice(&(insize as u32).to_le_bytes());
        buf[20..20 + out.len()].copy_from_slice(out);

        let mut rc = -1;
        let mut last_error = String::new();
        for attempt in 0..5 {
            rc = unsafe {
                libc::ioctl(
                    self.file.as_raw_fd(),
                    CROS_EC_DEV_IOCXCMD as libc::Ioctl,
                    buf.as_mut_ptr(),
                )
            };
            if rc >= 0 {
                break;
            }
            let err = std::io::Error::last_os_error();
            last_error = err.to_string();
            let retry = matches!(
                err.raw_os_error(),
                Some(libc::EBUSY) | Some(libc::EAGAIN) | Some(libc::ETIMEDOUT)
            );
            if !retry || attempt == 4 {
                return Err(format!("EC command 0x{command:04x} failed: {last_error}"));
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        if rc < 0 {
            return Err(format!("EC command 0x{command:04x} failed: {last_error}"));
        }
        let result = u32::from_le_bytes(buf[16..20].try_into().unwrap());
        if result != 0 {
            return Err(format!(
                "EC command 0x{command:04x} returned status {result}"
            ));
        }
        Ok(buf[20..20 + insize].to_vec())
    }

    pub fn read_memmap(&self, offset: u8, size: u8) -> Result<Vec<u8>, String> {
        let mut req = CrosEcReadMem {
            offset: offset as u32,
            bytes: size as u32,
            buffer: [0; proto::EC_MEMMAP_SIZE],
        };
        let rc = unsafe {
            libc::ioctl(
                self.file.as_raw_fd(),
                CROS_EC_DEV_IOCRDMEM as libc::Ioctl,
                &mut req as *mut CrosEcReadMem,
            )
        };
        if rc >= 0 {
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
}
