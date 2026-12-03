//! PC facts for `tool info`: the Windows drive, every drive with its real kind,
//! memory sticks, screens, battery and board. All read without admin and
//! without starting any other program.

use serde_json::{json, Value};
use std::time::Duration;
use swo_core::{reg, RegVal};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn SetErrorMode(mode: u32) -> u32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn from_wide(w: &[u16]) -> String {
    let end = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..end])
}

/// "C:" for the drive Windows runs from, asked of Windows itself.
pub fn system_drive() -> String {
    use windows_sys::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
    let mut buf = [0u16; 260];
    let n = unsafe { GetSystemWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n >= 2 && n < buf.len() && buf[1] == u16::from(b':') {
        return String::from_utf16_lossy(&buf[..2]).to_ascii_uppercase();
    }
    std::env::var("SystemDrive").ok().filter(|s| s.len() == 2).unwrap_or_else(|| "C:".into()).to_ascii_uppercase()
}

/// Days since 1970-01-01 to a calendar date (Howard Hinnant's civil_from_days).
pub fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn ymd_from_unix(secs: u64) -> String {
    if secs == 0 {
        return String::new();
    }
    let (y, m, d) = civil((secs / 86_400) as i64);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn ymd_from_time(t: std::time::SystemTime) -> String {
    t.duration_since(std::time::UNIX_EPOCH).map(|d| ymd_from_unix(d.as_secs())).unwrap_or_default()
}

// ---------------------------------------------------------------- drives

/// The storage bus and seek penalty map onto one plain word.
pub fn drive_kind(drive_type: u32, bus: Option<u32>, seek_penalty: Option<bool>) -> &'static str {
    match drive_type {
        4 => return "Network drive",
        5 => return "Optical",
        _ => {}
    }
    match bus {
        Some(7) => return "USB drive",
        Some(17) => return "NVMe SSD",
        _ => {}
    }
    if drive_type == 2 {
        return "USB drive";
    }
    match seek_penalty {
        Some(false) => "SSD",
        Some(true) => "HDD",
        None => "",
    }
}

fn query_property(h: isize, property: u32, out: &mut [u8]) -> bool {
    use windows_sys::Win32::System::Ioctl::IOCTL_STORAGE_QUERY_PROPERTY;
    use windows_sys::Win32::System::IO::DeviceIoControl;
    // STORAGE_PROPERTY_QUERY: PropertyId, QueryType (standard), one spare byte.
    let q: [u32; 3] = [property, 0, 0];
    let mut got = 0u32;
    let ok = unsafe {
        DeviceIoControl(h as _, IOCTL_STORAGE_QUERY_PROPERTY, q.as_ptr().cast(), 12, out.as_mut_ptr().cast(), out.len() as u32, &mut got, std::ptr::null_mut())
    };
    ok != 0 && got >= 8
}

fn ascii_at(buf: &[u8], off: usize) -> String {
    if off == 0 || off >= buf.len() {
        return String::new();
    }
    let end = buf[off..].iter().position(|&b| b == 0).map(|p| off + p).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[off..end]).trim().to_string()
}

/// (bus type, model, seek penalty) from the storage stack.
fn storage(letter: char) -> (Option<u32>, String, Option<bool>) {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    let path = wide(&format!("\\\\.\\{letter}:"));
    let h = unsafe { CreateFileW(path.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
    if h == INVALID_HANDLE_VALUE || h.is_null() {
        return (None, String::new(), None);
    }
    let h = h as isize;
    let mut buf = vec![0u8; 1024];
    let (mut bus, mut model) = (None, String::new());
    if query_property(h, 0, &mut buf) && buf.len() >= 32 {
        let u = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
        bus = Some(u(28));
        let vendor = ascii_at(&buf, u(12) as usize);
        let product = ascii_at(&buf, u(16) as usize);
        model = if vendor.is_empty() || product.to_ascii_lowercase().starts_with(&vendor.to_ascii_lowercase()) { product } else { format!("{vendor} {product}") };
    }
    let mut sp = [0u8; 12];
    let seek = query_property(h, 7, &mut sp).then(|| sp[8] != 0);
    unsafe { CloseHandle(h as _) };
    (bus, model, seek)
}

fn volume(root: &str) -> (String, String) {
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    let w = wide(root);
    let (mut label, mut fs) = ([0u16; 261], [0u16; 261]);
    let ok = unsafe {
        GetVolumeInformationW(w.as_ptr(), label.as_mut_ptr(), 261, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), fs.as_mut_ptr(), 261)
    };
    if ok == 0 {
        return (String::new(), String::new());
    }
    (from_wide(&label), from_wide(&fs))
}

fn space_of(root: &str) -> (u64, u64) {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let w = wide(root);
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    if unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) } == 0 {
        return (0, 0);
    }
    (total, avail)
}

pub fn is_low(total: u64, free: u64) -> bool {
    total > 0 && (free < total / 10 || free < 15 * 1024 * 1024 * 1024)
}

/// Letters with their drive type: 2 removable, 3 fixed, 4 network, 5 optical.
pub fn letters() -> Vec<(char, u32)> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    let mask = unsafe { GetLogicalDrives() };
    (0..26u32)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| {
            let c = (b'A' + i as u8) as char;
            let t = unsafe { GetDriveTypeW(wide(&format!("{c}:\\")).as_ptr()) };
            matches!(t, 2..=5).then_some((c, t))
        })
        .collect()
}

fn drive_row(c: char, t: u32, sys: &str) -> Value {
    let root = format!("{c}:\\");
    let (label, fs) = volume(&root);
    let (total, free) = space_of(&root);
    let (bus, model, seek) = if matches!(t, 2 | 3) { storage(c) } else { (None, String::new(), None) };
    let drive = format!("{c}:");
    json!({
        "drive": drive,
        "label": label,
        "fs": fs,
        "total": total,
        "free": free,
        "model": model,
        "kind": drive_kind(t, bus, seek),
        "system": drive.eq_ignore_ascii_case(sys),
        "low": is_low(total, free),
    })
}

/// Every drive. Each is read on its own thread so a sleeping network share
/// can't hold the list up; a drive that doesn't answer in time keeps its letter only.
pub fn drives() -> Vec<Value> {
    unsafe { SetErrorMode(0x0001 | 0x8000) };
    let sys = system_drive();
    let list = letters();
    let rx: Vec<_> = list
        .iter()
        .map(|&(c, t)| {
            let (tx, rx) = std::sync::mpsc::channel();
            let sys = sys.clone();
            std::thread::spawn(move || {
                let _ = tx.send(drive_row(c, t, &sys));
            });
            (c, t, rx)
        })
        .collect();
    let deadline = std::time::Instant::now() + Duration::from_millis(2500);
    rx.into_iter()
        .map(|(c, t, rx)| {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            rx.recv_timeout(left).unwrap_or_else(|_| {
                let drive = format!("{c}:");
                json!({"drive": drive, "label": "", "fs": "", "total": 0, "free": 0, "model": "",
                       "kind": drive_kind(t, None, None), "system": drive.eq_ignore_ascii_case(&sys), "low": false})
            })
        })
        .collect()
}

// ---------------------------------------------------------------- memory sticks

fn mem_type(t: u8) -> &'static str {
    match t {
        0x12 => "DDR",
        0x13 => "DDR2",
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1B => "LPDDR",
        0x1C => "LPDDR2",
        0x1D => "LPDDR3",
        0x1E => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        _ => "",
    }
}

/// Memory sticks from raw SMBIOS table data: (size in MB, type, speed in MT/s).
pub fn smbios_sticks(table: &[u8]) -> Vec<(u64, &'static str, u32)> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 4 <= table.len() {
        let kind = table[i];
        let len = table[i + 1] as usize;
        if len < 4 || i + len > table.len() {
            break;
        }
        let s = &table[i..i + len];
        if kind == 17 && len >= 0x15 {
            let w = |o: usize| if o + 2 <= len { u16::from_le_bytes([s[o], s[o + 1]]) } else { 0 };
            let size = w(0x0C);
            let mb = match size {
                0 | 0xFFFF => 0,
                0x7FFF if len >= 0x20 => u64::from(u32::from_le_bytes(s[0x1C..0x20].try_into().unwrap()) & 0x7FFF_FFFF),
                n if n & 0x8000 != 0 => u64::from(n & 0x7FFF) / 1024,
                n => u64::from(n),
            };
            if mb > 0 {
                let speed = if w(0x20) != 0 { w(0x20) } else { w(0x15) };
                out.push((mb, mem_type(s[0x12]), u32::from(speed)));
            }
        }
        if kind == 127 {
            break;
        }
        // Skip the string area, which ends with two zero bytes.
        let mut j = i + len;
        while j + 1 < table.len() && !(table[j] == 0 && table[j + 1] == 0) {
            j += 1;
        }
        i = j + 2;
    }
    out
}

fn size_text(mb: u64) -> String {
    if mb % 1024 == 0 {
        format!("{} GB", mb / 1024)
    } else {
        format!("{mb} MB")
    }
}

pub fn sticks_text(sticks: &[(u64, &str, u32)]) -> String {
    if sticks.is_empty() {
        return String::new();
    }
    let same = sticks.iter().all(|s| s.0 == sticks[0].0);
    let mut t = if same {
        format!("{} x {}", sticks.len(), size_text(sticks[0].0))
    } else {
        sticks.iter().map(|s| size_text(s.0)).collect::<Vec<_>>().join(" + ")
    };
    let kind = sticks[0].1;
    if !kind.is_empty() {
        t.push(' ');
        t.push_str(kind);
    }
    let speed = sticks.iter().map(|s| s.2).filter(|&s| s > 0).min().unwrap_or(0);
    if speed > 0 {
        t.push_str(&format!(" {speed}"));
    }
    t
}

fn ram_sticks() -> String {
    use windows_sys::Win32::System::SystemInformation::GetSystemFirmwareTable;
    const RSMB: u32 = u32::from_be_bytes(*b"RSMB");
    let need = unsafe { GetSystemFirmwareTable(RSMB, 0, std::ptr::null_mut(), 0) };
    if need < 8 {
        return String::new();
    }
    let mut buf = vec![0u8; need as usize];
    let got = unsafe { GetSystemFirmwareTable(RSMB, 0, buf.as_mut_ptr(), need) } as usize;
    if got < 8 {
        return String::new();
    }
    let len = u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
    let end = (8 + len).min(got);
    sticks_text(&smbios_sticks(&buf[8..end]))
}

// ---------------------------------------------------------------- the rest

fn cpu_cores() -> usize {
    use windows_sys::Win32::System::SystemInformation::{GetLogicalProcessorInformation, SYSTEM_LOGICAL_PROCESSOR_INFORMATION};
    let mut len = 0u32;
    unsafe { GetLogicalProcessorInformation(std::ptr::null_mut(), &mut len) };
    let each = std::mem::size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
    if len == 0 {
        return 0;
    }
    let mut v: Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION> = vec![unsafe { std::mem::zeroed() }; len as usize / each + 1];
    let mut len2 = (v.len() * each) as u32;
    if unsafe { GetLogicalProcessorInformation(v.as_mut_ptr(), &mut len2) } == 0 {
        return 0;
    }
    v.truncate(len2 as usize / each);
    v.iter().filter(|p| p.Relationship == 0).count()
}

pub fn gpu_details() -> Vec<Value> {
    let class = "HKLM\\SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";
    let mut v: Vec<Value> = Vec::new();
    for sub in reg::subkeys(class) {
        if sub.len() != 4 || !sub.bytes().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let k = format!("{class}\\{sub}");
        let Some(name) = reg::get_str(&k, "DriverDesc").map(|d| d.trim().to_string()).filter(|d| !d.is_empty()) else { continue };
        if v.iter().any(|g| g["name"] == name.as_str()) {
            continue;
        }
        let num = |val: Option<RegVal>| -> u64 {
            match val {
                Some(RegVal::Qword(n)) => n,
                Some(RegVal::Dword(n)) => u64::from(n),
                Some(RegVal::Binary(b)) if b.len() >= 8 => u64::from_le_bytes(b[..8].try_into().unwrap()),
                Some(RegVal::Binary(b)) if b.len() >= 4 => u64::from(u32::from_le_bytes(b[..4].try_into().unwrap())),
                Some(RegVal::Raw(_, b)) if b.len() >= 8 => u64::from_le_bytes(b[..8].try_into().unwrap()),
                Some(RegVal::Raw(_, b)) if b.len() >= 4 => u64::from(u32::from_le_bytes(b[..4].try_into().unwrap())),
                _ => 0,
            }
        };
        let mut vram = num(reg::get(&k, "HardwareInformation.qwMemorySize"));
        if vram == 0 {
            vram = num(reg::get(&k, "HardwareInformation.MemorySize"));
        }
        v.push(json!({"name": name, "vram": vram}));
    }
    v
}

fn displays() -> Vec<String> {
    use windows_sys::Win32::Graphics::Gdi::{EnumDisplayDevicesW, EnumDisplaySettingsW, DEVMODEW, DISPLAY_DEVICEW, ENUM_CURRENT_SETTINGS};
    let mut out = Vec::new();
    for i in 0..16u32 {
        let mut dd: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        if unsafe { EnumDisplayDevicesW(std::ptr::null(), i, &mut dd, 0) } == 0 {
            break;
        }
        if dd.StateFlags & 1 == 0 {
            continue;
        }
        let mut dm: DEVMODEW = unsafe { std::mem::zeroed() };
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if unsafe { EnumDisplaySettingsW(dd.DeviceName.as_ptr(), ENUM_CURRENT_SETTINGS, &mut dm) } == 0 {
            continue;
        }
        if dm.dmPelsWidth == 0 {
            continue;
        }
        out.push(format!("{} x {} at {} Hz", dm.dmPelsWidth, dm.dmPelsHeight, dm.dmDisplayFrequency));
    }
    out
}

fn battery() -> Option<Value> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut p: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut p) } == 0 || p.BatteryFlag & 128 != 0 {
        return None;
    }
    let percent = (p.BatteryLifePercent != 255).then_some(p.BatteryLifePercent);
    Some(json!({"percent": percent, "charging": p.ACLineStatus == 1 || p.BatteryFlag & 8 != 0}))
}

fn joined(parts: &[Option<String>]) -> String {
    parts.iter().flatten().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The new top-level fields, merged into the existing info row.
pub fn extra(row: &mut Value) {
    let cv = "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    let bios = "HKLM\\HARDWARE\\DESCRIPTION\\System\\BIOS";
    let product = reg::get_str(cv, "ProductName").unwrap_or_default();
    let mut edition = product.trim().to_string();
    for p in ["Windows 11 ", "Windows 10 ", "Windows "] {
        if let Some(rest) = edition.strip_prefix(p) {
            edition = rest.to_string();
            break;
        }
    }
    if edition.is_empty() {
        edition = reg::get_str(cv, "EditionID").unwrap_or_default();
    }
    let mut bios_text = joined(&[reg::get_str(bios, "BIOSVendor"), reg::get_str(bios, "BIOSVersion")]);
    if let Some(d) = reg::get_str(bios, "BIOSReleaseDate").filter(|d| !d.trim().is_empty()) {
        bios_text = format!("{bios_text}, {}", d.trim());
    }
    let installed = reg::get_u32(cv, "InstallDate").map(|s| ymd_from_unix(u64::from(s))).unwrap_or_default();
    let Value::Object(m) = row else { return };
    m.insert("system_drive".into(), json!(system_drive()));
    m.insert("edition".into(), json!(edition));
    m.insert("pc_name".into(), json!(std::env::var("COMPUTERNAME").unwrap_or_default()));
    m.insert("board".into(), json!(joined(&[reg::get_str(bios, "BaseBoardManufacturer"), reg::get_str(bios, "BaseBoardProduct")])));
    m.insert("bios".into(), json!(bios_text));
    m.insert("cpu_cores".into(), json!(cpu_cores()));
    m.insert("ram_sticks".into(), json!(ram_sticks()));
    m.insert("gpu_details".into(), json!(gpu_details()));
    m.insert("displays".into(), json!(displays()));
    if let Some(b) = battery() {
        m.insert("battery".into(), b);
    }
    m.insert("installed".into(), json!(installed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(ymd_from_unix(0), "");
        assert_eq!(ymd_from_unix(86_400), "1970-01-02");
        assert_eq!(ymd_from_unix(951_782_400), "2000-02-29");
        assert_eq!(ymd_from_unix(1_735_689_600), "2025-01-01");
    }

    #[test]
    fn kinds() {
        assert_eq!(drive_kind(3, Some(17), Some(false)), "NVMe SSD");
        assert_eq!(drive_kind(3, Some(11), Some(false)), "SSD");
        assert_eq!(drive_kind(3, Some(11), Some(true)), "HDD");
        assert_eq!(drive_kind(3, Some(7), Some(true)), "USB drive");
        assert_eq!(drive_kind(2, None, None), "USB drive");
        assert_eq!(drive_kind(4, None, None), "Network drive");
        assert_eq!(drive_kind(5, None, None), "Optical");
        assert_eq!(drive_kind(3, None, None), "");
    }

    #[test]
    fn low_space() {
        let gb = 1024u64 * 1024 * 1024;
        assert!(is_low(100 * gb, 9 * gb));
        assert!(is_low(1000 * gb, 14 * gb));
        assert!(!is_low(1000 * gb, 200 * gb));
        assert!(!is_low(0, 0));
    }

    fn stick(size: u16, ext: u32, kind: u8, speed: u16, conf: u16) -> Vec<u8> {
        let mut s = vec![0u8; 0x22];
        s[0] = 17;
        s[1] = 0x22;
        s[0x0C..0x0E].copy_from_slice(&size.to_le_bytes());
        s[0x12] = kind;
        s[0x15..0x17].copy_from_slice(&speed.to_le_bytes());
        s[0x1C..0x20].copy_from_slice(&ext.to_le_bytes());
        s[0x20..0x22].copy_from_slice(&conf.to_le_bytes());
        s.extend([b'A', 0, 0]);
        s
    }

    #[test]
    fn memory_sticks() {
        let mut t = Vec::new();
        t.extend(stick(16384, 0, 0x1A, 3600, 3200));
        t.extend(stick(16384, 0, 0x1A, 3600, 3200));
        t.extend(stick(0, 0, 0, 0, 0)); // empty slot
        t.extend([127, 4, 0, 0, 0, 0]);
        assert_eq!(sticks_text(&smbios_sticks(&t)), "2 x 16 GB DDR4 3200");
        let big = stick(0x7FFF, 65536, 0x22, 5600, 0);
        assert_eq!(sticks_text(&smbios_sticks(&big)), "1 x 64 GB DDR5 5600");
        assert_eq!(sticks_text(&[]), "");
    }
}
