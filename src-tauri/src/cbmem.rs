//! Native coreboot CBMEM timestamps and console reader.
//! Layout and formatting follow coreboot `util/cbmem`.

use crate::timestamps;

const CBMEM_ID_CONSOLE: u32 = 0x434f_4e53;
const CBMEM_ID_TIMESTAMP: u32 = 0x5449_4d45;
const CBMC_CURSOR_MASK: u32 = (1 << 28) - 1;
const CBMC_OVERFLOW: u32 = 1 << 31;
const TIMESTAMP_HEADER: usize = 16;
const TIMESTAMP_ENTRY: usize = 12;
const CONSOLE_HEADER: usize = 8;
const MAX_CONSOLE: usize = 16 * 1024 * 1024;
const MAX_TIMESTAMPS: u32 = 4096;

const BIOS_LOG_MARKER_START: u8 = 0x10;
const BIOS_LOG_MARKER_END: u8 = 0x18;
const LOG_PREFIX: [&str; 9] = [
    "EMERG", "ALERT", "CRIT ", "ERROR", "WARN ", "NOTE ", "INFO ", "DEBUG", "SPEW ",
];

#[derive(Clone, Copy)]
enum ConsolePrint {
    Full,
    Last,
}

pub fn dump(arguments: &[&str]) -> Result<String, String> {
    match arguments {
        ["-t"] => format_timestamps(&read_entry(CBMEM_ID_TIMESTAMP)?),
        ["-c"] => format_console(&read_entry(CBMEM_ID_CONSOLE)?, ConsolePrint::Full),
        ["-c1"] => format_console(&read_entry(CBMEM_ID_CONSOLE)?, ConsolePrint::Last),
        _ => Err("Unsupported cbmem request".into()),
    }
}

fn read_entry(id: u32) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    {
        windows::read_entry(id)
    }
    #[cfg(target_os = "linux")]
    {
        linux::read_entry(id)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = id;
        Err("CBMEM access is only implemented on Windows and Linux".into())
    }
}

fn format_timestamps(raw: &[u8]) -> Result<String, String> {
    if raw.len() < TIMESTAMP_HEADER {
        return Err("Timestamp table is truncated".into());
    }
    let mut base_time = u64::from_le_bytes(raw[0..8].try_into().unwrap());
    let tick_freq_mhz = u16::from_le_bytes(raw[10..12].try_into().unwrap()) as u64;
    let num_entries = u32::from_le_bytes(raw[12..16].try_into().unwrap());
    if num_entries > MAX_TIMESTAMPS {
        return Err("Timestamp table is too large".into());
    }
    let needed = TIMESTAMP_HEADER + num_entries as usize * TIMESTAMP_ENTRY;
    if raw.len() < needed {
        return Err("Timestamp table is truncated".into());
    }
    let tick_freq_mhz = if tick_freq_mhz == 0 {
        tick_frequency_mhz()?
    } else {
        tick_freq_mhz
    };

    let mut entries = Vec::with_capacity(num_entries as usize + 1);
    for i in 0..num_entries as usize {
        let off = TIMESTAMP_HEADER + i * TIMESTAMP_ENTRY;
        let id = u32::from_le_bytes(raw[off..off + 4].try_into().unwrap());
        let stamp = i64::from_le_bytes(raw[off + 4..off + 12].try_into().unwrap());
        entries.push((id, stamp));
    }
    entries.push((0, 0));
    entries.sort_by_key(|entry| entry.1);

    let mut prev_stamp = if entries[0].1 < 0 {
        base_time = (-entries[0].1) as u64;
        0
    } else {
        base_time
    };

    let mut out = format!("{num_entries} entries total:\n\n");
    let mut first_abs = None;
    let mut last_abs = 0u64;
    for (id, stamp) in entries {
        let stamp = (stamp as i128 + base_time as i128) as u64;
        let abs = stamp / tick_freq_mhz;
        let step = stamp.saturating_sub(prev_stamp) / tick_freq_mhz;
        let name = timestamps::timestamp_name(id).unwrap_or("<unknown>");
        out.push_str(&format!("{id:4}:{name:<50}"));
        out.push_str(&print_norm(abs));
        if prev_stamp != 0 {
            out.push_str(" (");
            out.push_str(&print_norm(step));
            out.push(')');
        }
        out.push('\n');
        if id == 0 && first_abs.is_none() {
            first_abs = Some(abs);
        }
        last_abs = abs;
        prev_stamp = stamp;
    }
    let total_time = last_abs.saturating_sub(first_abs.unwrap_or(0));
    out.push_str("\nTotal Time: ");
    out.push_str(&print_norm(total_time));
    out.push('\n');
    Ok(out)
}

/// Recompute Total Time as last stamp minus ID 0, excluding pre-x86 CSE/CSME entries.
pub fn correct_total_time(output: &str) -> String {
    let mut first_abs = None;
    let mut last_abs = None;
    for line in output.lines() {
        let trimmed = line.trim_start();
        let Some((id_text, rest)) = trimmed.split_once(':') else {
            continue;
        };
        let Ok(id) = id_text.trim().parse::<u32>() else {
            continue;
        };
        let tail = rest.get(50..).unwrap_or(rest).trim();
        let Some(abs_text) = tail.split_whitespace().next() else {
            continue;
        };
        let Some(abs) = parse_norm(abs_text) else {
            continue;
        };
        if id == 0 && first_abs.is_none() {
            first_abs = Some(abs);
        }
        last_abs = Some(abs);
    }
    let (Some(first), Some(last)) = (first_abs, last_abs) else {
        return output.to_string();
    };
    let total = print_norm(last.saturating_sub(first));
    let mut replaced = false;
    let mut lines: Vec<String> = output
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("Total Time:") {
                replaced = true;
                format!("Total Time: {total}")
            } else {
                line.to_string()
            }
        })
        .collect();
    if !replaced {
        lines.push(String::new());
        lines.push(format!("Total Time: {total}"));
    }
    let mut out = lines.join("\n");
    if output.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn parse_norm(text: &str) -> Option<u64> {
    let digits: String = text.chars().filter(|c| *c != ',').collect();
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn format_console(raw: &[u8], print: ConsolePrint) -> Result<String, String> {
    if raw.len() < CONSOLE_HEADER {
        return Err("CBMEM console is truncated".into());
    }
    let size_field = u32::from_le_bytes(raw[0..4].try_into().unwrap()) as usize;
    let cursor_field = u32::from_le_bytes(raw[4..8].try_into().unwrap());
    if size_field == 0 || size_field > MAX_CONSOLE {
        return Err("CBMEM console size is invalid".into());
    }
    if raw.len() < CONSOLE_HEADER + size_field {
        return Err("CBMEM console is truncated".into());
    }
    let body = &raw[CONSOLE_HEADER..CONSOLE_HEADER + size_field];
    let cursor = (cursor_field & CBMC_CURSOR_MASK) as usize;
    let overflow = cursor_field & CBMC_OVERFLOW != 0;
    let size = if !overflow && cursor < size_field {
        cursor
    } else {
        size_field
    };

    let mut console = vec![0u8; size];
    if overflow && cursor < size {
        console[..size - cursor].copy_from_slice(&body[cursor..size]);
        console[size - cursor..].copy_from_slice(&body[..cursor]);
    } else {
        console.copy_from_slice(&body[..size]);
    }

    for byte in &mut console {
        if !is_print(*byte) && !is_space(*byte) && !is_log_marker(*byte) {
            *byte = b'?';
        }
    }

    let mut start = 0usize;
    let mut out = String::new();
    if overflow && cursor >= size_field {
        out.push_str(
            "cbmem: ERROR: CBMEM console struct is illegal, output may be corrupt or out of order!\n\n",
        );
    }
    if matches!(print, ConsolePrint::Last) {
        start = last_boot_offset(&console);
    }
    let mut suppressed = false;
    for &byte in &console[start..] {
        if byte == 0 {
            break;
        }
        if is_log_marker(byte) {
            let level = (byte - BIOS_LOG_MARKER_START) as usize;
            suppressed = false;
            out.push('[');
            out.push_str(LOG_PREFIX[level]);
            out.push_str("]  ");
        } else if !suppressed {
            out.push(byte as char);
        }
        if byte == b'\n' {
            suppressed = false;
        }
    }
    Ok(out)
}

fn last_boot_offset(console: &[u8]) -> usize {
    const STAGES: &[Stage] = &[
        Stage::Banner("verstage-before-bootblock"),
        Stage::Banner("bootblock"),
        Stage::Banner("verstage"),
        Stage::Overflow("romstage"),
        Stage::Banner("romstage"),
        Stage::Overflow("ramstage"),
        Stage::Banner("ramstage"),
    ];
    for stage in STAGES {
        if let Some(offset) = last_stage_match(console, *stage) {
            return offset;
        }
    }
    0
}

#[derive(Clone, Copy)]
enum Stage {
    Banner(&'static str),
    Overflow(&'static str),
}

fn last_stage_match(console: &[u8], stage: Stage) -> Option<usize> {
    let mut cursor = 0usize;
    let mut found = None;
    while cursor < console.len() {
        let Some(rel) = find_stage(&console[cursor..], stage) else {
            break;
        };
        found = Some(cursor + rel + 1);
        cursor += rel + 1;
    }
    found
}

fn find_stage(haystack: &[u8], stage: Stage) -> Option<usize> {
    match stage {
        Stage::Banner(name) => find_banner(haystack, name.as_bytes()),
        Stage::Overflow(name) => find_overflow(haystack, name.as_bytes()),
    }
}

fn find_banner(haystack: &[u8], stage: &[u8]) -> Option<usize> {
    let mut i = 0;
    while i + 2 < haystack.len() {
        if haystack[i] == b'\n' && haystack[i + 1] == b'\n' {
            let mut p = i + 2;
            if p < haystack.len()
                && haystack[p] != b'\n'
                && !haystack[p..].starts_with(b"coreboot-")
            {
                p += 1;
            }
            if haystack[p..].starts_with(b"coreboot-") {
                if let Some(line_end) = haystack[p..].iter().position(|&b| b == b'\n') {
                    let line = &haystack[p..p + line_end];
                    if contains_stage_starting(line, stage) && line.windows(3).any(|w| w == b"...")
                    {
                        return Some(i);
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn contains_stage_starting(line: &[u8], stage: &[u8]) -> bool {
    let mut needle = Vec::with_capacity(stage.len() + 10);
    needle.push(b' ');
    needle.extend_from_slice(stage);
    needle.extend_from_slice(b" starting");
    line.windows(needle.len()).any(|window| window == needle)
}

fn find_overflow(haystack: &[u8], stage: &[u8]) -> Option<usize> {
    let mut needle = b"*** Pre-CBMEM ".to_vec();
    needle.extend_from_slice(stage);
    needle.extend_from_slice(b" console overflow");
    let mut i = 0;
    while i < haystack.len() {
        if haystack[i] == b'\n' {
            let mut p = i + 1;
            if p < haystack.len() && haystack[p] != b'\n' && !haystack[p..].starts_with(&needle) {
                p += 1;
            }
            if haystack[p..].starts_with(&needle) {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn print_norm(mut value: u64) -> String {
    if value < 1000 {
        return value.to_string();
    }
    let mut parts = Vec::new();
    while value >= 1000 {
        parts.push(format!("{:03}", value % 1000));
        value /= 1000;
    }
    let mut out = value.to_string();
    for part in parts.iter().rev() {
        out.push(',');
        out.push_str(part);
    }
    out
}

fn tick_frequency_mhz() -> Result<u64, String> {
    #[cfg(target_os = "linux")]
    {
        let text = std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
            .map_err(|e| format!("Cannot determine timestamp tick frequency: {e}"))?;
        let khz: u64 = text
            .trim()
            .parse()
            .map_err(|_| "Cannot determine timestamp tick frequency".to_string())?;
        let mhz = khz / 1000;
        if mhz == 0 {
            Err("Cannot determine timestamp tick frequency".into())
        } else {
            Ok(mhz)
        }
    }
    #[cfg(windows)]
    {
        windows::tick_frequency_mhz()
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        Ok(1)
    }
}

fn is_log_marker(byte: u8) -> bool {
    (BIOS_LOG_MARKER_START..=BIOS_LOG_MARKER_END).contains(&byte)
}

fn is_print(byte: u8) -> bool {
    (0x20..=0x7e).contains(&byte)
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

#[cfg(windows)]
mod windows {
    use super::*;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::sync::Mutex;
    use windows_sys::Win32::Foundation::{
        GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, ReadFile, WriteFile, FILE_FLAG_NO_BUFFERING, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use winreg::enums::*;
    use winreg::RegKey;

    const NEXT_CONSOLE: u32 = 0;
    const NEXT_TIMESTAMPS: u32 = 1;
    const DEVICE_PATHS: &[&str] = &[r"\\.\BOOT0000", r"\\.\GLOBALROOT\Device\BOOT0000"];
    static DEVICE_LOCK: Mutex<()> = Mutex::new(());

    pub fn read_entry(id: u32) -> Result<Vec<u8>, String> {
        let request = match id {
            CBMEM_ID_CONSOLE => NEXT_CONSOLE,
            CBMEM_ID_TIMESTAMP => NEXT_TIMESTAMPS,
            _ => return Err("Unsupported CBMEM entry".into()),
        };
        let _guard = DEVICE_LOCK
            .lock()
            .map_err(|_| "CBMEM device lock poisoned".to_string())?;
        match open_and_read(id, request, true) {
            Ok(data) => Ok(data),
            Err(_) => open_and_read(id, request, false),
        }
    }

    fn open_and_read(id: u32, request: u32, no_buffering: bool) -> Result<Vec<u8>, String> {
        let handle = open_device(no_buffering)?;
        match id {
            CBMEM_ID_CONSOLE => read_console(&handle, request),
            CBMEM_ID_TIMESTAMP => read_timestamps(&handle, request),
            _ => unreachable!(),
        }
    }

    pub fn tick_frequency_mhz() -> Result<u64, String> {
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        let key = hklm
            .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
            .map_err(|e| format!("Cannot determine timestamp tick frequency: {e}"))?;
        let mhz: u32 = key
            .get_value("~MHz")
            .map_err(|e| format!("Cannot determine timestamp tick frequency: {e}"))?;
        if mhz == 0 {
            Err("Cannot determine timestamp tick frequency".into())
        } else {
            Ok(mhz as u64)
        }
    }

    fn open_device(no_buffering: bool) -> Result<OwnedHandle, String> {
        let mut last_error = String::from("Coreboot table device not found");
        for path in DEVICE_PATHS {
            match open_path(path, no_buffering) {
                Ok(handle) => return Ok(handle),
                Err(err) => last_error = err,
            }
        }
        Err(last_error)
    }

    fn open_path(path: &str, no_buffering: bool) -> Result<OwnedHandle, String> {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        let flags = if no_buffering {
            FILE_FLAG_NO_BUFFERING
        } else {
            0
        };
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null(),
                OPEN_EXISTING,
                flags,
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

    fn read_console(handle: &OwnedHandle, request: u32) -> Result<Vec<u8>, String> {
        let header = read_request(handle, request, CONSOLE_HEADER)?;
        let size = u32::from_le_bytes(header[0..4].try_into().unwrap()) as usize;
        if size == 0 || size > MAX_CONSOLE {
            return Err("CBMEM console size is invalid".into());
        }
        read_request(handle, request, CONSOLE_HEADER + size)
    }

    fn read_timestamps(handle: &OwnedHandle, request: u32) -> Result<Vec<u8>, String> {
        let header = read_request(handle, request, TIMESTAMP_HEADER)?;
        let num_entries = u32::from_le_bytes(header[12..16].try_into().unwrap());
        if num_entries > MAX_TIMESTAMPS {
            return Err("Timestamp table is too large".into());
        }
        read_request(
            handle,
            request,
            TIMESTAMP_HEADER + num_entries as usize * TIMESTAMP_ENTRY,
        )
    }

    fn read_request(handle: &OwnedHandle, request: u32, size: usize) -> Result<Vec<u8>, String> {
        let raw = handle.as_raw_handle() as HANDLE;
        let command = request.to_le_bytes();
        let mut written = 0u32;
        let wrote = unsafe {
            WriteFile(
                raw,
                command.as_ptr(),
                command.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if wrote == 0 || written != command.len() as u32 {
            return Err(format!(
                "CBMEM request failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let mut buf = vec![0u8; size];
        let mut read = 0u32;
        let ok = unsafe {
            ReadFile(
                raw,
                buf.as_mut_ptr(),
                size as u32,
                &mut read,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(format!(
                "CBMEM read failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        if (read as usize) < size {
            return Err("CBMEM read returned a short buffer".into());
        }
        Ok(buf)
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Seek, SeekFrom};
    use std::os::unix::io::AsRawFd;

    const LB_TAG_FORWARD: u32 = 0x0011;
    const LB_TAG_TIMESTAMPS: u32 = 0x0016;
    const LB_TAG_CBMEM_CONSOLE: u32 = 0x0017;
    const LB_TAG_CBMEM_ENTRY: u32 = 0x0031;

    pub fn read_entry(id: u32) -> Result<Vec<u8>, String> {
        if let Ok(data) = read_sysfs(id) {
            return Ok(data);
        }
        read_devmem(id)
    }

    fn read_sysfs(id: u32) -> Result<Vec<u8>, String> {
        let path = format!("/sys/bus/coreboot/devices/cbmem-{id:08x}/mem");
        std::fs::read(&path).map_err(|e| format!("Unable to read {path}: {e}"))
    }

    fn read_devmem(id: u32) -> Result<Vec<u8>, String> {
        let mut mem = OpenOptions::new()
            .read(true)
            .open("/dev/mem")
            .map_err(|e| format!("Unable to open /dev/mem: {e}"))?;
        let table = find_coreboot_table(&mut mem)?;
        let (addr, size) = find_entry(&mut mem, &table, id)?;
        read_phys(&mut mem, addr, size)
    }

    fn find_coreboot_table(mem: &mut File) -> Result<Vec<u8>, String> {
        for base in [0u64, 0xf0000] {
            if let Ok(table) = parse_cbtable(mem, base, 0) {
                return Ok(table);
            }
        }
        Err("coreboot table not found".into())
    }

    fn parse_cbtable(mem: &mut File, address: u64, table_size: usize) -> Result<Vec<u8>, String> {
        let req_size = if table_size == 0 { 4096 } else { table_size };
        let buf = read_phys(mem, address, req_size)?;
        let mut offset = 0usize;
        while offset + 24 <= buf.len() {
            if &buf[offset..offset + 4] != b"LBIO" {
                offset += 16;
                continue;
            }
            let header_bytes = le_u32(&buf, offset + 4).unwrap_or(0) as usize;
            let table_bytes = le_u32(&buf, offset + 12).unwrap_or(0) as usize;
            if header_bytes < 24
                || offset + header_bytes > buf.len()
                || ipchksum(&buf[offset..offset + header_bytes]) != 0
            {
                offset += 16;
                continue;
            }
            let table = read_phys(mem, address + offset as u64, header_bytes + table_bytes)?;
            if table.len() < header_bytes + table_bytes {
                offset += 16;
                continue;
            }
            let table_checksum = le_u32(&table, 16).unwrap_or(1) as u16;
            if ipchksum(&table[header_bytes..header_bytes + table_bytes]) != table_checksum {
                offset += 16;
                continue;
            }
            let mut rec = header_bytes;
            while rec + 8 <= header_bytes + table_bytes {
                let tag = le_u32(&table, rec).unwrap_or(0);
                let size = le_u32(&table, rec + 4).unwrap_or(0) as usize;
                if size < 8 {
                    break;
                }
                if tag == LB_TAG_FORWARD {
                    let next = le_u64(&table, rec + 8).ok_or("Invalid coreboot forward entry")?;
                    return parse_cbtable(mem, next, 0);
                }
                rec += size;
            }
            return Ok(table);
        }
        Err("coreboot table not found".into())
    }

    fn find_entry(mem: &mut File, table: &[u8], id: u32) -> Result<(u64, usize), String> {
        let header_bytes = le_u32(table, 4).ok_or("Invalid coreboot table")? as usize;
        let table_bytes = le_u32(table, 12).ok_or("Invalid coreboot table")? as usize;
        let legacy_tag = match id {
            CBMEM_ID_TIMESTAMP => Some(LB_TAG_TIMESTAMPS),
            CBMEM_ID_CONSOLE => Some(LB_TAG_CBMEM_CONSOLE),
            _ => None,
        };
        let mut rec = header_bytes;
        let mut legacy_addr = None;
        while rec + 8 <= header_bytes + table_bytes {
            let tag = le_u32(table, rec).unwrap_or(0);
            let size = le_u32(table, rec + 4).unwrap_or(0) as usize;
            if size < 8 || rec + size > table.len() {
                break;
            }
            if tag == LB_TAG_CBMEM_ENTRY && size >= 24 {
                let address = le_u64(table, rec + 8).unwrap_or(0);
                let entry_size = le_u32(table, rec + 16).unwrap_or(0) as usize;
                let entry_id = le_u32(table, rec + 20).unwrap_or(0);
                if entry_id == id {
                    return Ok((address, entry_size));
                }
            }
            if Some(tag) == legacy_tag && size >= 16 {
                legacy_addr = le_u64(table, rec + 8);
            }
            rec += size;
        }
        let addr = legacy_addr.ok_or_else(|| format!("CBMEM entry {id:#x} not found"))?;
        let size = match id {
            CBMEM_ID_TIMESTAMP => {
                let header = read_phys(mem, addr, TIMESTAMP_HEADER)?;
                let num_entries = u32::from_le_bytes(header[12..16].try_into().unwrap()) as usize;
                TIMESTAMP_HEADER + num_entries * TIMESTAMP_ENTRY
            }
            CBMEM_ID_CONSOLE => {
                let header = read_phys(mem, addr, CONSOLE_HEADER)?;
                let size = u32::from_le_bytes(header[0..4].try_into().unwrap()) as usize;
                CONSOLE_HEADER + size
            }
            _ => return Err("Unsupported CBMEM entry".into()),
        };
        Ok((addr, size))
    }

    fn read_phys(mem: &mut File, phys: u64, size: usize) -> Result<Vec<u8>, String> {
        if size == 0 {
            return Ok(Vec::new());
        }
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64;
        let page = if page == 0 { 4096 } else { page };
        let offset = phys % page;
        let map_len = size + offset as usize;
        let map_base = phys - offset;
        let ptr = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                map_len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                mem.as_raw_fd(),
                map_base as libc::off_t,
            )
        };
        if ptr == libc::MAP_FAILED {
            mem.seek(SeekFrom::Start(phys))
                .map_err(|e| format!("Unable to seek /dev/mem: {e}"))?;
            let mut buf = vec![0u8; size];
            mem.read_exact(&mut buf)
                .map_err(|e| format!("Unable to read /dev/mem: {e}"))?;
            return Ok(buf);
        }
        let mut buf = vec![0u8; size];
        unsafe {
            std::ptr::copy_nonoverlapping(
                (ptr as *const u8).add(offset as usize),
                buf.as_mut_ptr(),
                size,
            );
            libc::munmap(ptr, map_len);
        }
        Ok(buf)
    }

    fn ipchksum(data: &[u8]) -> u16 {
        let mut sum = 0u32;
        let mut chunks = data.chunks_exact(2);
        for chunk in &mut chunks {
            sum += u16::from_le_bytes([chunk[0], chunk[1]]) as u32;
        }
        if let Some(&last) = chunks.remainder().first() {
            sum += last as u32;
        }
        while sum > 0xffff {
            sum = (sum >> 16) + (sum & 0xffff);
        }
        !sum as u16
    }

    fn le_u32(data: &[u8], offset: usize) -> Option<u32> {
        data.get(offset..offset + 4)
            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()))
    }

    fn le_u64(data: &[u8], offset: usize) -> Option<u64> {
        data.get(offset..offset + 8)
            .map(|bytes| u64::from_le_bytes(bytes.try_into().unwrap()))
    }
}
