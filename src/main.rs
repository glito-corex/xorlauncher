#![windows_subsystem = "windows"]
use std::{cell::{Cell, RefCell}, collections::HashMap, ffi::c_void, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::{Mutex, atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU8, Ordering::Relaxed}}};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*};
use windows_sys::Win32::System::{DataExchange::*, LibraryLoader::*, Memory::*};
use windows_sys::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use windows_sys::Win32::UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};
use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OPENFILENAMEW};

// Link opened by Ultra Booster's GET button: put your Edge Add-ons store page here if you have one.
const EDGE_STORE: &str = "https://corexinstitut.netlify.app";
const SITE: &str = "https://corexinstitut.netlify.app";
const PLACEHOLDER: &str = "Search apps...";
const FOOTER_TEXT: &str = "© 2026 Corex Institut – MIT License";
const LICENSE_TEXT: &str = "MIT License\n\nCopyright (c) 2026 Corex Institut\n\nPermission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the \"Software\"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:\n\nThe above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.";
const CATS: [&str; 3] = ["Tools", "Games", "AI"];

macro_rules! g { ($a:expr) => { concat!("https://github.com/glito-corex/", $a) }; }
/// Store = opens a link (the user installs it themselves) · Web = opens a website
/// Setup = downloads then runs the installer · Zip / Exe = installs into AppData + Start menu
#[derive(Clone, Copy, PartialEq)]
enum Kind { Store, Web, Setup, Zip, Exe }
struct App { name: &'static str, ver: &'static str, plat: &'static str, kind: Kind, cat: usize, gh: &'static str, dl: &'static str, desc: &'static str, more: &'static str }
const fn app(name: &'static str, ver: &'static str, plat: &'static str, kind: Kind, cat: usize, gh: &'static str, dl: &'static str, desc: &'static str, more: &'static str) -> App {
    App { name, ver, plat, kind, cat, gh, dl, desc, more }
}
const APPS: [App; 12] = [
 app("YT_install","1.0.0","Windows",Kind::Zip,0,g!("yt-install"),g!("yt-install/releases/download/v1.0.0/YT-install.zip"),
  "Get music or videos from a YouTube link or playlist. Paste the address and the program does the rest, saving the files to your device.",
  "YT_install runs with standard user rights: you don’t need to launch it as administrator. It relies on the IXD library, described in the documentation."),
 app("Sonora","1.0.0","Windows",Kind::Exe,0,g!("Sonora"),g!("Sonora/releases/download/v1.0.0/sonora.exe"),
  "An audio player for your music and podcasts. Sound only, no video: the interface stays light, fast and free of unnecessary elements.",
  "To fill Sonora, download your music and podcasts with YT_install. Like it, Sonora works without administrator rights."),
 app("Ultra Booster V9","1.0","Chrome, Edge, Brave, Opera",Kind::Store,0,"https://codeberg.org/glito/Code_Ultra_Booster_V9",EDGE_STORE,
  "An extension that optimizes the sites you use every day: YouTube, Instagram, TikTok, Snapchat, Facebook, X, and AI sites like ChatGPT, Claude and Gemini.",
  "The extension stays light, needs no complex setup, and only asks for the permissions it needs to work."),
 app("Corex Nuage","1.2.0","Windows",Kind::Setup,0,g!("Corex-Nuage"),g!("Corex-Nuage/releases/download/v1.2.0/Corex.Nuage.setup.exe"),
  "Your file space, which Corex Aria can read to help you. Desktop app.",""),
 app("BlockDeck","1.1.0","Windows",Kind::Setup,1,"https://codeberg.org/glito/blockdesk","https://codeberg.org/glito/blockdesk/releases/download/blockdesk-v1.1.0/BlockDeck-Setup-1.1.0.exe",
  "A Windows app made for Minecraft players, with a blocky look inspired by the game.",""),
 app("Plants vs Zombies","1.0.0","Windows",Kind::Setup,1,g!("Plants-vs-Zombies"),g!("Plants-vs-Zombies/releases/download/v1.0.0/Plant-VS-Zombies.Setup.exe"),
  "The garden-defense game, as a desktop version. Install it and play, no browser needed.",""),
 app("Corex Aria","1.2.0","Windows, Android",Kind::Setup,2,g!("Corex-Aria"),g!("Corex-Aria/releases/download/v1.2.0/Corex.Aria.setup.exe"),
  "The assistant for desktop and Android. It helps you, does research and reads the files and images from Corex Nuage and Corex Aria img.",""),
 app("Corex Aria img","1.2.0","Windows",Kind::Setup,2,g!("Corex-Aria-Img"),g!("Corex-Aria-Img/releases/download/v1.2.0/Corex.Aria.img.setup.exe"),
  "Generates images from your description, including adult (18+) content with adult mode, which is off by default. Illegal content remains forbidden.",""),
 app("Corex Aria VD","1.2.0","Windows",Kind::Setup,2,g!("Corex-Aria-Vd"),g!("Corex-Aria-Vd/releases/download/v1.2.0/Corex-Aria-vd.setup.exe"),
  "Drop in a video, a sound or an image: trimming, conversion, compression or audio extraction, right on your device. Nothing leaves it.",""),
 app("Corex Xorion","1.2.0","Windows",Kind::Setup,2,g!("Corex-Xorion"),g!("Corex-Xorion/releases/download/v1.2.0/Corex.xorion.setup.exe"),
  "An advanced image-generation studio built for professional use: logos, icons, banners, avatars, realistic photos. No adult content.",
  "Describe your idea, Xorion writes the detailed prompt and generates the image, which you can refine by continuing the conversation."),
 app("Corex Meta","1.1.0","Windows",Kind::Setup,2,g!("Corex-Meta"),g!("Corex-Meta/releases/download/v1.1.0/Meta.setup.exe"),
  "Meta AI (meta.ai), Meta’s AI assistant, in a Windows app: chat, ask questions and create images without going through the browser.",""),
 app("Corex DeepSeek","1.0.0","Windows",Kind::Setup,2,g!("Corex-Deepseek"),g!("Corex-Deepseek/releases/download/v1.0.0/DeepSeek_1.0.0.setup.exe"),
  "DeepSeek, the AI assistant, in a Windows app: chat and ask your questions without going through the browser.",""),
];

// App icons: 128x128 premultiplied BGRA images generated from the .ico files (assets/icons). Same order as APPS.
static ICONS: [&[u8]; 12] = [
    include_bytes!("../assets/icons/yt-install.bgra"), include_bytes!("../assets/icons/sonora.bgra"), include_bytes!("../assets/icons/ultra-booster.bgra"),
    include_bytes!("../assets/icons/corex-nuage.bgra"), include_bytes!("../assets/icons/blockdeck.bgra"), include_bytes!("../assets/icons/plants-vs-zombies.bgra"),
    include_bytes!("../assets/icons/corex-aria.bgra"), include_bytes!("../assets/icons/corex-aria-img.bgra"), include_bytes!("../assets/icons/corex-aria-vd.bgra"),
    include_bytes!("../assets/icons/corex-xorion.bgra"), include_bytes!("../assets/icons/corex-meta.bgra"), include_bytes!("../assets/icons/corex-deepseek.bgra"),
];
static SUITE_ICON: &[u8] = include_bytes!("../assets/icons/suite.bgra");

#[derive(Clone, Copy, PartialEq)]
enum Dlg { Install(usize), Uninstall(usize), Info(usize), License }
#[derive(Clone, Copy, PartialEq)]
enum Act { Gh(usize), Dl(usize), Pin(usize), More(usize), Min, Max, Close, MenuItem(u8), Scrim, DlgOk, DlgCancel, License, Panel }
enum E { H(&'static str, i32), I(usize, i32, i32), Footer(i32) }
#[derive(Default)]
struct St { scroll: i32, query: String, ph: bool, pins: Vec<usize>, hits: Vec<(RECT, Act)>, hover: Option<Act>, edit: isize, brush: isize, fonts: [isize; 6], menu: Option<(usize, RECT)>, dlg: Option<Dlg> }
thread_local! { static ST: RefCell<St> = RefCell::new(St::default()); static SC: Cell<i32> = Cell::new(100); static BASE: Cell<i32> = Cell::new(100); static ZOOM: Cell<i32> = Cell::new(100); static BB: Cell<(isize, isize, i32, i32)> = Cell::new((0, 0, 0, 0)); static BGC: Cell<(isize, isize)> = Cell::new((0, 0)); static ICACHE: RefCell<HashMap<(usize, i32), isize>> = RefCell::new(HashMap::new()); }
const Z: AtomicU8 = AtomicU8::new(0);
static STATE: [AtomicU8; APPS.len()] = [Z; APPS.len()]; // 0 idle · 1 downloading · 2 installing · 3 failed
static INST: AtomicU32 = AtomicU32::new(0);
static HWND_G: AtomicIsize = AtomicIsize::new(0);
static FOUND: Mutex<Vec<(usize, PathBuf)>> = Mutex::new(Vec::new()); // installed apps + path to launch
static MANUAL: Mutex<Vec<(String, PathBuf)>> = Mutex::new(Vec::new());
static SCANNING: AtomicBool = AtomicBool::new(false);
static ORIG_EDIT: AtomicIsize = AtomicIsize::new(0);
static USE_RGN: AtomicBool = AtomicBool::new(false); // repli coins arrondis (Windows 10)

const BG: u32 = rgb(17, 15, 16); const GLOW: u32 = rgb(58, 36, 24); const PANEL: u32 = rgb(33, 28, 28);
const CARD: u32 = rgb(30, 26, 26); const ITEM: u32 = rgb(23, 20, 21); const LINE: u32 = rgb(56, 47, 44);
const TEXT: u32 = rgb(250, 244, 238); const MUTE: u32 = rgb(166, 153, 146); const ACCENT: u32 = rgb(255, 170, 80);
const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | g << 8 | b << 16 }
fn sc(v: i32) -> i32 { SC.with(|c| v * c.get() / 100) }
fn r(l: i32, t: i32, rr: i32, b: i32) -> RECT { RECT { left: l, top: t, right: rr, bottom: b } }
fn wz(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn top() -> i32 { sc(48) }
fn cols(cw: i32) -> i32 { if cw - 2 * sc(20) >= sc(1100) { 2 } else { 1 } }

// ---------- Installation ----------
fn env(k: &str) -> PathBuf { PathBuf::from(std::env::var(k).unwrap_or_else(|_| ".".into())) }
fn install_dir(a: &App) -> PathBuf { env("LOCALAPPDATA").join("Programs").join(a.name) }
fn lnk_path(a: &App) -> PathBuf { env("APPDATA").join("Microsoft/Windows/Start Menu/Programs").join(format!("{}.lnk", a.name)) }
fn q(p: &Path) -> String { p.to_string_lossy().replace('\'', "''") }
fn norm(s: &str) -> String { s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect() }
// Desktop / Downloads / Documents can be moved (OneDrive, localized names): ask Windows where they really are.
fn expand(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]); let after = &rest[i + 1..];
        match after.find('%') { Some(j) => { out.push_str(&std::env::var(&after[..j]).unwrap_or_default()); rest = &after[j + 1..]; } None => { out.push_str(&rest[i..]); rest = ""; break; } }
    }
    out.push_str(rest); out
}
fn user_folder(value: &str, fallback: &str) -> PathBuf {
    let mut res = None;
    unsafe {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, wz("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\User Shell Folders").as_ptr(), 0, KEY_READ, &mut hk) == 0 { res = reg_str(hk, value); RegCloseKey(hk); }
    }
    res.map(|s| PathBuf::from(expand(&s))).filter(|p| p.is_dir()).unwrap_or_else(|| env("USERPROFILE").join(fallback))
}
fn is_exe(p: &Path) -> bool { p.extension().map_or(false, |e| e.eq_ignore_ascii_case("exe")) }
// Names Windows may show for an app: "Corex DeepSeek" is installed as "DeepSeek" (folder, exe, registry...).
// So besides the full name, we also accept the name without "Corex" (exact match, optional version number).
fn aliases(a: &App) -> Vec<String> {
    let k = norm(a.name); let mut v = vec![];
    if let Some(r) = k.strip_prefix("corex") { if r.len() >= 4 { v.push(r.to_string()); } }
    if a.name == "Corex DeepSeek" { v.push("deepseektauri".into()); }
    v
}
// Which app does this name belong to? The longest key wins: "Corex Aria img" -> Aria img (not Aria).
// Names containing setup / install / update... (installers, uninstallers) are ignored.
fn owner(name: &str) -> Option<usize> {
    let n = norm(name); let mut best: Option<(usize, usize)> = None;
    for (i, a) in APPS.iter().enumerate() {
        if matches!(a.kind, Kind::Store | Kind::Web) { continue; }
        let mut cands = vec![(norm(a.name), false)];
        cands.extend(aliases(a).into_iter().map(|x| (x, true)));
        for (k, strict) in cands {
            if !n.starts_with(&k) { continue; }
            let rest = &n[k.len()..];
            let ok = if strict { rest.chars().all(|c| c.is_ascii_digit() || c == 'v') }
                else { !["setup", "install", "unins", "update", "crash", "patch", "download"].iter().any(|w| rest.contains(w)) };
            if ok && best.map_or(true, |(_, l)| k.len() > l) { best = Some((i, k.len())); }
        }
    }
    best.map(|b| b.0)
}
fn lnk_roots() -> Vec<PathBuf> { vec![env("APPDATA").join("Microsoft/Windows/Start Menu/Programs"), env("PROGRAMDATA").join("Microsoft/Windows/Start Menu/Programs"), user_folder("Desktop", "Desktop"), env("PUBLIC").join("Desktop")] }
// (folder, whether to also look one level deeper — for Program Files\\Publisher\\App)
fn dir_roots() -> Vec<(PathBuf, bool)> {
    vec![(env("LOCALAPPDATA").join("Programs"), true), (env("LOCALAPPDATA"), true), (env("ProgramFiles"), true), (env("ProgramW6432"), true), (env("ProgramFiles(x86)"), true), (PathBuf::from(format!("{}\\Programmes", std::env::var("SystemDrive").unwrap_or("C:".into()))), true),
         (user_folder("{374DE290-123F-4565-9164-ACA4D7DD5E55}", "Downloads"), false), (user_folder("Desktop", "Desktop"), false), (user_folder("Personal", "Documents"), false)]
}
fn scan_lnk(dir: &Path, depth: u8, found: &mut Vec<Option<PathBuf>>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { if depth < 3 { scan_lnk(&p, depth + 1, found); } }
        else if p.extension().map_or(false, |x| x.eq_ignore_ascii_case("lnk")) {
            if let Some(i) = owner(&p.file_stem().unwrap().to_string_lossy()) { if found[i].is_none() { found[i] = Some(p); } }
        }
    }
}
fn scan_dir(dir: &Path, deep: bool, found: &mut Vec<Option<PathBuf>>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        match owner(&stem) {
            Some(i) => { if found[i].is_some() { continue; }
                if p.is_dir() { found[i] = find_exe(&p, &norm(APPS[i].name)); } else if is_exe(&p) { found[i] = Some(p); } }
            None => { if deep && p.is_dir() { scan_dir(&p, false, found); } }
        }
    }
}
unsafe fn reg_str(k: HKEY, name: &str) -> Option<String> {
    let n = wz(name); let (mut ty, mut len) = (0u32, 0u32);
    if RegQueryValueExW(k, n.as_ptr(), null(), &mut ty, null_mut(), &mut len) != 0 || !(ty == 1 || ty == 2) || len == 0 { return None; }
    let mut buf = vec![0u16; len as usize / 2 + 2];
    if RegQueryValueExW(k, n.as_ptr(), null(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut len) != 0 { return None; }
    let l = buf.iter().position(|&c| c == 0).unwrap_or(buf.len()); Some(String::from_utf16_lossy(&buf[..l]))
}
fn exe_of(s: &str) -> Option<PathBuf> {
    let s = s.trim();
    let s = if let Some(r) = s.strip_prefix('"') { r.split('"').next().unwrap_or("").to_string() }
        else { match s.to_ascii_lowercase().find(".exe") { Some(i) => s[..i + 4].to_string(), None => s.split(',').next().unwrap_or("").to_string() } };
    let p = PathBuf::from(s); if p.exists() { Some(p) } else { None }
}
// "Installed apps": this is where Windows lists ALL installed apps, wherever they are (Program Files, another drive...)
fn reg_scan(found: &mut Vec<Option<PathBuf>>) { unsafe {
    for (root, view) in [(HKEY_LOCAL_MACHINE, 0x100u32), (HKEY_LOCAL_MACHINE, 0x200), (HKEY_CURRENT_USER, 0)] {
        let mut hk: HKEY = null_mut();
        if RegOpenKeyExW(root, wz("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall").as_ptr(), 0, KEY_READ | view, &mut hk) != 0 { continue; }
        let mut i = 0u32;
        loop {
            let (mut name, mut nl) = ([0u16; 256], 256u32);
            if RegEnumKeyExW(hk, i, name.as_mut_ptr(), &mut nl, null(), null_mut(), null_mut(), null_mut()) != 0 { break; }
            i += 1;
            let mut sk: HKEY = null_mut();
            if RegOpenKeyExW(hk, name.as_ptr(), 0, KEY_READ | view, &mut sk) != 0 { continue; }
            if let Some(idx) = reg_str(sk, "DisplayName").and_then(|d| owner(&d)) {
                if found[idx].is_none() {
                    let key = norm(APPS[idx].name);
                    let icon = reg_str(sk, "DisplayIcon").and_then(|s| exe_of(&s)).filter(|p| is_exe(p) && !p.to_string_lossy().to_lowercase().contains("unins"));
                    let loc = reg_str(sk, "InstallLocation").map(PathBuf::from).filter(|p| p.is_dir());
                    let un = reg_str(sk, "UninstallString").and_then(|s| exe_of(&s)).and_then(|p| p.parent().map(|d| d.to_path_buf()));
                    found[idx] = icon.or_else(|| loc.and_then(|d| find_exe(&d, &key))).or_else(|| un.and_then(|d| find_exe(&d, &key)));
                }
            }
            RegCloseKey(sk);
        }
        RegCloseKey(hk);
    }
} }
fn refresh() {
    let mut found: Vec<Option<PathBuf>> = vec![None; APPS.len()];
    for (n, p) in MANUAL.lock().unwrap().iter() { if let Some(i) = APPS.iter().position(|a| a.name == n.as_str()) { if p.exists() { found[i] = Some(p.clone()); } } }
    for (i, a) in APPS.iter().enumerate() { if found[i].is_none() && !matches!(a.kind, Kind::Store | Kind::Web) && install_dir(a).exists() { found[i] = find_exe(&install_dir(a), &norm(a.name)); } }
    reg_scan(&mut found);
    for r in lnk_roots() { scan_lnk(&r, 0, &mut found); }
    for (r, deep) in dir_roots() { scan_dir(&r, deep, &mut found); }
    let (mut m, mut v) = (0u32, vec![]);
    for (i, p) in found.into_iter().enumerate() { if let Some(p) = p { m |= 1 << i; v.push((i, p)); } }
    *FOUND.lock().unwrap() = v; INST.store(m, Relaxed);
}
fn rescan() { if SCANNING.swap(true, Relaxed) { return; } std::thread::spawn(|| { refresh(); SCANNING.store(false, Relaxed); notify(); }); }
fn paths_file() -> PathBuf { env("APPDATA").join("CorexSuite").join("paths.txt") }
fn load_manual() { if let Ok(t) = std::fs::read_to_string(paths_file()) { *MANUAL.lock().unwrap() = t.lines().filter_map(|l| l.split_once('|')).map(|(n, p)| (n.to_string(), PathBuf::from(p))).collect(); } }
fn save_manual(name: &str, p: PathBuf) {
    let mut m = MANUAL.lock().unwrap(); m.retain(|(n, _)| n != name); m.push((name.into(), p));
    let txt = m.iter().map(|(n, p)| format!("{}|{}", n, p.display())).collect::<Vec<_>>().join("\n");
    let f = paths_file(); let _ = std::fs::create_dir_all(f.parent().unwrap()); let _ = std::fs::write(f, txt);
}
fn zoom_path() -> PathBuf { env("APPDATA").join("CorexSuite").join("zoom.txt") }
unsafe fn pick_exe(hw: HWND) -> Option<PathBuf> {
    let mut buf = [0u16; 520]; let filter: Vec<u16> = "Applications (*.exe, *.lnk)\0*.exe;*.lnk\0\0".encode_utf16().collect();
    let title = wz("Choose the installed app");
    let mut o: OPENFILENAMEW = std::mem::zeroed();
    o.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32; o.hwndOwner = hw; o.lpstrFilter = filter.as_ptr();
    o.lpstrFile = buf.as_mut_ptr(); o.nMaxFile = 520; o.lpstrTitle = title.as_ptr(); o.Flags = 0x1000 | 0x800;
    if GetOpenFileNameW(&mut o) != 0 { let n = buf.iter().position(|&c| c == 0).unwrap_or(0); Some(PathBuf::from(String::from_utf16_lossy(&buf[..n]))) } else { None }
}
fn notify() { unsafe { PostMessageW(HWND_G.load(Relaxed) as HWND, WM_APP, 0, 0); } }
fn set(k: usize, v: u8) { STATE[k].store(v, Relaxed); notify(); }
fn ps(script: &str) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(0x0800_0000).status().map(|s| s.success()).unwrap_or(false)
}
#[link(name = "urlmon")]
extern "system" { fn URLDownloadToFileW(c: *mut c_void, url: *const u16, file: *const u16, r: u32, cb: *mut c_void) -> i32; }
fn download(url: &str, f: &Path) -> bool { let (u, p) = (wz(url), wz(&f.to_string_lossy())); unsafe { URLDownloadToFileW(null_mut(), u.as_ptr(), p.as_ptr(), 0, null_mut()) == 0 } }
fn find_exe(d: &Path, key: &str) -> Option<PathBuf> {
    let (mut queue, mut fallback) = (vec![(d.to_path_buf(), 0u8)], None);
    while !queue.is_empty() {
        let (cur, depth) = queue.remove(0);
        let Ok(rd) = std::fs::read_dir(&cur) else { continue };
        let mut dirs = vec![];
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() { if depth < 3 { dirs.push((p, depth + 1)); } }
            else if p.extension().map_or(false, |x| x.eq_ignore_ascii_case("exe")) {
                let n = p.file_stem().unwrap().to_string_lossy().to_lowercase();
                if n.contains("unins") || n.contains("update") || n.contains("crash") { continue; }
                if norm(&n).starts_with(key) { return Some(p); }
                if fallback.is_none() { fallback = Some(p); }
            }
        }
        queue.extend(dirs);
    }
    fallback
}
fn shortcut(a: &App) -> bool {
    let Some(exe) = find_exe(&install_dir(a), &norm(a.name)) else { return false };
    let lnk = lnk_path(a);
    let _ = std::fs::create_dir_all(lnk.parent().unwrap());
    ps(&format!("$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}');$s.TargetPath='{}';$s.WorkingDirectory='{}';$s.Save()", q(&lnk), q(&exe), q(exe.parent().unwrap())))
}
fn job(k: usize) {
    let a = &APPS[k]; set(k, 1);
    let tmp = std::env::temp_dir().join("CorexSuite"); let _ = std::fs::create_dir_all(&tmp);
    let file = tmp.join(a.dl.rsplit('/').next().unwrap_or("download.bin"));
    let _ = std::fs::remove_file(&file);
    if !download(a.dl, &file) { return set(k, 3); }
    let ok = match a.kind {
        Kind::Setup => { unsafe { open(&file.to_string_lossy()); } true }
        Kind::Exe => { set(k, 2); let d = install_dir(a); let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).is_ok() && std::fs::copy(&file, d.join(file.file_name().unwrap())).is_ok() && shortcut(a) }
        Kind::Zip => { set(k, 2); let d = install_dir(a); let _ = std::fs::remove_dir_all(&d);
            ps(&format!("Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force", q(&file), q(&d))) && shortcut(a) }
        _ => true,
    };
    if matches!(a.kind, Kind::Zip | Kind::Exe) { let _ = std::fs::remove_file(&file); }
    refresh(); set(k, if ok { 0 } else { 3 });
}
fn action(k: usize) {
    let a = &APPS[k];
    if matches!(a.kind, Kind::Store | Kind::Web) { return unsafe { open(a.dl) }; }
    if matches!(STATE[k].load(Relaxed), 1 | 2) { return; }
    if INST.load(Relaxed) >> k & 1 == 1 {
        let p = FOUND.lock().unwrap().iter().find(|(i, _)| *i == k).map(|(_, p)| p.clone());
        if let Some(p) = p { unsafe { launch(&p) } }
    } else { std::thread::spawn(move || job(k)); }
}
fn label(k: usize) -> &'static str {
    match STATE[k].load(Relaxed) { 1 => "DOWNLOADING…", 2 => "INSTALLING…", 3 => "RETRY", _ =>
        if INST.load(Relaxed) >> k & 1 == 1 { "LAUNCH" } else { match APPS[k].kind { Kind::Store => "GET", Kind::Web => "OPEN", _ => "INSTALL" } } }
}

// ---------- Data / layout ----------
fn groups(s: &St) -> Vec<(&'static str, Vec<usize>)> {
    let f: Vec<usize> = (0..APPS.len()).filter(|&i| s.query.is_empty() || format!("{} {}", APPS[i].name, APPS[i].desc).to_lowercase().contains(&s.query)).collect();
    let mut g = vec![("Pinned", f.iter().copied().filter(|i| s.pins.contains(i)).collect::<Vec<_>>())];
    for (c, n) in CATS.iter().enumerate() { g.push((*n, f.iter().copied().filter(|&i| APPS[i].cat == c && !s.pins.contains(&i)).collect())); }
    g.retain(|(_, v)| !v.is_empty()); g
}
fn layout(s: &St, cw: i32) -> (Vec<E>, i32) {
    let (m, step) = (sc(20), sc(148) + sc(16)); let nc = cols(cw); let iw = (cw - 2 * m + sc(16)) / nc;
    let (mut y, mut v) = (sc(12), vec![]);
    for (t, ids) in groups(s) {
        v.push(E::H(t, y)); y += sc(54);
        for (n, &k) in ids.iter().enumerate() { v.push(E::I(k, m + (n as i32 % nc) * iw, y + (n as i32 / nc) * step)); }
        y += ((ids.len() as i32 + nc - 1) / nc) * step + sc(14);
    }
    v.push(E::Footer(y));
    (v, y + sc(130))
}
fn pins_path() -> PathBuf { env("APPDATA").join("CorexSuite").join("pins.txt") }
fn save_pins(p: &[usize]) { let path = pins_path(); let _ = std::fs::create_dir_all(path.parent().unwrap()); let _ = std::fs::write(path, p.iter().map(|&i| APPS[i].name).collect::<Vec<_>>().join("\n")); }
fn load_pins() -> Vec<usize> { std::fs::read_to_string(pins_path()).map(|t| t.lines().filter_map(|l| APPS.iter().position(|a| a.name == l)).collect()).unwrap_or_default() }
fn geo(cw: i32) -> (RECT, RECT, [RECT; 3]) {
    let (tb, bw) = (top(), sc(46));
    let btn = [r(cw - 3 * bw, 0, cw - 2 * bw, tb), r(cw - 2 * bw, 0, cw - bw, tb), r(cw - bw, 0, cw, tb)];
    let w = sc(440).min(cw - sc(270) - 3 * bw - sc(16)).max(sc(120));
    let l = ((cw - w) / 2).max(sc(270));
    let bx = r(l, sc(9), l + w, sc(9) + sc(30));
    (bx, r(bx.left + sc(32), bx.top + sc(6), bx.right - sc(10), bx.bottom - sc(5)), btn)
}

// ---------- Drawing ----------
unsafe fn fill(h: HDC, rc: &RECT, c: u32) { let b = CreateSolidBrush(c); FillRect(h, rc, b); DeleteObject(b); }
unsafe fn frame(h: HDC, rc: &RECT, c: u32) { let b = CreateSolidBrush(c); FrameRect(h, rc, b); DeleteObject(b); }
unsafe fn rrect(h: HDC, rc: &RECT, fc: u32, lc: u32, rad: i32) {
    let (p, b) = (CreatePen(PS_SOLID, 1, lc), CreateSolidBrush(fc)); let (op, ob) = (SelectObject(h, p), SelectObject(h, b));
    RoundRect(h, rc.left, rc.top, rc.right, rc.bottom, rad, rad); SelectObject(h, ob); SelectObject(h, op); DeleteObject(p); DeleteObject(b);
}
unsafe fn vgrad(h: HDC, rc: &RECT, c1: u32, c2: u32) {
    let tv = |x: i32, y: i32, c: u32| TRIVERTEX { x, y, Red: ((c & 255) << 8) as u16, Green: (((c >> 8) & 255) << 8) as u16, Blue: (((c >> 16) & 255) << 8) as u16, Alpha: 0 };
    let v = [tv(rc.left, rc.top, c1), tv(rc.right, rc.bottom, c2)]; let gr = GRADIENT_RECT { UpperLeft: 0, LowerRight: 1 };
    GradientFill(h, v.as_ptr(), 2, &gr as *const _ as *const c_void, 1, GRADIENT_FILL_RECT_V);
}
unsafe fn round(hw: HWND) {
    if !USE_RGN.load(Relaxed) { return; }
    if IsZoomed(hw) != 0 { SetWindowRgn(hw, null_mut(), 1); return; }
    let mut rc: RECT = std::mem::zeroed(); GetWindowRect(hw, &mut rc);
    SetWindowRgn(hw, CreateRoundRectRgn(0, 0, rc.right - rc.left + 1, rc.bottom - rc.top + 1, sc(18), sc(18)), 1);
}
unsafe fn line(h: HDC, c: u32, x1: i32, y1: i32, x2: i32, y2: i32) { let p = CreatePen(PS_SOLID, 1, c); let o = SelectObject(h, p); MoveToEx(h, x1, y1, null_mut()); LineTo(h, x2, y2); SelectObject(h, o); DeleteObject(p); }
unsafe fn txt(h: HDC, t: &str, mut rc: RECT, font: isize, c: u32, f: u32) {
    SelectObject(h, font as HGDIOBJ); SetTextColor(h, c);
    let v: Vec<u16> = t.encode_utf16().collect(); DrawTextW(h, v.as_ptr(), v.len() as i32, &mut rc, f | DT_NOPREFIX);
}
unsafe fn measure(h: HDC, t: &str, wd: i32, font: isize) -> i32 {
    let mut rc = r(0, 0, wd, 0); SelectObject(h, font as HGDIOBJ);
    let v: Vec<u16> = t.encode_utf16().collect(); DrawTextW(h, v.as_ptr(), v.len() as i32, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX); rc.bottom
}
const CV: u32 = DT_SINGLELINE | DT_VCENTER;

// Box-filter downscale (premultiplied data, so averaging is correct); the result is cached per size.
fn scale_icon(src: &[u8], dw: i32) -> Vec<u8> {
    let sw = 128i32; let mut out = vec![0u8; (dw * dw * 4) as usize]; let r = sw as f32 / dw as f32;
    for y in 0..dw { for x in 0..dw {
        let (fx0, fy0) = (x as f32 * r, y as f32 * r); let (fx1, fy1) = (fx0 + r.max(1.0), fy0 + r.max(1.0));
        let (x0, x1, y0, y1) = (fx0 as i32, (fx1.ceil() as i32).min(sw), fy0 as i32, (fy1.ceil() as i32).min(sw));
        let (mut acc, mut n) = ([0u32; 4], 0u32);
        for sy in y0..y1 { for sx in x0..x1 { let o = ((sy * sw + sx) * 4) as usize; for c in 0..4 { acc[c] += src[o + c] as u32; } n += 1; } }
        let (n, o) = (n.max(1), ((y * dw + x) * 4) as usize);
        for c in 0..4 { out[o + c] = (acc[c] / n) as u8; }
    } }
    out
}
unsafe fn icon_bmp(dc: HDC, id: usize, px: i32) -> isize {
    if let Some(b) = ICACHE.with(|c| c.borrow().get(&(id, px)).copied()) { return b; }
    let src: &[u8] = if id == 99 { SUITE_ICON } else if id < ICONS.len() { ICONS[id] } else { &[] };
    if src.len() != 128 * 128 * 4 || px < 4 { return 0; }
    let data = scale_icon(src, px);
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = px; bmi.bmiHeader.biHeight = -px; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32;
    let mut bits: *mut c_void = null_mut();
    let bmp = CreateDIBSection(dc, &bmi, 0, &mut bits, null_mut(), 0);
    if bmp.is_null() || bits.is_null() { return 0; }
    std::ptr::copy_nonoverlapping(data.as_ptr(), bits as *mut u8, data.len());
    ICACHE.with(|c| c.borrow_mut().insert((id, px), bmp as isize)); bmp as isize
}
unsafe fn clear_icons() { ICACHE.with(|c| { for (_, b) in c.borrow_mut().drain() { DeleteObject(b as HGDIOBJ); } }); }
unsafe fn draw_icon(h: HDC, id: usize, x: i32, y: i32, px: i32) -> bool {
    let bmp = icon_bmp(h, id, px); if bmp == 0 { return false; }
    let m = CreateCompatibleDC(h); let old = SelectObject(m, bmp as HGDIOBJ);
    AlphaBlend(h, x, y, px, px, m, 0, 0, px, px, BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: 1 });
    SelectObject(m, old); DeleteDC(m); true
}
// Darkens an area (alpha 0-255) behind a dialog.
unsafe fn dim(h: HDC, rc: &RECT, alpha: u8) {
    let m = CreateCompatibleDC(h); let b = CreateCompatibleBitmap(h, 1, 1); let o = SelectObject(m, b);
    fill(m, &r(0, 0, 1, 1), rgb(8, 6, 6));
    AlphaBlend(h, rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top, m, 0, 0, 1, 1, BLENDFUNCTION { BlendOp: 0, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: 0 });
    SelectObject(m, o); DeleteObject(b); DeleteDC(m);
}
fn menu_items(k: usize) -> Vec<(u8, &'static str)> {
    let a = &APPS[k]; let mut v = vec![(2u8, "Source code"), (3, "Corex Institut website"), (1, "Copy download link")];
    if !a.more.is_empty() { v.push((4, "More info")); }
    if !matches!(a.kind, Kind::Store | Kind::Web) { v.push((6, "Set location…")); }
    if install_dir(a).exists() { v.push((5, "Uninstall")); }
    v
}
// (title, body, main button, has a Cancel button, dangerous action)
fn dlg_text(d: Dlg) -> (String, String, &'static str, bool, bool) {
    match d {
        Dlg::Install(k) => { let a = &APPS[k];
            let how = if a.kind == Kind::Setup { "The installer will be downloaded and then launched. You finish the setup yourself." } else { "The app will be downloaded, installed in AppData and added to the Start menu." };
            (format!("Install {}?", a.name), format!("{}\n\nVersion {}", how, a.ver), "INSTALL", true, false) }
        Dlg::Uninstall(k) => (format!("Uninstall {}?", APPS[k].name), "This removes the files Corex Suite installed for this app, and its Start menu shortcut.".into(), "UNINSTALL", true, true),
        Dlg::Info(k) => (APPS[k].name.to_string(), APPS[k].more.to_string(), "CLOSE", false, false),
        Dlg::License => ("License".into(), LICENSE_TEXT.into(), "CLOSE", false, false),
    }
}
unsafe fn draw(h: HDC, cw: i32, ch: i32, zoomed: bool) {
    let (ents, pins, hover, scroll, f) = ST.with(|s| { let s = s.borrow(); (layout(&s, cw).0, s.pins.clone(), s.hover, s.scroll, s.fonts) });
    let mut hits: Vec<(RECT, Act)> = vec![];
    let (menu, dlg) = ST.with(|s| { let s = s.borrow(); (s.menu, s.dlg) });
    let bgd = BGC.with(|c| c.get().0);
    if bgd != 0 { BitBlt(h, 0, 0, cw, ch, bgd as HDC, 0, 0, SRCCOPY); } else { fill(h, &r(0, 0, cw, ch), BG); }
    SetBkMode(h, TRANSPARENT as i32);
    let (bx, _, btn) = geo(cw);
    for (i, a) in [Act::Min, Act::Max, Act::Close].into_iter().enumerate() { hits.push((btn[i], a)); }
    let (m, ih, cwid, gap) = (sc(20), sc(148), sc(310), sc(16));
    let nc = cols(cw); let iw = (cw - 2 * m + gap) / nc; let bw = iw - gap;
    let pal = [rgb(222, 108, 52), rgb(196, 72, 92), rgb(208, 144, 48), rgb(150, 86, 164), rgb(62, 148, 134), rgb(100, 124, 206)];
    if ents.len() <= 1 { txt(h, "No apps found.", r(m, top() + sc(20), cw, top() + sc(50)), f[0], MUTE, DT_SINGLELINE); }
    for e in &ents {
        match *e {
            E::Footer(y) => {
                let y = top() + y - scroll; if y + sc(130) < top() || y > ch { continue; }
                fill(h, &r(m, y + sc(10), cw - m, y + sc(11)), LINE);
                let lr = r(cw / 2 - sc(110), y + sc(34), cw / 2 + sc(110), y + sc(66));
                txt(h, "LICENSE", lr, f[2], if hover == Some(Act::License) { rgb(255, 196, 125) } else { ACCENT }, CV | DT_CENTER);
                txt(h, FOOTER_TEXT, r(m, y + sc(70), cw - m, y + sc(94)), f[1], MUTE, CV | DT_CENTER);
                hits.push((lr, Act::License));
            }
            E::H(t, y) => {
                let y = top() + y - scroll; if y + sc(44) < top() || y > ch { continue; }
                fill(h, &r(m, y + sc(5), m + sc(4), y + sc(23)), ACCENT);
                txt(h, t, r(m + sc(14), y, m + sc(300), y + sc(28)), f[2], TEXT, CV);
                fill(h, &r(m, y + sc(36), cw - m, y + sc(37)), LINE);
            }
            E::I(k, x, y) => {
                let y = top() + y - scroll; if y + ih < top() || y > ch { continue; }
                let (a, pin) = (&APPS[k], pins.contains(&k));
                rrect(h, &r(x, y, x + bw, y + ih), ITEM, LINE, sc(16));
                let c = r(x + sc(10), y + sc(10), x + cwid, y + ih - sc(10));
                rrect(h, &c, CARD, if pin { ACCENT } else { rgb(70, 58, 52) }, sc(12));
                fill(h, &r(c.left + 1, c.top + sc(28), c.right - 1, c.top + sc(29)), LINE);
                txt(h, &format!("V{}", a.ver), r(c.left + sc(14), c.top, c.left + sc(150), c.top + sc(28)), f[3], MUTE, CV);
                let gh = r(c.right - sc(110), c.top, c.right - sc(12), c.top + sc(28));
                txt(h, "GITHUB ↗", gh, f[5], if hover == Some(Act::Gh(k)) { ACCENT } else { MUTE }, CV | DT_RIGHT);
                hits.push((gh, Act::Gh(k)));
                let (ix, iy, isz) = (c.left + sc(14), c.top + sc(38), sc(40));
                if !draw_icon(h, k, ix, iy, isz) {
                    rrect(h, &r(ix, iy, ix + isz, iy + isz), pal[k % 6], pal[k % 6], sc(12));
                    txt(h, &a.name[..1].to_uppercase(), r(ix, iy, ix + isz, iy + isz), f[4], rgb(255, 255, 255), CV | DT_CENTER);
                }
                txt(h, a.name, r(c.left + sc(64), c.top + sc(36), c.right - sc(10), c.top + sc(58)), f[2], TEXT, CV | DT_END_ELLIPSIS);
                txt(h, a.plat, r(c.left + sc(64), c.top + sc(59), c.right - sc(10), c.top + sc(77)), f[1], MUTE, CV | DT_END_ELLIPSIS);
                let (by, bh) = (c.bottom - sc(40), sc(28));
                let mo = r(c.right - sc(12) - sc(34), by, c.right - sc(12), by + bh);
                let pn = r(mo.left - sc(6) - sc(34), by, mo.left - sc(6), by + bh);
                let dl = r(c.left + sc(12), by, pn.left - sc(6), by + bh);
                let busy = matches!(STATE[k].load(Relaxed), 1 | 2);
                let dc = if busy { rgb(160, 120, 80) } else if hover == Some(Act::Dl(k)) { rgb(255, 196, 125) } else { ACCENT };
                rrect(h, &dl, dc, dc, sc(8));
                txt(h, label(k), dl, f[3], rgb(30, 18, 8), CV | DT_CENTER);
                for (b, act, lb, on) in [(pn, Act::Pin(k), if pin { "★" } else { "☆" }, pin), (mo, Act::More(k), "···", false)] {
                    rrect(h, &b, rgb(38, 32, 32), if on { ACCENT } else if hover == Some(act) { rgb(130, 110, 98) } else { LINE }, sc(8));
                    txt(h, lb, b, f[5], if on { ACCENT } else { TEXT }, CV | DT_CENTER);
                    hits.push((b, act));
                }
                hits.push((dl, Act::Dl(k)));
                let (dx, dw) = (x + cwid + sc(28), bw - cwid - sc(52));
                let hp = measure(h, a.desc, dw, f[0]).min(ih - sc(30)); let dy = y + (ih - hp) / 2;
                txt(h, a.desc, r(dx, dy, dx + dw, dy + hp), f[0], rgb(222, 212, 204), DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
            }
        }
    }
    // custom title bar
    vgrad(h, &r(0, 0, cw, top()), rgb(40, 27, 21), rgb(26, 20, 18)); fill(h, &r(0, top() - 1, cw, top()), LINE);
    if !draw_icon(h, 99, sc(14), sc(12), sc(24)) { rrect(h, &r(sc(16), sc(17), sc(30), sc(31)), ACCENT, ACCENT, sc(5)); }
    txt(h, "COREX", r(sc(46), 0, sc(118), top()), f[2], TEXT, CV);
    txt(h, "APP SUITE", r(sc(124), 0, sc(260), top()), f[3], MUTE, CV);
    rrect(h, &bx, PANEL, LINE, sc(10));
    let (mx, my) = (bx.left + sc(11), bx.top + sc(8));
    let p = CreatePen(PS_SOLID, 1, MUTE); let o1 = SelectObject(h, p); let o2 = SelectObject(h, GetStockObject(NULL_BRUSH));
    Ellipse(h, mx, my, mx + sc(10), my + sc(10)); MoveToEx(h, mx + sc(9), my + sc(9), null_mut()); LineTo(h, mx + sc(14), my + sc(14));
    SelectObject(h, o2); SelectObject(h, o1); DeleteObject(p);
    let z = ZOOM.with(|c| c.get());
    if z != 100 { txt(h, &format!("{}%", z), r(btn[0].left - sc(70), 0, btn[0].left - sc(8), top()), f[3], MUTE, CV | DT_RIGHT); }
    for (i, b) in btn.iter().enumerate() {
        if hover == Some([Act::Min, Act::Max, Act::Close][i]) { fill(h, b, if i == 2 { rgb(196, 43, 28) } else { rgb(60, 46, 40) }); }
        let (cx, cy, d, c) = ((b.left + b.right) / 2, (b.top + b.bottom) / 2, sc(5), TEXT);
        match i {
            0 => line(h, c, cx - d, cy, cx + d + 1, cy),
            1 => if zoomed { frame(h, &r(cx - d + sc(2), cy - d, cx + d + 1, cy + d - sc(1)), c); frame(h, &r(cx - d, cy - d + sc(2), cx + d - sc(1), cy + d + 1), c); }
                 else { frame(h, &r(cx - d, cy - d, cx + d + 1, cy + d + 1), c); },
            _ => { line(h, c, cx - d, cy - d, cx + d + 1, cy + d + 1); line(h, c, cx + d, cy - d, cx - d - 1, cy + d + 1); }
        }
    }
    // popups in the app's own style (menu + dialogs), drawn on top of everything
    let mut over: Vec<(RECT, Act)> = vec![];
    if let Some((mk, anchor)) = menu {
        let items = menu_items(mk);
        let (mw, row, pad) = (sc(250), sc(32), sc(6)); let mh = items.len() as i32 * row + 2 * pad;
        let mx = anchor.left.min(cw - sc(12) - mw).max(sc(8));
        let my = if anchor.bottom + sc(6) + mh > ch - sc(8) { anchor.top - sc(6) - mh } else { anchor.bottom + sc(6) };
        rrect(h, &r(mx, my, mx + mw, my + mh), rgb(33, 28, 28), rgb(88, 72, 62), sc(12));
        for (n, (id, lb)) in items.iter().enumerate() {
            let ir = r(mx + pad, my + pad + n as i32 * row, mx + mw - pad, my + pad + (n as i32 + 1) * row);
            let act = Act::MenuItem(*id);
            if hover == Some(act) { rrect(h, &ir, rgb(62, 49, 42), rgb(62, 49, 42), sc(8)); }
            txt(h, lb, r(ir.left + sc(12), ir.top, ir.right - sc(8), ir.bottom), f[0], if *id == 5 { rgb(255, 128, 112) } else { TEXT }, CV);
            over.push((ir, act));
        }
        over.push((r(mx, my, mx + mw, my + mh), Act::Panel));
        over.push((r(0, top(), cw, ch), Act::Scrim));
    }
    if let Some(d) = dlg {
        dim(h, &r(0, top(), cw, ch), 160);
        let (title, body, ok, confirm, danger) = dlg_text(d);
        let dw = (if d == Dlg::License { sc(680) } else { sc(540) }).min(cw - sc(40));
        let inner = dw - sc(56);
        let bh = measure(h, &body, inner, f[0]).min((ch - top() - sc(230)).max(sc(60)));
        let dh = sc(24) + sc(30) + sc(16) + bh + sc(26) + sc(36) + sc(24);
        let dx = (cw - dw) / 2; let dy = top() + ((ch - top() - dh) / 2).max(sc(12));
        rrect(h, &r(dx, dy, dx + dw, dy + dh), rgb(28, 23, 23), rgb(96, 78, 66), sc(16));
        fill(h, &r(dx + sc(28), dy + sc(30), dx + sc(32), dy + sc(48)), ACCENT);
        txt(h, &title, r(dx + sc(42), dy + sc(24), dx + dw - sc(28), dy + sc(54)), f[2], TEXT, CV | DT_END_ELLIPSIS);
        txt(h, &body, r(dx + sc(28), dy + sc(70), dx + dw - sc(28), dy + sc(70) + bh), f[0], rgb(222, 212, 204), DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
        let by = dy + dh - sc(24) - sc(36);
        let okr = r(dx + dw - sc(28) - sc(130), by, dx + dw - sc(28), by + sc(36));
        let hov = hover == Some(Act::DlgOk);
        let okc = if danger { if hov { rgb(255, 150, 134) } else { rgb(240, 110, 96) } } else if hov { rgb(255, 196, 125) } else { ACCENT };
        rrect(h, &okr, okc, okc, sc(9)); txt(h, ok, okr, f[3], rgb(30, 18, 8), CV | DT_CENTER);
        over.push((okr, Act::DlgOk));
        if confirm {
            let cr = r(okr.left - sc(10) - sc(120), by, okr.left - sc(10), by + sc(36));
            rrect(h, &cr, rgb(38, 32, 32), if hover == Some(Act::DlgCancel) { rgb(140, 118, 104) } else { LINE }, sc(9));
            txt(h, "CANCEL", cr, f[3], TEXT, CV | DT_CENTER); over.push((cr, Act::DlgCancel));
        }
        over.push((r(dx, dy, dx + dw, dy + dh), Act::Panel));
        over.push((r(0, top(), cw, ch), Act::Scrim));
    }
    if !over.is_empty() { over.extend(hits); hits = over; }
    if !zoomed { frame(h, &r(0, 0, cw, ch), rgb(74, 60, 52)); }
    ST.with(|s| s.borrow_mut().hits = hits);
}
unsafe fn paint(hw: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed(); let dc = BeginPaint(hw, &mut ps);
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (cw, ch) = (cr.right.max(1), cr.bottom.max(1));
    let (mut mem, mut bmp, bw, bh) = BB.with(|b| b.get());
    if mem == 0 || bw != cw || bh != ch { // reusable back buffer: only recreated when the window is resized
        if mem != 0 { DeleteDC(mem as HDC); DeleteObject(bmp as HGDIOBJ); }
        let d = CreateCompatibleDC(dc); let b = CreateCompatibleBitmap(dc, cw, ch); SelectObject(d, b);
        mem = d as isize; bmp = b as isize; BB.with(|x| x.set((mem, bmp, cw, ch)));
        let (od, ob) = BGC.with(|c| c.get());
        if od != 0 { DeleteDC(od as HDC); DeleteObject(ob as HGDIOBJ); }
        let (bd, bb) = (CreateCompatibleDC(dc), CreateCompatibleBitmap(dc, cw, ch)); SelectObject(bd, bb);
        fill(bd, &r(0, 0, cw, ch), BG); vgrad(bd, &r(0, 0, cw, (ch * 3 / 4).max(320)), GLOW, BG);
        BGC.with(|c| c.set((bd as isize, bb as isize)));
        ps.rcPaint = r(0, 0, cw, ch);
    }
    let m = mem as HDC; let rc = ps.rcPaint;
    SelectClipRgn(m, null_mut()); IntersectClipRect(m, rc.left, rc.top, rc.right, rc.bottom);
    draw(m, cw, ch, IsZoomed(hw) != 0);
    BitBlt(dc, rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top, m, rc.left, rc.top, SRCCOPY);
    EndPaint(hw, &ps);
}
unsafe fn clamp_scroll(hw: HWND) -> i32 {
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    ST.with(|s| { let mut s = s.borrow_mut(); let total = layout(&s, cr.right).1;
        let n = s.scroll.clamp(0, (total - (cr.bottom - top())).max(0)); s.scroll = n; n })
}
unsafe fn relayout(hw: HWND) {
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (_, ed, _) = geo(cr.right);
    let e = ST.with(|s| s.borrow().edit);
    if e != 0 { MoveWindow(e as HWND, ed.left, ed.top, ed.right - ed.left, ed.bottom - ed.top, 1); }
    clamp_scroll(hw);
    InvalidateRect(hw, null(), 0);
}
unsafe fn make_fonts() -> [isize; 6] {
    let font = |sz: i32, wt: i32, face: &str| CreateFontW(-sc(sz), 0, 0, 0, wt, 0, 0, 0, 1, 0, 0, 5, 0, wz(face).as_ptr()) as isize;
    [font(14, 400, "Segoe UI"), font(12, 400, "Segoe UI"), font(17, 700, "Segoe UI"), font(11, 400, "Consolas"), font(20, 700, "Segoe UI"), font(12, 400, "Segoe UI Symbol")]
}
unsafe fn zoom(hw: HWND, z: i32) {
    let z = z.clamp(60, 200); let old = ZOOM.with(|c| c.get()); if z == old { return; }
    ZOOM.with(|c| c.set(z)); SC.with(|c| c.set(BASE.with(|b| b.get()) * z / 100));
    let nf = make_fonts();
    let (of, e) = ST.with(|s| { let mut s = s.borrow_mut(); s.scroll = s.scroll * z / old; s.menu = None; let o = s.fonts; s.fonts = nf; (o, s.edit) });
    SendMessageW(e as HWND, WM_SETFONT, nf[0] as usize, 1);
    for f in of { DeleteObject(f as HGDIOBJ); }
    clear_icons();
    let zp = zoom_path(); let _ = std::fs::create_dir_all(zp.parent().unwrap()); let _ = std::fs::write(zp, z.to_string());
    round(hw); relayout(hw);
}
unsafe fn zoom_by(hw: HWND, d: i32) { zoom(hw, ZOOM.with(|c| c.get()) + d) }
unsafe fn inval_act(hw: HWND, a: Option<Act>) {
    let Some(a) = a else { return };
    if let Some(b) = ST.with(|s| s.borrow().hits.iter().find(|(_, x)| *x == a).map(|(b, _)| *b)) { InvalidateRect(hw, &b, 0); }
}
// Ctrl+Backspace / Ctrl+Delete: clear the search box · Ctrl+A: select all · Ctrl +/-/0: zoom
unsafe extern "system" fn edit_proc(hw: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ctrl = GetKeyState(0x11) < 0;
    match m {
        WM_KEYDOWN if ctrl => match wp as u32 {
            0x2E | 0x08 => { SetWindowTextW(hw, wz("").as_ptr()); return 0; }
            0x41 => { SendMessageW(hw, 0xB1, 0, -1); return 0; }
            0xBB | 0x6B => { zoom_by(GetParent(hw), 10); return 0; }
            0xBD | 0x6D => { zoom_by(GetParent(hw), -10); return 0; }
            0x30 | 0x60 => { zoom(GetParent(hw), 100); return 0; }
            _ => {}
        },
        WM_CHAR if ctrl && matches!(wp, 0x7f | 0x01) => return 0,
        _ => {}
    }
    CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(ORIG_EDIT.load(Relaxed)), hw, m, wp, lp)
}

// ---------- Actions ----------
fn hit_at(x: i32, y: i32) -> Option<Act> {
    ST.with(|s| s.borrow().hits.iter().find(|(b, a)| x >= b.left && x < b.right && y >= b.top && y < b.bottom
        && (y >= top() || matches!(a, Act::Min | Act::Max | Act::Close))).map(|(_, a)| *a))
}
unsafe fn launch(p: &Path) {
    let (o, f) = (wz("open"), wz(&p.to_string_lossy()));
    let d = p.parent().map(|d| wz(&d.to_string_lossy()));
    let dp = match &d { Some(v) if p.extension().map_or(false, |e| e.eq_ignore_ascii_case("exe")) => v.as_ptr(), _ => null() };
    ShellExecuteW(null_mut(), o.as_ptr(), f.as_ptr(), null(), dp, SW_SHOWNORMAL);
}
unsafe fn open(u: &str) { let (o, f) = (wz("open"), wz(u)); ShellExecuteW(null_mut(), o.as_ptr(), f.as_ptr(), null(), null(), SW_SHOWNORMAL); }
unsafe fn copy(hw: HWND, t: &str) {
    let v = wz(t);
    if OpenClipboard(hw) != 0 {
        EmptyClipboard();
        let g = GlobalAlloc(GMEM_MOVEABLE, v.len() * 2);
        if !g.is_null() { std::ptr::copy_nonoverlapping(v.as_ptr(), GlobalLock(g) as *mut u16, v.len()); GlobalUnlock(g); SetClipboardData(13, g as HANDLE); }
        CloseClipboard();
    }
}
unsafe fn set_edit_visible(v: bool) { let e = ST.with(|s| s.borrow().edit); if e != 0 { ShowWindow(e as HWND, if v { SW_SHOW } else { SW_HIDE }); } }
unsafe fn open_dlg(hw: HWND, d: Dlg) {
    ST.with(|s| { let mut s = s.borrow_mut(); s.dlg = Some(d); s.menu = None; s.hover = None; });
    set_edit_visible(false); SetFocus(hw); InvalidateRect(hw, null(), 0);
}
unsafe fn close_overlay(hw: HWND) {
    ST.with(|s| { let mut s = s.borrow_mut(); s.dlg = None; s.menu = None; s.hover = None; });
    set_edit_visible(true); InvalidateRect(hw, null(), 0);
}
unsafe fn click(hw: HWND, act: Act) {
    match act {
        Act::Min => { ShowWindow(hw, SW_MINIMIZE); }
        Act::Max => { ShowWindow(hw, if IsZoomed(hw) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); }
        Act::Close => { SendMessageW(hw, WM_CLOSE, 0, 0); }
        Act::Gh(k) => open(APPS[k].gh),
        Act::Dl(k) => {
            let a = &APPS[k];
            if matches!(STATE[k].load(Relaxed), 1 | 2) { return; }
            if matches!(a.kind, Kind::Setup | Kind::Zip | Kind::Exe) && INST.load(Relaxed) >> k & 1 == 0 { open_dlg(hw, Dlg::Install(k)); return; }
            action(k); InvalidateRect(hw, null(), 0);
        }
        Act::Pin(k) => { ST.with(|s| { let mut s = s.borrow_mut();
            if let Some(p) = s.pins.iter().position(|&i| i == k) { s.pins.remove(p); } else { s.pins.push(k); }
            save_pins(&s.pins); }); relayout(hw); }
        Act::More(k) => {
            let Some(b) = ST.with(|s| s.borrow().hits.iter().find(|(_, a)| *a == Act::More(k)).map(|(b, _)| *b)) else { return };
            ST.with(|s| { let mut s = s.borrow_mut(); s.menu = Some((k, b)); s.hover = None; });
            InvalidateRect(hw, null(), 0);
        }
        Act::MenuItem(id) => {
            let Some((k, _)) = ST.with(|s| s.borrow().menu) else { return };
            let a = &APPS[k];
            ST.with(|s| s.borrow_mut().menu = None); InvalidateRect(hw, null(), 0);
            match id {
                1 => copy(hw, a.dl), 2 => open(a.gh), 3 => open(SITE),
                4 => open_dlg(hw, Dlg::Info(k)), 5 => open_dlg(hw, Dlg::Uninstall(k)),
                6 => { if let Some(p) = pick_exe(hw) { save_manual(a.name, p); rescan(); } }
                _ => {}
            }
        }
        Act::License => open_dlg(hw, Dlg::License),
        Act::Panel => {}
        Act::Scrim => { if ST.with(|s| s.borrow().dlg.is_none()) { close_overlay(hw); } }
        Act::DlgCancel => close_overlay(hw),
        Act::DlgOk => {
            let d = ST.with(|s| s.borrow().dlg); close_overlay(hw);
            match d {
                Some(Dlg::Install(k)) => action(k),
                Some(Dlg::Uninstall(k)) => { let a = &APPS[k]; let _ = std::fs::remove_dir_all(install_dir(a)); let _ = std::fs::remove_file(lnk_path(a)); refresh(); }
                _ => {}
            }
        }
    }
}
unsafe fn clear_hover(hw: HWND) { let o = ST.with(|s| s.borrow_mut().hover.take()); inval_act(hw, o); }
unsafe fn edit_text(e: isize) -> String { let mut b = [0u16; 256]; let n = GetWindowTextW(e as HWND, b.as_mut_ptr(), 256).max(0) as usize; String::from_utf16_lossy(&b[..n]) }

unsafe extern "system" fn wndproc(hw: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (lx, ly) = ((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32);
    match m {
        WM_DESTROY => { PostQuitMessage(0); 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint(hw); 0 }
        WM_SIZE => { ST.with(|s| s.borrow_mut().menu = None); round(hw); relayout(hw); 0 }
        WM_ACTIVATEAPP => { if wp != 0 { rescan(); } 0 }
        WM_KEYDOWN if GetKeyState(0x11) < 0 => {
            match wp as u32 { 0xBB | 0x6B => zoom_by(hw, 10), 0xBD | 0x6D => zoom_by(hw, -10), 0x30 | 0x60 => zoom(hw, 100), 0x46 => { SetFocus(ST.with(|s| s.borrow().edit) as HWND); } _ => {} }
            0
        }
        WM_KEYDOWN if wp == 0x1B || wp == 0x0D => { // Esc closes a popup, Enter confirms a dialog
            let (menu, dlg) = ST.with(|s| { let s = s.borrow(); (s.menu.is_some(), s.dlg) });
            if wp == 0x0D && dlg.is_some() { click(hw, Act::DlgOk); } else if menu || dlg.is_some() { close_overlay(hw); }
            0
        }
        WM_APP => { InvalidateRect(hw, null(), 0); 0 }
        WM_GETMINMAXINFO => { (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: sc(900), y: sc(520) }; 0 }
        WM_NCCALCSIZE if wp != 0 => {
            if IsZoomed(hw) != 0 {
                let rc = &mut (*(lp as *mut NCCALCSIZE_PARAMS)).rgrc[0];
                let pad = GetSystemMetrics(SM_CXPADDEDBORDER);
                let (fx, fy) = (GetSystemMetrics(SM_CXSIZEFRAME) + pad, GetSystemMetrics(SM_CYSIZEFRAME) + pad);
                rc.left += fx; rc.top += fy; rc.right -= fx; rc.bottom -= fy;
            }
            0
        }
        WM_NCHITTEST => {
            let mut p = POINT { x: lx, y: ly }; ScreenToClient(hw, &mut p);
            let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
            let b = if IsZoomed(hw) != 0 { 0 } else { sc(6) };
            let (l, rt, t, bt) = (p.x < b, p.x >= cr.right - b, p.y < b, p.y >= cr.bottom - b);
            let v = if t && l { HTTOPLEFT } else if t && rt { HTTOPRIGHT } else if bt && l { HTBOTTOMLEFT } else if bt && rt { HTBOTTOMRIGHT }
                else if l { HTLEFT } else if rt { HTRIGHT } else if t { HTTOP } else if bt { HTBOTTOM }
                else if p.y < top() {
                    let (bx, _, _) = geo(cr.right);
                    if hit_at(p.x, p.y).is_some() || (p.x >= bx.left && p.x < bx.right && p.y >= bx.top && p.y < bx.bottom) { HTCLIENT } else { HTCAPTION }
                } else { HTCLIENT };
            v as LRESULT
        }
        WM_NCMOUSEMOVE => { clear_hover(hw); DefWindowProcW(hw, m, wp, lp) }
        0x02A3 => { clear_hover(hw); 0 } // WM_MOUSELEAVE
        WM_MOUSEWHEEL => {
            if ST.with(|s| { let s = s.borrow(); s.menu.is_some() || s.dlg.is_some() }) { return 0; }
            let d = ((wp >> 16) & 0xffff) as i16 as i32;
            if wp & 0x0008 != 0 { zoom_by(hw, if d > 0 { 10 } else { -10 }); return 0; } // Ctrl + mouse wheel = zoom
            let before = ST.with(|s| s.borrow().scroll);
            ST.with(|s| s.borrow_mut().scroll = before - d * sc(60) / 120);
            let after = clamp_scroll(hw);
            if after != before { // only repaint the content area (not the title bar or the search box)
                let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
                let area = r(0, top(), cr.right, cr.bottom);
                ST.with(|s| s.borrow_mut().hover = None);
                InvalidateRect(hw, &area, 0);
            }
            0
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
            let a = hit_at(lx, ly);
            let old = ST.with(|s| { let mut s = s.borrow_mut(); let o = s.hover; if o != a { s.hover = a; Some(o) } else { None } });
            if let Some(o) = old { inval_act(hw, o); inval_act(hw, a); }
            0
        }
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT && ST.with(|s| matches!(s.borrow().hover, Some(a) if a != Act::Scrim && a != Act::Panel)) => { SetCursor(LoadCursorW(null_mut(), IDC_HAND)); 1 }
        WM_LBUTTONDOWN => { SetFocus(hw); if let Some(a) = hit_at(lx, ly) { click(hw, a); } 0 }
        WM_COMMAND if (wp & 0xffff) == 100 => {
            let (e, ph) = ST.with(|s| { let s = s.borrow(); (s.edit, s.ph) });
            match (wp >> 16) & 0xffff {
                0x0300 if !ph => { let t = edit_text(e).to_lowercase(); ST.with(|s| { let mut s = s.borrow_mut(); s.query = t; s.scroll = 0; }); relayout(hw); }
                0x0100 if ph => { ST.with(|s| s.borrow_mut().ph = false); SetWindowTextW(e as HWND, wz("").as_ptr()); }
                0x0200 if edit_text(e).is_empty() => { ST.with(|s| s.borrow_mut().ph = true); SetWindowTextW(e as HWND, wz(PLACEHOLDER).as_ptr()); }
                _ => {}
            }
            0
        }
        WM_CTLCOLOREDIT => { let (ph, br) = ST.with(|s| { let s = s.borrow(); (s.ph, s.brush) }); SetTextColor(wp as HDC, if ph { MUTE } else { TEXT }); SetBkColor(wp as HDC, PANEL); br }
        _ => DefWindowProcW(hw, m, wp, lp),
    }
}

fn main() { unsafe {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let sdc = GetDC(null_mut()); let dpi = GetDeviceCaps(sdc, 88); ReleaseDC(null_mut(), sdc);
    let base = dpi * 100 / 96; BASE.with(|b| b.set(base));
    let z = std::fs::read_to_string(zoom_path()).ok().and_then(|t| t.trim().parse::<i32>().ok()).unwrap_or(100).clamp(60, 200);
    ZOOM.with(|c| c.set(z)); SC.with(|c| c.set(base * z / 100));
    ST.with(|s| { let mut s = s.borrow_mut();
        s.pins = load_pins(); s.brush = CreateSolidBrush(PANEL) as isize; s.ph = true;
        s.fonts = make_fonts(); });
    load_manual();
    let hi = GetModuleHandleW(null());
    let cn = wz("CorexSuite");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(wndproc); wc.hInstance = hi; wc.lpszClassName = cn.as_ptr();
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    wc.hIcon = LoadIconW(hi, 1usize as *const u16);
    RegisterClassW(&wc);
    let hw = CreateWindowExW(0, cn.as_ptr(), wz("Corex Suite - Corex Institut app launcher").as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN,
        CW_USEDEFAULT, CW_USEDEFAULT, base * 15, base * 9, null_mut(), null_mut(), hi, null());
    HWND_G.store(hw as isize, Relaxed);
    for (kind, sm) in [(0usize, SM_CXSMICON), (1usize, SM_CXICON)] { // app icon (taskbar, Alt+Tab)
        let ico = LoadImageW(hi, 1usize as *const u16, IMAGE_ICON, GetSystemMetrics(sm), GetSystemMetrics(sm), LR_DEFAULTCOLOR);
        if !ico.is_null() { SendMessageW(hw, WM_SETICON, kind, ico as isize); }
    }
    let pref: i32 = 2; // DWMWCP_ROUND (Windows 11); otherwise fall back to a window region
    if DwmSetWindowAttribute(hw, 33, &pref as *const i32 as *const c_void, 4) != 0 { USE_RGN.store(true, Relaxed); }
    round(hw);
    let e = CreateWindowExW(0, wz("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, 0, 0, 10, 10, hw, 100usize as HMENU, hi, null());
    let f0 = ST.with(|s| s.borrow().fonts[0]);
    SendMessageW(e, WM_SETFONT, f0 as usize, 1);
    ST.with(|s| s.borrow_mut().edit = e as isize);
    SetWindowTextW(e, wz(PLACEHOLDER).as_ptr());
    ORIG_EDIT.store(SetWindowLongPtrW(e, GWLP_WNDPROC, edit_proc as usize as isize), Relaxed);
    rescan();
    SetWindowPos(hw, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
    relayout(hw);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
} }
