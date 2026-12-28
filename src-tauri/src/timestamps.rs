//! Fill boot timestamp descriptions that an older cbmem binary prints as `<unknown>`.
//! Names come from coreboot `timestamp_serialized.h`.

pub fn fill_descriptions(output: &str) -> String {
    output
        .lines()
        .map(fill_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn fill_line(line: &str) -> String {
    let trimmed = line.trim_start();
    let Some((id_text, rest)) = trimmed.split_once(':') else {
        return line.to_string();
    };
    let Ok(id) = id_text.trim().parse::<u32>() else {
        return line.to_string();
    };
    let Some(name) = timestamp_name(id) else {
        return line.to_string();
    };
    let desc = rest.get(..50).unwrap_or(rest).trim();
    if !desc.is_empty() && desc != "<unknown>" {
        return line.to_string();
    }
    let tail = rest.get(50..).unwrap_or("");
    let indent = &line[..line.len() - trimmed.len()];
    format!("{indent}{id_text}:{name:<50}{tail}")
}

pub fn timestamp_name(id: u32) -> Option<&'static str> {
    Some(match id {
        0 => "1st timestamp",
        1 => "start of romstage",
        2 => "before RAM initialization",
        3 => "after RAM initialization",
        4 => "end of romstage",
        5 => "start of verified boot",
        6 => "end of verified boot",
        8 => "starting to load ramstage",
        9 => "finished loading ramstage",
        10 => "start of ramstage",
        11 => "start of bootblock",
        12 => "end of bootblock",
        13 => "starting to load romstage",
        14 => "finished loading romstage",
        15 => "starting LZMA decompress (ignore for x86)",
        16 => "finished LZMA decompress (ignore for x86)",
        17 => "starting LZ4 decompress (ignore for x86)",
        18 => "finished LZ4 decompress (ignore for x86)",
        19 => "starting ZSTD decompress (ignore for x86)",
        20 => "finished ZSTD decompress (ignore for x86)",
        30 => "early chipset initialization",
        31 => "device enumeration",
        40 => "device configuration",
        50 => "device enable",
        60 => "device initialization",
        65 => "Option ROM initialization",
        66 => "Option ROM copy done",
        67 => "Option ROM run done",
        70 => "device setup done",
        75 => "cbmem post",
        80 => "write tables",
        85 => "finalize chips",
        90 => "starting to load payload",
        98 => "ACPI wake jump",
        99 => "selfboot jump",
        100 => "start of postcar",
        101 => "end of postcar",
        110 => "Forced delay start",
        111 => "Forced delay end",
        112 => "started reading uCode",
        113 => "finished reading uCode",
        114 => "started elog init",
        115 => "finished elog init",
        501 => "starting to load verstage",
        502 => "finished loading verstage",
        503 => "starting to initialize TPM",
        504 => "finished TPM initialization",
        505 => "starting to verify keyblock/preamble (RSA)",
        506 => "finished verifying keyblock/preamble (RSA)",
        507 => "starting to verify body (load+SHA2+RSA)",
        508 => "finished loading body",
        509 => "finished calculating body hash (SHA2)",
        510 => "finished verifying body signature (RSA)",
        511 => "starting TPM PCR extend",
        512 => "finished TPM PCR extend",
        513 => "starting locking TPM",
        514 => "finished locking TPM",
        515 => "starting EC software sync",
        516 => "EC vboot hash ready",
        517 => "waiting for EC to allow higher power draw",
        518 => "finished EC software sync",
        550 => "starting to load ChromeOS VPD",
        551 => "finished loading ChromeOS VPD (RO)",
        552 => "finished loading ChromeOS VPD (RW)",
        553 => "started TPM enable update",
        554 => "finished TPM enable update",
        555 => "started early sign-off life (eSOL) notification",
        556 => "finished early sign-off life (eSOL) notification",
        557 => "finished rendering splash screen",
        900 => "calling AmdInitReset",
        901 => "back from AmdInitReset",
        902 => "calling AmdInitEarly",
        903 => "back from AmdInitEarly",
        904 => "calling AmdInitPost",
        905 => "back from AmdInitPost",
        906 => "calling AmdInitEnv",
        907 => "back from AmdInitEnv",
        908 => "calling AmdInitMid",
        909 => "back from AmdInitMid",
        910 => "calling AmdInitLate",
        911 => "back from AmdInitLate",
        912 => "calling AmdInitRtb/AmdS3Save",
        913 => "back from AmdInitRtb/AmdS3Save",
        914 => "calling AmdInitResume",
        915 => "back from AmdInitResume",
        916 => "calling AmdS3LateRestore",
        917 => "back from AmdS3LateRestore",
        918 => "calling AmdS3FinalRestore",
        919 => "back from AmdS3FinalRestore",
        920 => "starting APOB read",
        921 => "starting APOB erase",
        922 => "starting APOB write",
        923 => "finished APOB",
        940 => "waiting for ME acknowledgment of raminit",
        941 => "finished waiting for ME response",
        942 => "before sending EOP to ME",
        943 => "after sending EOP to ME",
        944 => "CSE sent 'Boot Stall Done' to PMC",
        945 => "CSE started to handle ICC configuration",
        946 => "CSE sent 'Host BIOS Prep Done' to PMC",
        947 => "CSE received 'CPU Reset Done Ack sent' from PMC",
        948 => "starting CSE firmware sync",
        949 => "finished CSE firmware sync",
        950 => "calling FspMemoryInit",
        951 => "returning from FspMemoryInit",
        952 => "calling FspTempRamExit",
        953 => "returning from FspTempRamExit",
        954 => "calling FspSiliconInit",
        955 => "returning from FspSiliconInit",
        956 => "calling FspNotify(AfterPciEnumeration)",
        957 => "returning from FspNotify(AfterPciEnumeration)",
        958 => "calling FspNotify(ReadyToBoot)",
        959 => "returning from FspNotify(ReadyToBoot)",
        960 => "calling FspNotify(EndOfFirmware)",
        961 => "returning from FspNotify(EndOfFirmware)",
        962 => "calling FspMultiPhaseSiInit",
        963 => "returning from FspMultiPhaseSiInit",
        964 => "calling FspMultiPhaseMemInit",
        965 => "returning from FspMultiPhaseMemInit",
        970 => "loading FSP-M",
        971 => "loading FSP-S",
        980 => "Entering into QcLib",
        981 => "returning from QcLib",
        982 => "Reentering from QcLib",
        983 => "QcLib execution completed",
        990 => "CSME ROM started execution",
        991 => "Die Management Unit (DMU) load completed",
        992 => "AUnit load completed",
        998 => "BL32(secure_os) loading start",
        999 => "BL32(secure_os) loading end",
        1000 => "depthcharge start",
        1001 => "RO parameter init",
        1002 => "RO vboot init",
        1003 => "RO vboot select firmware",
        1004 => "RO vboot select&load kernel",
        1010 => "RW vboot select&load kernel",
        1020 => "vboot select&load kernel",
        1030 => "finished EC verification",
        1040 => "finished storage device initialization",
        1050 => "finished reading kernel from disk",
        1060 => "finished AuxFW Sync",
        1100 => "finished vboot kernel verification",
        1101 => "jumping to kernel",
        1102 => "starting kernel decompression/relocation",
        1110 => "started pvmfw setup",
        1111 => "finished fetching boot params from GSC",
        1112 => "finished pvmfw setup",
        1120 => "started generating pKVM DRNG seed",
        1121 => "finished generating pKVM DRNG seed",
        1200 => "hypervisor boot finished",
        1201 => "hypervisor platform initialized",
        1202 => "hypervisor services started",
        1203 => "hypervisor hardware passthrough setup start",
        1204 => "hypervisor hardware passthrough setup complete",
        1205 => "hypervisor pstore init start",
        1206 => "hypervisor pstore init complete",
        1207 => "hypervisor OS VMM start",
        1300 => "EDK2 start",
        1301 => "EDK2 finished building HOBs",
        1302 => "EDK2 jumping to DXE core",
        1303 => "EDK2 start of BDS",
        1304 => "EDK2 boot timeout start",
        1305 => "EDK2 boot timeout end",
        1306 => "EDK2 ready to boot",
        1307 => "EDK2 finished boot services",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_unknown_fsp_timestamp() {
        let line = " 950:<unknown>                                         1,234";
        let filled = fill_line(line);
        assert!(filled.contains("calling FspMemoryInit"));
        assert!(filled.contains("1,234"));
    }

    #[test]
    fn fills_unknown_edk2_timestamp() {
        let line = "1300:<unknown>                                         2,345";
        let filled = fill_line(line);
        assert!(filled.contains("EDK2 start"));
        assert!(filled.contains("2,345"));
    }
}
