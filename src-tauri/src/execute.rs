use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

static ECTOOL: OnceLock<PathBuf> = OnceLock::new();
static CBMEM: OnceLock<PathBuf> = OnceLock::new();
#[cfg(windows)]
static CROSKBRELOAD: OnceLock<PathBuf> = OnceLock::new();

#[cfg(windows)]
fn first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.is_file()).cloned()
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        {
            let exe = dir.join(format!("{name}.exe"));
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

#[cfg(windows)]
fn windows_registry_crosec_dir() -> Option<PathBuf> {
    use winreg::enums::*;
    use winreg::RegKey;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for path in [
        r"SOFTWARE\CoolStar\crosec",
        r"SOFTWARE\WOW6432Node\CoolStar\crosec",
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\crosec",
    ] {
        if let Ok(key) = hklm.open_subkey(path) {
            if let Ok(dir) = key.get_value::<String, _>("InstallPath") {
                return Some(PathBuf::from(dir));
            }
            if let Ok(dir) = key.get_value::<String, _>("InstallLocation") {
                return Some(PathBuf::from(dir));
            }
        }
    }
    None
}

#[cfg(windows)]
fn windows_crosec_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(dir) = windows_registry_crosec_dir() {
        dirs.push(dir);
    }
    if let Ok(program_files) = std::env::var("ProgramFiles") {
        dirs.push(PathBuf::from(program_files).join("crosec"));
    }
    if let Ok(program_files) = std::env::var("ProgramFiles(x86)") {
        dirs.push(PathBuf::from(program_files).join("crosec"));
    }
    dirs.push(PathBuf::from(r"C:\Program Files\crosec"));
    dirs
}

fn discover_tool(unix_name: &str, windows_name: &str) -> PathBuf {
    #[cfg(windows)]
    {
        let _ = unix_name;
        let mut candidates = Vec::new();
        for dir in windows_crosec_dirs() {
            candidates.push(dir.join(windows_name));
        }
        if let Some(found) = first_existing(&candidates) {
            return found;
        }
        if let Some(found) = which(windows_name.trim_end_matches(".exe")) {
            return found;
        }
        return PathBuf::from(windows_name);
    }
    #[cfg(not(windows))]
    {
        let _ = windows_name;
        which(unix_name).unwrap_or_else(|| PathBuf::from(unix_name))
    }
}

pub fn ectool_path() -> &'static Path {
    ECTOOL.get_or_init(|| discover_tool("ectool", "ectool.exe"))
}

pub fn cbmem_path() -> &'static Path {
    CBMEM.get_or_init(|| discover_tool("cbmem", "cbmem.exe"))
}

#[cfg(windows)]
pub fn croskbreload_path() -> &'static Path {
    CROSKBRELOAD.get_or_init(|| discover_tool("croskbreload", "croskbreload.exe"))
}

pub fn run(program: &Path, arguments: &[&str]) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(arguments);
    // GUI subsystem apps on Windows otherwise flash a console for every ectool/cbmem spawn.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command
        .output()
        .map_err(|e| format!("Failed to run {}: {e}", program.display()))?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|_| "Tool output was not UTF-8".into())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !stderr.is_empty() {
            Err(stderr)
        } else if !stdout.is_empty() {
            Err(stdout)
        } else {
            Err(format!(
                "{} exited with {}",
                program.display(),
                output.status
            ))
        }
    }
}

pub fn run_ectool(arguments: &[&str]) -> Result<String, String> {
    run(ectool_path(), arguments)
}

pub fn run_cbmem(arguments: &[&str]) -> Result<String, String> {
    match crate::cbmem::dump(arguments) {
        Ok(output) => return Ok(finish_cbmem(arguments, output)),
        Err(native_err) => {
            #[cfg(target_os = "linux")]
            {
                // CBMEM sysfs nodes are mode 0600, and /dev/mem is root-only.
                // Prompt once for admin rights and re-read through this binary.
                if !is_root() {
                    return run_cbmem_elevated(arguments)
                        .map(|output| finish_cbmem(arguments, output));
                }
                if let Ok(output) = run(cbmem_path(), arguments) {
                    return Ok(finish_cbmem(arguments, output));
                }
                return Err(native_err);
            }
            #[cfg(not(target_os = "linux"))]
            {
                let _ = native_err;
            }
        }
    }
    run(cbmem_path(), arguments).map(|text| finish_cbmem(arguments, text))
}

#[cfg(target_os = "linux")]
fn is_root() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(target_os = "linux")]
fn run_cbmem_elevated(arguments: &[&str]) -> Result<String, String> {
    let flag = match arguments {
        ["-t"] | ["-c"] | ["-c1"] => arguments[0],
        _ => return Err("Unsupported cbmem request".into()),
    };
    let exe = std::env::current_exe().map_err(|e| format!("Unable to find this binary: {e}"))?;
    let output = Command::new("pkexec")
        .arg(&exe)
        .arg("--cbmem")
        .arg(flag)
        .output()
        .map_err(|e| format!("Failed to request admin access for coreboot logs: {e}"))?;
    if output.status.success() {
        String::from_utf8(output.stdout).map_err(|_| "cbmem output was not UTF-8".into())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            Err("Admin access is required to read coreboot logs.".into())
        } else {
            Err(stderr)
        }
    }
}

fn finish_cbmem(arguments: &[&str], output: String) -> String {
    if arguments == ["-t"] {
        crate::cbmem::correct_total_time(&output)
    } else {
        output
    }
}
