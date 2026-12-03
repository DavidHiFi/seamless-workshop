//! One list of everything the user can uninstall: desktop programs from the
//! Uninstall keys and Store apps from the user's package list. Each row gets a
//! real size (measured once and cached when Windows records none) and a 48 px
//! icon saved as a PNG in the cache folder. Removal handles both kinds in one run.

use super::{last_line, msi_remove_args, split_cmd, PS_UTF8, UNINSTALL};
use crate::{pcinfo, png};
use anyhow::{anyhow, bail, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use swo_core::{proc, reg, sys, Ctx};

const REPARSE: u32 = 0x400;
const WALK_CAP: u64 = 100_000;
const SIZE_DAYS: u64 = 7;
const REPO: &str = "HKCU\\Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages";

/// Store apps Windows itself depends on: listed, never offered for removal.
const PROTECTED: &[&str] = &[
    "Microsoft.WindowsStore",
    "Microsoft.StorePurchaseApp",
    "Microsoft.DesktopAppInstaller",
    "Microsoft.SecHealthUI",
    "Microsoft.Winget.Source",
    "Microsoft.AAD.BrokerPlugin",
    "Microsoft.AccountsControl",
    "Microsoft.LockApp",
    "Microsoft.Win32WebViewHost",
    "Microsoft.XboxGameCallableUI",
    "Microsoft.CredDialogHost",
    "Microsoft.ECApp",
    "MicrosoftWindows.Client.CBS",
    "MicrosoftWindows.Client.Core",
    "MicrosoftWindows.UndockedDevKit",
    "windows.immersivecontrolpanel",
];

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn fnv(s: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// `%LOCALAPPDATA%\SeamlessOptimizer\cache`, made if missing.
pub fn cache_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let d = base.join("SeamlessOptimizer").join("cache");
    let _ = std::fs::create_dir_all(d.join("icons"));
    d
}

// ---------------------------------------------------------------- folder sizes, cached

struct Sizes {
    path: PathBuf,
    map: Mutex<HashMap<String, (u64, u64, u64)>>,
    dirty: AtomicBool,
}

impl Sizes {
    fn load(dir: &Path) -> Self {
        let path = dir.join("sizes.json");
        let map = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Sizes { path, map: Mutex::new(map), dirty: AtomicBool::new(false) }
    }

    /// Bytes in a folder. A cached answer is kept for a week while the folder's own date holds.
    fn get(&self, dir: &Path) -> u64 {
        let Ok(md) = std::fs::metadata(dir) else { return 0 };
        if !md.is_dir() {
            return 0;
        }
        let stamp = md.last_write_time();
        let key = dir.to_string_lossy().to_lowercase();
        if let Some(&(b, m, t)) = self.map.lock().unwrap_or_else(|p| p.into_inner()).get(&key) {
            if m == stamp && now().saturating_sub(t) < SIZE_DAYS * 86_400 {
                return b;
            }
        }
        let b = walk(dir);
        self.map.lock().unwrap_or_else(|p| p.into_inner()).insert(key, (b, stamp, now()));
        self.dirty.store(true, Ordering::Relaxed);
        b
    }

    fn save(&self) {
        if !self.dirty.load(Ordering::Relaxed) {
            return;
        }
        let map = self.map.lock().unwrap_or_else(|p| p.into_inner());
        if let Ok(text) = serde_json::to_vec(&*map) {
            let tmp = self.path.with_extension("tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &self.path);
            }
        }
    }
}

/// Folder size, never following links, stopping after WALK_CAP entries.
fn walk(root: &Path) -> u64 {
    let (mut bytes, mut seen) = (0u64, 0u64);
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            seen += 1;
            if seen > WALK_CAP {
                return bytes;
            }
            let Ok(md) = e.metadata() else { continue };
            if md.is_dir() {
                if md.file_attributes() & REPARSE == 0 {
                    stack.push(e.path());
                }
            } else {
                bytes += md.len();
            }
        }
    }
    bytes
}

fn norm(p: &str) -> String {
    p.trim().trim_matches('"').trim_end_matches('\\').to_ascii_lowercase()
}

/// Folders too broad to count as one program's home.
fn too_broad(dir: &str) -> bool {
    let d = norm(dir);
    if d.len() <= 2 || d.starts_with("\\\\") {
        return true;
    }
    let broad = [
        "%ProgramFiles%",
        "%ProgramFiles(x86)%",
        "%ProgramW6432%",
        "%ProgramFiles%\\Common Files",
        "%ProgramFiles(x86)%\\Common Files",
        "%ProgramFiles%\\WindowsApps",
        "%ProgramData%",
        "%SystemRoot%",
        "%SystemRoot%\\System32",
        "%SystemRoot%\\SysWOW64",
        "%USERPROFILE%",
        "%USERPROFILE%\\AppData",
        "%APPDATA%",
        "%LOCALAPPDATA%",
        "%LOCALAPPDATA%\\Programs",
        "%PUBLIC%",
    ];
    broad.iter().any(|b| norm(&sys::expand(b)) == d)
}

/// Inside Windows' own folders or an installer cache: not where a program lives.
fn not_a_home(dir: &str) -> bool {
    let d = norm(dir);
    let win = norm(&sys::expand("%SystemRoot%"));
    d == win || d.starts_with(&format!("{win}\\")) || d.contains("\\package cache\\") || d.contains("\\installer\\{") || d.contains("\\installshield installation information")
}

// ---------------------------------------------------------------- icons

/// A 48 px icon from an exe, dll or ico, saved as PNG. Reused while the file is unchanged.
fn icon_from_file(icons: &Path, file: &str, index: i32) -> Option<PathBuf> {
    let md = std::fs::metadata(file).ok()?;
    let key = format!("{}|{index}|{}|{}", file.to_ascii_lowercase(), md.last_write_time(), md.len());
    let out = icons.join(format!("d-{:016x}.png", fnv(&key)));
    if out.exists() {
        return Some(out);
    }
    let (w, h, rgba) = extract_icon(file, index)?;
    std::fs::write(&out, png::encode(w, h, &rgba)).ok()?;
    Some(out)
}

fn extract_icon(file: &str, index: i32) -> Option<(u32, u32, Vec<u8>)> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, PrivateExtractIconsW};
    let w: Vec<u16> = file.encode_utf16().chain(Some(0)).collect();
    let mut hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON = std::ptr::null_mut();
    let mut id = 0u32;
    let n = unsafe { PrivateExtractIconsW(w.as_ptr(), index, 48, 48, &mut hicon, &mut id, 1, 0) };
    if n == 0 || n == u32::MAX || hicon.is_null() {
        return None;
    }
    let r = icon_pixels(hicon);
    unsafe { DestroyIcon(hicon) };
    r
}

fn icon_pixels(hicon: windows_sys::Win32::UI::WindowsAndMessaging::HICON) -> Option<(u32, u32, Vec<u8>)> {
    use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, DIB_RGB_COLORS, HBITMAP};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetIconInfo, ICONINFO};
    let mut ii: ICONINFO = unsafe { std::mem::zeroed() };
    if unsafe { GetIconInfo(hicon, &mut ii) } == 0 {
        return None;
    }
    let free = |ii: &ICONINFO| unsafe {
        if !ii.hbmColor.is_null() {
            DeleteObject(ii.hbmColor);
        }
        if !ii.hbmMask.is_null() {
            DeleteObject(ii.hbmMask);
        }
    };
    if ii.hbmColor.is_null() {
        free(&ii);
        return None;
    }
    let mut bm: BITMAP = unsafe { std::mem::zeroed() };
    unsafe { GetObjectW(ii.hbmColor, std::mem::size_of::<BITMAP>() as i32, (&mut bm as *mut BITMAP).cast()) };
    let (w, h) = (bm.bmWidth, bm.bmHeight);
    if w <= 0 || h <= 0 || w > 512 || h > 512 {
        free(&ii);
        return None;
    }
    let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
    let read = |bmp: HBITMAP| -> Option<Vec<u8>> {
        let mut bi: BITMAPINFO = unsafe { std::mem::zeroed() };
        bi.bmiHeader.biSize = std::mem::size_of_val(&bi.bmiHeader) as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = 0;
        let mut px = vec![0u8; (w * h * 4) as usize];
        let lines = unsafe { GetDIBits(dc, bmp, 0, h as u32, px.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS) };
        (lines == h).then_some(px)
    };
    let color = read(ii.hbmColor);
    let mut out = None;
    if let Some(mut px) = color {
        if px.chunks_exact(4).all(|p| p[3] == 0) {
            // Old icons keep transparency in the mask: black there means opaque.
            match (!ii.hbmMask.is_null()).then(|| read(ii.hbmMask)).flatten() {
                Some(mask) => {
                    for (p, m) in px.chunks_exact_mut(4).zip(mask.chunks_exact(4)) {
                        p[3] = if m[0] == 0 { 255 } else { 0 };
                    }
                }
                None => px.chunks_exact_mut(4).for_each(|p| p[3] = 255),
            }
        }
        for p in px.chunks_exact_mut(4) {
            p.swap(0, 2);
        }
        out = Some((w as u32, h as u32, px));
    }
    unsafe { DeleteDC(dc) };
    free(&ii);
    out
}

/// "path,index" or a bare path, as found in DisplayIcon.
pub fn parse_icon_ref(s: &str) -> Option<(String, i32)> {
    let s = s.trim().trim_matches('"').trim();
    if s.is_empty() {
        return None;
    }
    let (path, idx) = match s.rsplit_once(',') {
        Some((p, i)) if i.trim().parse::<i32>().is_ok() => (p.trim().trim_matches('"'), i.trim().parse().unwrap()),
        _ => (s, 0),
    };
    let path = sys::expand(path);
    (!path.is_empty()).then_some((path, idx))
}

/// The Store logo variant closest to 48 px, preferring the clear-background one.
pub fn pick_logo(stem: &str, base: u32, names: &[String]) -> Option<String> {
    let stem = stem.to_ascii_lowercase();
    let mut best: Option<(u32, String)> = None;
    for n in names {
        let low = n.to_ascii_lowercase();
        let Some(rest) = low.strip_suffix(".png") else { continue };
        let quals = if rest == stem {
            ""
        } else if let Some(q) = rest.strip_prefix(&format!("{stem}.")) {
            q
        } else {
            continue;
        };
        let mut size = base;
        let mut penalty = 1u32;
        for q in quals.split('_').filter(|q| !q.is_empty()) {
            if let Some(v) = q.strip_prefix("targetsize-") {
                size = v.parse().unwrap_or(base);
            } else if let Some(v) = q.strip_prefix("scale-") {
                size = base * v.parse::<u32>().unwrap_or(100) / 100;
            } else if q == "altform-unplated" {
                penalty = 0;
            } else {
                penalty = 50;
            }
        }
        let score = size.abs_diff(48) * 4 + penalty;
        if best.as_ref().map_or(true, |b| score < b.0) {
            best = Some((score, n.clone()));
        }
    }
    best.map(|b| b.1)
}

fn store_icon(icons: &Path, root: &Path, rel: &str, base: u32) -> Option<PathBuf> {
    let rel = rel.replace('/', "\\");
    let want = root.join(&rel);
    let dir = want.parent()?;
    let stem = want.file_stem()?.to_string_lossy().into_owned();
    let names: Vec<String> = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let file = dir.join(pick_logo(&stem, base, &names)?);
    let md = std::fs::metadata(&file).ok()?;
    let key = format!("{}|{}|{}", file.to_string_lossy().to_ascii_lowercase(), md.last_write_time(), md.len());
    let out = icons.join(format!("s-{:016x}.png", fnv(&key)));
    if !out.exists() {
        std::fs::copy(&file, &out).ok()?;
    }
    Some(out)
}

// ---------------------------------------------------------------- Store apps

fn load_indirect(src: &str) -> Option<String> {
    use windows_sys::Win32::UI::Shell::SHLoadIndirectString;
    let w: Vec<u16> = src.encode_utf16().chain(Some(0)).collect();
    let mut out = [0u16; 512];
    let hr = unsafe { SHLoadIndirectString(w.as_ptr(), out.as_mut_ptr(), out.len() as u32, std::ptr::null()) };
    if hr < 0 {
        return None;
    }
    let end = out.iter().position(|&c| c == 0).unwrap_or(out.len());
    let s = String::from_utf16_lossy(&out[..end]).trim().to_string();
    (!s.is_empty() && !s.starts_with("ms-resource:")).then_some(s)
}

/// Turn "ms-resource:AppName" into readable text using the package's own resources.
fn resolve(full: &str, name: &str, raw: &str) -> Option<String> {
    let raw = raw.trim();
    let Some(res) = raw.strip_prefix("ms-resource:") else {
        return (!raw.is_empty()).then(|| raw.to_string());
    };
    let tries: Vec<String> = if res.starts_with("//") {
        vec![format!("ms-resource:{res}")]
    } else if res.starts_with('/') {
        vec![format!("ms-resource://{name}{res}")]
    } else if res.contains('/') {
        vec![format!("ms-resource://{name}/{res}"), format!("ms-resource://{name}/Resources/{res}")]
    } else {
        vec![format!("ms-resource://{name}/Resources/{res}"), format!("ms-resource://{name}/{res}")]
    };
    tries.iter().find_map(|t| load_indirect(&format!("@{{{full}?{t}}}")))
}

/// "Microsoft.BingWeather" -> "Bing Weather", the last resort for a name.
fn pretty(name: &str) -> String {
    let last = name.rsplit('.').next().unwrap_or(name);
    let mut s = String::new();
    for (i, c) in last.chars().enumerate() {
        if i > 0 && c.is_ascii_uppercase() && !last[..i].ends_with(|p: char| p.is_ascii_uppercase()) {
            s.push(' ');
        }
        s.push(c);
    }
    s
}

fn tag<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let open = format!("<{name}>");
    let i = xml.find(&open)? + open.len();
    let j = xml[i..].find("</")? + i;
    Some(xml[i..j].trim())
}

fn attr<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let i = xml.find(&key)? + key.len();
    let j = xml[i..].find('"')? + i;
    Some(&xml[i..j])
}

fn version_key(v: &str) -> Vec<u64> {
    v.split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// A Store family name is Name_PublisherId.
pub fn valid_family(f: &str) -> bool {
    !f.is_empty() && f.len() < 200 && f.matches('_').count() == 1 && f.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
}

struct StorePkg {
    full: String,
    name: String,
    family: String,
    version: String,
    root: PathBuf,
    display: String,
}

/// The user's Store packages, read from the registry (no PowerShell), newest version of each.
fn store_packages() -> Vec<StorePkg> {
    let win = norm(&sys::expand("%SystemRoot%"));
    let mut by_family: HashMap<String, StorePkg> = HashMap::new();
    for full in reg::subkeys(REPO) {
        let parts: Vec<&str> = full.split('_').collect();
        if parts.len() != 5 || !parts[3].is_empty() {
            continue; // resource packs carry a resource id
        }
        let k = format!("{REPO}\\{full}");
        let Some(root) = reg::get_str(&k, "PackageRootFolder").filter(|r| !r.trim().is_empty()) else { continue };
        if norm(&root).starts_with(&format!("{win}\\")) {
            continue; // parts of Windows itself
        }
        let p = StorePkg {
            family: format!("{}_{}", parts[0], parts[4]),
            name: parts[0].to_string(),
            version: parts[1].to_string(),
            root: PathBuf::from(root.trim()),
            display: reg::get_str(&k, "DisplayName").unwrap_or_default(),
            full,
        };
        match by_family.get(&p.family) {
            Some(old) if version_key(&old.version) >= version_key(&p.version) => {}
            _ => {
                by_family.insert(p.family.clone(), p);
            }
        }
    }
    by_family.into_values().collect()
}

// ---------------------------------------------------------------- list

enum Pending {
    Desktop { key: String, scope: &'static str },
    Store(StorePkg),
}

fn ymd_install_date(s: &str) -> String {
    let s = s.trim();
    if s.len() == 8 && s.bytes().all(|c| c.is_ascii_digit()) {
        format!("{}-{}-{}", &s[..4], &s[4..6], &s[6..])
    } else {
        String::new()
    }
}

fn created(dir: &Path) -> String {
    std::fs::metadata(dir).and_then(|m| m.created()).map(pcinfo::ymd_from_time).unwrap_or_default()
}

fn desktop_row(key: &str, scope: &str, sizes: &Sizes, icons: &Path) -> Option<Value> {
    let name = reg::get_str(key, "DisplayName").map(|s| s.trim().to_string()).filter(|s| !s.is_empty())?;
    if reg::get_u32(key, "SystemComponent") == Some(1) || reg::get_str(key, "ParentKeyName").is_some() {
        return None;
    }
    let release = reg::get_str(key, "ReleaseType").unwrap_or_default().to_ascii_lowercase();
    if release.contains("update") || release.contains("hotfix") {
        return None;
    }
    let un = reg::get_str(key, "UninstallString").filter(|s| !s.trim().is_empty());
    let icon_ref = reg::get_str(key, "DisplayIcon").and_then(|s| parse_icon_ref(&s));

    // Where it lives: InstallLocation, else the folder its icon sits in.
    let mut location = reg::get_str(key, "InstallLocation").map(|s| sys::expand(s.trim().trim_matches('"')).trim_end_matches('\\').to_string()).unwrap_or_default();
    if location.is_empty() || !Path::new(&location).is_dir() {
        location = icon_ref
            .as_ref()
            .and_then(|(p, _)| Path::new(p).parent().map(|d| d.to_string_lossy().into_owned()))
            .filter(|d| !not_a_home(d) && Path::new(d).is_dir())
            .unwrap_or_default();
    }
    let measurable = !location.is_empty() && !too_broad(&location) && !not_a_home(&location);

    let mut bytes = u64::from(reg::get_u32(key, "EstimatedSize").unwrap_or(0)) * 1024;
    if bytes == 0 && measurable {
        bytes = sizes.get(Path::new(&location));
    }
    let raw_date = reg::get_str(key, "InstallDate").unwrap_or_default();
    let mut installed = ymd_install_date(&raw_date);
    if installed.is_empty() && measurable {
        installed = created(Path::new(&location));
    }
    let icon = icon_ref
        .filter(|(p, _)| {
            let low = p.to_ascii_lowercase();
            [".exe", ".dll", ".ico"].iter().any(|e| low.ends_with(e))
        })
        .and_then(|(p, i)| icon_from_file(icons, &p, i))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    Some(json!({
        "key": key,
        "scope": scope,
        "kind": "desktop",
        "name": name,
        "publisher": reg::get_str(key, "Publisher").unwrap_or_default().trim(),
        "version": reg::get_str(key, "DisplayVersion").unwrap_or_default().trim(),
        "bytes": bytes,
        "date": raw_date,
        "installed": installed,
        "location": location,
        "icon": icon,
        "removable": un.is_some() && reg::get_u32(key, "NoRemove") != Some(1),
    }))
}

fn store_row(p: &StorePkg, sizes: &Sizes, icons: &Path) -> Option<Value> {
    let xml = std::fs::read_to_string(p.root.join("AppxManifest.xml")).ok()?;
    if xml.contains("<Framework>true</Framework>") || xml.contains("<ResourcePackage>true</ResourcePackage>") {
        return None;
    }
    let apps = xml.matches("<Application ").count();
    if apps == 0 || xml.matches("AppListEntry=\"none\"").count() >= apps {
        return None; // nothing the user can open: a helper, not an app
    }
    let name = resolve(&p.full, &p.name, &p.display)
        .or_else(|| tag(&xml, "DisplayName").and_then(|d| resolve(&p.full, &p.name, d)))
        .unwrap_or_else(|| pretty(&p.name));
    let publisher = tag(&xml, "PublisherDisplayName").and_then(|d| resolve(&p.full, &p.name, d)).unwrap_or_default();
    let icon = attr(&xml, "Square44x44Logo")
        .and_then(|rel| store_icon(icons, &p.root, rel, 44))
        .or_else(|| tag(&xml, "Logo").and_then(|rel| store_icon(icons, &p.root, rel, 50)))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let protected = PROTECTED.iter().any(|n| n.eq_ignore_ascii_case(&p.name));
    Some(json!({
        "key": format!("store:{}", p.family),
        "scope": "user",
        "kind": "store",
        "name": name,
        "publisher": publisher,
        "version": p.version,
        "bytes": sizes.get(&p.root),
        "date": "",
        "installed": created(&p.root),
        "location": p.root.to_string_lossy(),
        "icon": icon,
        "removable": !protected,
    }))
}

pub fn list(ctx: &Ctx) -> Result<()> {
    let cache = cache_dir();
    let icons = cache.join("icons");
    let sizes = Sizes::load(&cache);
    let mut jobs: Vec<Pending> = Vec::new();
    for (root, scope) in UNINSTALL.iter().zip(["machine", "machine32", "user"]) {
        for sub in reg::subkeys(root) {
            jobs.push(Pending::Desktop { key: format!("{root}\\{sub}"), scope });
        }
    }
    jobs.extend(store_packages().into_iter().map(Pending::Store));

    let next = AtomicUsize::new(0);
    let rows = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(2, 8);
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(j) = jobs.get(i) else { break };
                let r = match j {
                    Pending::Desktop { key, scope } => desktop_row(key, scope, &sizes, &icons),
                    Pending::Store(p) => store_row(p, &sizes, &icons),
                };
                if let Some(r) = r {
                    rows.lock().unwrap_or_else(|p| p.into_inner()).push(r);
                }
            });
        }
    });
    sizes.save();
    let mut rows = rows.into_inner().unwrap_or_else(|p| p.into_inner());
    rows.sort_by_key(|r| r["name"].as_str().unwrap_or("").to_lowercase());
    for r in rows {
        ctx.emit.row("programs", r);
    }
    Ok(())
}

// ---------------------------------------------------------------- remove

/// A direct child of one of the Uninstall roots.
pub fn is_uninstall_key(key: &str) -> bool {
    UNINSTALL.iter().any(|r| key.len() > r.len() + 1 && key[..r.len()].eq_ignore_ascii_case(r) && key.as_bytes()[r.len()] == b'\\' && !key[r.len() + 1..].contains('\\'))
}

fn remove_store(ctx: &Ctx, family: &str) -> Result<String> {
    if !valid_family(family) {
        bail!("not a Store app");
    }
    let name = family.split('_').next().unwrap_or("");
    if PROTECTED.iter().any(|n| n.eq_ignore_ascii_case(name)) {
        bail!("Windows needs this app, so it stays");
    }
    if ctx.dry_run {
        return Ok("dry run".into());
    }
    let script = format!(
        "{PS_UTF8}$p=@(Get-AppxPackage | Where-Object {{ $_.PackageFamilyName -eq '{family}' }}); \
         if($p.Count -eq 0){{ throw 'It is not installed' }}; \
         $p | Remove-AppxPackage; \
         if(@(Get-AppxPackage | Where-Object {{ $_.PackageFamilyName -eq '{family}' }}).Count){{ throw 'Windows kept it' }}"
    );
    let o = proc::powershell(&script)?;
    if o.code != 0 {
        bail!("{}", last_line(&o.text()));
    }
    Ok("Removed".into())
}

/// The command that removes a desktop program: quiet when it offers that.
fn remove_command(key: &str) -> Result<(String, String, bool)> {
    if let Some(q) = reg::get_str(key, "QuietUninstallString").filter(|s| !s.trim().is_empty()) {
        let (exe, args) = split_cmd(&q).ok_or_else(|| anyhow!("can't read the uninstaller"))?;
        return Ok((exe, args, true));
    }
    let un = reg::get_str(key, "UninstallString").filter(|s| !s.trim().is_empty()).ok_or_else(|| anyhow!("this program has no uninstaller"))?;
    let (exe, mut args) = split_cmd(&un).ok_or_else(|| anyhow!("can't read the uninstaller"))?;
    let low = exe.to_ascii_lowercase();
    if low.ends_with("msiexec.exe") || low == "msiexec" {
        args = msi_remove_args(&args);
        if args.to_ascii_lowercase().contains("/x") {
            if !args.to_ascii_lowercase().contains("/q") {
                args.push_str(" /qn");
            }
            if !args.to_ascii_lowercase().contains("/norestart") {
                args.push_str(" /norestart");
            }
            return Ok((exe, args, true));
        }
    }
    Ok((exe, args, false))
}

fn remove_desktop(ctx: &Ctx, key: &str) -> Result<String> {
    if !is_uninstall_key(key) {
        bail!("not an installed program entry");
    }
    if !reg::key_exists(key) {
        return Ok("Already gone".into());
    }
    if key.starts_with("HKLM") && !ctx.elevated {
        bail!("needs admin");
    }
    let (exe, args, quiet) = remove_command(key)?;
    if ctx.dry_run {
        return Ok(format!("dry run ({})", if quiet { "quiet" } else { "uninstaller opens" }));
    }
    // No console window; an uninstaller with its own window still shows it.
    let mut c = std::process::Command::new(&exe);
    if !args.is_empty() {
        c.raw_arg(&args);
    }
    c.creation_flags(proc::CREATE_NO_WINDOW);
    let status = c.status().map_err(|e| anyhow!("could not start the uninstaller: {e}"))?;
    // Some uninstallers hand over to a copy of themselves and return at once.
    for _ in 0..30 {
        if !reg::key_exists(key) {
            return Ok("Removed".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    match status.code() {
        Some(0) | None => bail!("The uninstaller closed, but the program is still listed"),
        Some(1602) => bail!("Cancelled"),
        Some(n) => bail!("The uninstaller stopped with code {n}"),
    }
}

pub fn remove(ctx: &Ctx, keys: &[String]) -> Result<()> {
    if keys.is_empty() {
        bail!("say which programs to remove");
    }
    let total = keys.len() as u64;
    for (i, key) in keys.iter().enumerate() {
        ctx.emit.progress("tool.programs", i as u64, total, key);
        let r = match key.strip_prefix("store:") {
            Some(fam) => remove_store(ctx, fam),
            None => remove_desktop(ctx, key),
        };
        let (ok, message) = match r {
            Ok(m) => (true, m),
            Err(e) => (false, format!("{e:#}")),
        };
        ctx.emit.row("programs", json!({"key": key, "ok": ok, "message": message}));
    }
    ctx.emit.progress("tool.programs", total, total, "done");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_refs() {
        assert_eq!(parse_icon_ref("\"C:\\A B\\app.exe\",0"), Some(("C:\\A B\\app.exe".into(), 0)));
        assert_eq!(parse_icon_ref("C:\\A\\app.exe,-101"), Some(("C:\\A\\app.exe".into(), -101)));
        assert_eq!(parse_icon_ref("C:\\A\\app.ico"), Some(("C:\\A\\app.ico".into(), 0)));
        assert_eq!(parse_icon_ref("  "), None);
    }

    #[test]
    fn logo_pick() {
        let names: Vec<String> = [
            "WeatherAppList.scale-200.png",
            "WeatherAppList.targetsize-48.png",
            "WeatherAppList.targetsize-48_altform-unplated.png",
            "WeatherAppList.targetsize-48_altform-lightunplated.png",
            "WeatherAppList.targetsize-256.png",
            "Other.png",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(pick_logo("WeatherAppList", 44, &names).as_deref(), Some("WeatherAppList.targetsize-48_altform-unplated.png"));
        let scaled: Vec<String> = ["Logo.scale-100.png", "Logo.scale-400.png"].iter().map(|s| s.to_string()).collect();
        assert_eq!(pick_logo("Logo", 44, &scaled).as_deref(), Some("Logo.scale-100.png"));
        assert_eq!(pick_logo("Missing", 44, &scaled), None);
    }

    #[test]
    fn store_keys() {
        assert!(valid_family("Microsoft.BingWeather_8wekyb3d8bbwe"));
        assert!(!valid_family("Microsoft.BingWeather_8wekyb3d8bbwe'; Remove-Item x"));
        assert!(!valid_family("nounderscore"));
        assert!(!valid_family(""));
    }

    #[test]
    fn uninstall_keys() {
        assert!(is_uninstall_key("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\App"));
        assert!(!is_uninstall_key("HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\App\\Sub"));
        assert!(!is_uninstall_key("HKLM\\SOFTWARE\\Other\\App"));
    }

    #[test]
    fn broad_folders_are_never_measured() {
        assert!(too_broad("C:\\"));
        assert!(too_broad(&sys::expand("%ProgramFiles%")));
        assert!(too_broad(&format!("{}\\", sys::expand("%LOCALAPPDATA%"))));
        assert!(!too_broad(&format!("{}\\SomeApp", sys::expand("%ProgramFiles%"))));
        assert!(not_a_home(&sys::expand("%SystemRoot%\\System32")));
    }

    #[test]
    fn names() {
        assert_eq!(pretty("Microsoft.BingWeather"), "Bing Weather");
        assert_eq!(ymd_install_date("20241005"), "2024-10-05");
        assert_eq!(ymd_install_date("10/5/2024"), "");
        assert_eq!(attr("<x Square44x44Logo=\"A\\b.png\" y=\"1\">", "Square44x44Logo"), Some("A\\b.png"));
        assert_eq!(tag("<Properties><DisplayName>Hi</DisplayName>", "DisplayName"), Some("Hi"));
    }
}
