#![windows_subsystem = "windows"]
use std::{cell::{Cell, RefCell}, ffi::c_void, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU8, Ordering::Relaxed}};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*};
use windows_sys::Win32::System::{DataExchange::*, LibraryLoader::*, Memory::*};
use windows_sys::Win32::UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT};

// Lien du bouton « Obtenir » d'Ultra Booster : mets ici ta page du store Edge si tu en as une.
const EDGE_STORE: &str = "https://corexinstitut.netlify.app";
const SITE: &str = "https://corexinstitut.netlify.app";
const PLACEHOLDER: &str = "Rechercher des applications...";
const CATS: [&str; 3] = ["Outils", "Jeux", "IA"];

macro_rules! g { ($a:expr) => { concat!("https://github.com/glito-corex/", $a) }; }
/// Store = ouvre un lien (l'utilisateur télécharge lui-même) · Web = ouvre un site
/// Setup = télécharge puis lance l'installateur · Zip / Exe = installe dans AppData + menu Démarrer
#[derive(Clone, Copy, PartialEq)]
enum Kind { Store, Web, Setup, Zip, Exe }
struct App { name: &'static str, ver: &'static str, plat: &'static str, kind: Kind, cat: usize, gh: &'static str, dl: &'static str, desc: &'static str, more: &'static str }
const fn app(name: &'static str, ver: &'static str, plat: &'static str, kind: Kind, cat: usize, gh: &'static str, dl: &'static str, desc: &'static str, more: &'static str) -> App {
    App { name, ver, plat, kind, cat, gh, dl, desc, more }
}
const APPS: [App; 13] = [
 app("YT_install","1.0.0","Windows",Kind::Zip,0,g!("yt-install"),g!("yt-install/releases/download/v1.0.0/YT-install.zip"),
  "Get music or videos from a YouTube link or playlist. Paste the address and the program does the rest, saving the files to your device.",
  "YT_install runs with standard user rights: you don’t need to launch it as administrator. It relies on the IXD library, described in the documentation."),
 app("Sonora","1.0.0","Windows",Kind::Exe,0,g!("Sonora"),g!("Sonora/releases/download/v1.0.0/sonora.exe"),
  "An audio player for your music and podcasts. Sound only, no video: the interface stays light, fast and free of unnecessary elements.",
  "To fill Sonora, download your music and podcasts with YT_install. Like it, Sonora works without administrator rights."),
 app("Ultra Booster","9.7","Chrome, Edge, Brave, Opera",Kind::Store,0,"https://codeberg.org/glito/Code_Ultra_Booster_V9",EDGE_STORE,
  "An extension that optimizes the sites you use every day: YouTube, Instagram, TikTok, Snapchat, Facebook, X, and AI sites like ChatGPT, Claude and Gemini.",
  "The extension stays light, needs no complex setup, and only asks for the permissions it needs to work."),
 app("Corex Nuage","1.2.0","Desktop",Kind::Setup,0,g!("Corex-Nuage"),g!("Corex-Nuage/releases/download/v1.2.0/Corex.Nuage.setup.exe"),
  "Your file space, which Corex Aria can read to help you. Desktop app.",""),
 app("BlockDeck","1.1.0","Windows",Kind::Setup,1,"https://codeberg.org/glito/blockdesk","https://codeberg.org/glito/blockdesk/releases/download/blockdesk-v1.1.0/BlockDeck-Setup-1.1.0.exe",
  "A Windows app made for Minecraft players, with a blocky look inspired by the game.",""),
 app("Plants vs Zombies","1.0.0","Windows",Kind::Setup,1,g!("Plants-vs-Zombies"),g!("Plants-vs-Zombies/releases/download/v1.0.0/Plant-VS-Zombies.Setup.exe"),
  "The garden-defense game, as a desktop version. Install it and play, no browser needed.",""),
 app("Corex AI","Web","Navigateur",Kind::Web,2,g!("Corex-Aria"),"https://corexinstitut.netlify.app/corexai",
  "An assistant that answers your questions, searches the internet and reads your images and files, plus an image generator. Available in the browser and as an app.",""),
 app("Corex Aria","1.2.0","Desktop, Android",Kind::Setup,2,g!("Corex-Aria"),g!("Corex-Aria/releases/download/v1.2.0/Corex.Aria.setup.exe"),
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

#[derive(Clone, Copy, PartialEq)]
enum Act { Gh(usize), Dl(usize), Pin(usize), More(usize), Min, Max, Close }
enum E { H(&'static str, i32), I(usize, i32, i32) }
#[derive(Default)]
struct St { scroll: i32, query: String, ph: bool, pins: Vec<usize>, hits: Vec<(RECT, Act)>, hover: Option<Act>, edit: isize, brush: isize, fonts: [isize; 6] }
thread_local! { static ST: RefCell<St> = RefCell::new(St::default()); static SC: Cell<i32> = Cell::new(100); }
const Z: AtomicU8 = AtomicU8::new(0);
static STATE: [AtomicU8; APPS.len()] = [Z; APPS.len()]; // 0 repos · 1 téléchargement · 2 installation · 3 échec
static INST: AtomicU32 = AtomicU32::new(0);
static HWND_G: AtomicIsize = AtomicIsize::new(0);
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
fn refresh() { let mut m = 0u32; for (i, a) in APPS.iter().enumerate() { if matches!(a.kind, Kind::Zip | Kind::Exe) && install_dir(a).exists() { m |= 1 << i; } } INST.store(m, Relaxed); }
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
fn find_exe(d: &Path) -> Option<PathBuf> {
    let mut queue = vec![d.to_path_buf()];
    while !queue.is_empty() {
        let cur = queue.remove(0); let mut dirs = vec![];
        for e in std::fs::read_dir(&cur).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() { dirs.push(p); }
            else if p.extension().map_or(false, |x| x.eq_ignore_ascii_case("exe")) && !p.file_name().unwrap().to_string_lossy().to_lowercase().contains("unins") { return Some(p); }
        }
        queue.extend(dirs);
    }
    None
}
fn shortcut(a: &App) -> bool {
    let Some(exe) = find_exe(&install_dir(a)) else { return false };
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
    if INST.load(Relaxed) >> k & 1 == 1 { if let Some(e) = find_exe(&install_dir(a)) { unsafe { open(&e.to_string_lossy()) } } }
    else { std::thread::spawn(move || job(k)); }
}
fn label(k: usize) -> &'static str {
    match STATE[k].load(Relaxed) { 1 => "TÉLÉCHARGEMENT…", 2 => "INSTALLATION…", 3 => "RÉESSAYER", _ =>
        if INST.load(Relaxed) >> k & 1 == 1 { "LANCER" } else { match APPS[k].kind { Kind::Store => "OBTENIR", Kind::Web => "OUVRIR", _ => "INSTALLER" } } }
}

// ---------- Données / mise en page ----------
fn groups(s: &St) -> Vec<(&'static str, Vec<usize>)> {
    let f: Vec<usize> = (0..APPS.len()).filter(|&i| s.query.is_empty() || format!("{} {}", APPS[i].name, APPS[i].desc).to_lowercase().contains(&s.query)).collect();
    let mut g = vec![("Épinglées", f.iter().copied().filter(|i| s.pins.contains(i)).collect::<Vec<_>>())];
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
    (v, y + sc(10))
}
fn pins_path() -> PathBuf { env("APPDATA").join("CorexSuite").join("pins.txt") }
fn save_pins(p: &[usize]) { let path = pins_path(); let _ = std::fs::create_dir_all(path.parent().unwrap()); let _ = std::fs::write(path, p.iter().map(|&i| APPS[i].name).collect::<Vec<_>>().join("\n")); }
fn load_pins() -> Vec<usize> { std::fs::read_to_string(pins_path()).map(|t| t.lines().filter_map(|l| APPS.iter().position(|a| a.name == l)).collect()).unwrap_or_default() }
fn geo(cw: i32) -> (RECT, RECT, [RECT; 3]) {
    let (tb, bw) = (top(), sc(46));
    let btn = [r(cw - 3 * bw, 0, cw - 2 * bw, tb), r(cw - 2 * bw, 0, cw - bw, tb), r(cw - bw, 0, cw, tb)];
    let w = sc(440).min(cw - sc(230) - 3 * bw - sc(16)).max(sc(120));
    let l = ((cw - w) / 2).max(sc(230));
    let bx = r(l, sc(9), l + w, sc(9) + sc(30));
    (bx, r(bx.left + sc(32), bx.top + sc(6), bx.right - sc(10), bx.bottom - sc(5)), btn)
}

// ---------- Dessin ----------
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

unsafe fn draw(h: HDC, cw: i32, ch: i32, zoomed: bool) {
    let (ents, pins, hover, scroll, f) = ST.with(|s| { let s = s.borrow(); (layout(&s, cw).0, s.pins.clone(), s.hover, s.scroll, s.fonts) });
    let mut hits: Vec<(RECT, Act)> = vec![];
    fill(h, &r(0, 0, cw, ch), BG); vgrad(h, &r(0, 0, cw, (ch * 3 / 4).max(sc(320))), GLOW, BG); SetBkMode(h, TRANSPARENT as i32);
    let (bx, _, btn) = geo(cw);
    for (i, a) in [Act::Min, Act::Max, Act::Close].into_iter().enumerate() { hits.push((btn[i], a)); }
    let (m, ih, cwid, gap) = (sc(20), sc(148), sc(310), sc(16));
    let nc = cols(cw); let iw = (cw - 2 * m + gap) / nc; let bw = iw - gap;
    let pal = [rgb(222, 108, 52), rgb(196, 72, 92), rgb(208, 144, 48), rgb(150, 86, 164), rgb(62, 148, 134), rgb(100, 124, 206)];
    if ents.is_empty() { txt(h, "Aucune application trouvée.", r(m, top() + sc(20), cw, top() + sc(50)), f[0], MUTE, DT_SINGLELINE); }
    for e in &ents {
        match *e {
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
                rrect(h, &r(ix, iy, ix + isz, iy + isz), pal[k % 6], pal[k % 6], sc(12));
                txt(h, &a.name[..1].to_uppercase(), r(ix, iy, ix + isz, iy + isz), f[4], rgb(255, 255, 255), CV | DT_CENTER);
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
    // barre de titre personnalisée
    vgrad(h, &r(0, 0, cw, top()), rgb(40, 27, 21), rgb(26, 20, 18)); fill(h, &r(0, top() - 1, cw, top()), LINE);
    rrect(h, &r(sc(16), sc(17), sc(30), sc(31)), ACCENT, ACCENT, sc(5));
    txt(h, "COREX", r(sc(38), 0, sc(110), top()), f[2], TEXT, CV);
    txt(h, "APP SUITE", r(sc(114), 0, sc(240), top()), f[3], MUTE, CV);
    rrect(h, &bx, PANEL, LINE, sc(10));
    let (mx, my) = (bx.left + sc(11), bx.top + sc(8));
    let p = CreatePen(PS_SOLID, 1, MUTE); let o1 = SelectObject(h, p); let o2 = SelectObject(h, GetStockObject(NULL_BRUSH));
    Ellipse(h, mx, my, mx + sc(10), my + sc(10)); MoveToEx(h, mx + sc(9), my + sc(9), null_mut()); LineTo(h, mx + sc(14), my + sc(14));
    SelectObject(h, o2); SelectObject(h, o1); DeleteObject(p);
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
    if !zoomed { frame(h, &r(0, 0, cw, ch), rgb(74, 60, 52)); }
    ST.with(|s| s.borrow_mut().hits = hits);
}
unsafe fn paint(hw: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed(); let dc = BeginPaint(hw, &mut ps);
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (cw, ch) = (cr.right, cr.bottom);
    let mem = CreateCompatibleDC(dc); let bmp = CreateCompatibleBitmap(dc, cw, ch); let old = SelectObject(mem, bmp);
    draw(mem, cw, ch, IsZoomed(hw) != 0);
    BitBlt(dc, 0, 0, cw, ch, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old); DeleteObject(bmp); DeleteDC(mem); EndPaint(hw, &ps);
}
unsafe fn relayout(hw: HWND) {
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (_, ed, _) = geo(cr.right);
    let e = ST.with(|s| s.borrow().edit);
    if e != 0 { MoveWindow(e as HWND, ed.left, ed.top, ed.right - ed.left, ed.bottom - ed.top, 1); }
    ST.with(|s| { let mut s = s.borrow_mut(); let total = layout(&s, cr.right).1;
        s.scroll = s.scroll.clamp(0, (total - (cr.bottom - top())).max(0)); });
    InvalidateRect(hw, null(), 0);
}

// ---------- Actions ----------
fn hit_at(x: i32, y: i32) -> Option<Act> {
    ST.with(|s| s.borrow().hits.iter().find(|(b, a)| x >= b.left && x < b.right && y >= b.top && y < b.bottom
        && (y >= top() || matches!(a, Act::Min | Act::Max | Act::Close))).map(|(_, a)| *a))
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
unsafe fn click(hw: HWND, act: Act) {
    match act {
        Act::Min => { ShowWindow(hw, SW_MINIMIZE); }
        Act::Max => { ShowWindow(hw, if IsZoomed(hw) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); }
        Act::Close => { SendMessageW(hw, WM_CLOSE, 0, 0); }
        Act::Gh(k) => open(APPS[k].gh),
        Act::Dl(k) => {
            let a = &APPS[k];
            if matches!(STATE[k].load(Relaxed), 1 | 2) { return; }
            if matches!(a.kind, Kind::Setup | Kind::Zip | Kind::Exe) && INST.load(Relaxed) >> k & 1 == 0 {
                let how = if a.kind == Kind::Setup { "L'installateur sera téléchargé puis lancé." } else { "L'application sera téléchargée, installée dans AppData et ajoutée au menu Démarrer." };
                let msg = wz(&format!("Installer {} {} ?\n\n{}", a.name, a.ver, how));
                if MessageBoxW(hw, msg.as_ptr(), wz("Corex Suite").as_ptr(), 0x24) != 6 { return; }
            }
            action(k); InvalidateRect(hw, null(), 0);
        }
        Act::Pin(k) => { ST.with(|s| { let mut s = s.borrow_mut();
            if let Some(p) = s.pins.iter().position(|&i| i == k) { s.pins.remove(p); } else { s.pins.push(k); }
            save_pins(&s.pins); }); relayout(hw); }
        Act::More(k) => {
            let Some(b) = ST.with(|s| s.borrow().hits.iter().find(|(_, a)| *a == Act::More(k)).map(|(b, _)| *b)) else { return };
            let a = &APPS[k]; let installed = INST.load(Relaxed) >> k & 1 == 1;
            let hm = CreatePopupMenu();
            let mut items = vec![(1usize, "Copier le lien de téléchargement"), (2, "Code source"), (3, "Site Corex Institut")];
            if !a.more.is_empty() { items.push((4, "Plus d'infos")); }
            if installed { items.push((5, "Désinstaller")); }
            for (id, t) in items { let w = wz(t); AppendMenuW(hm, MF_STRING, id, w.as_ptr()); }
            let mut p = POINT { x: b.left, y: b.bottom }; ClientToScreen(hw, &mut p);
            let cmd = TrackPopupMenu(hm, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN, p.x, p.y, 0, hw, null());
            DestroyMenu(hm);
            match cmd {
                1 => copy(hw, a.dl), 2 => open(a.gh), 3 => open(SITE),
                4 => { MessageBoxW(hw, wz(a.more).as_ptr(), wz(a.name).as_ptr(), 0x40); }
                5 => if MessageBoxW(hw, wz(&format!("Désinstaller {} ?", a.name)).as_ptr(), wz("Corex Suite").as_ptr(), 0x24) == 6 {
                    let _ = std::fs::remove_dir_all(install_dir(a)); let _ = std::fs::remove_file(lnk_path(a)); refresh(); InvalidateRect(hw, null(), 0); },
                _ => {}
            }
        }
    }
}
unsafe fn clear_hover(hw: HWND) { if ST.with(|s| { let mut s = s.borrow_mut(); let c = s.hover.is_some(); s.hover = None; c }) { InvalidateRect(hw, null(), 0); } }
unsafe fn edit_text(e: isize) -> String { let mut b = [0u16; 256]; let n = GetWindowTextW(e as HWND, b.as_mut_ptr(), 256).max(0) as usize; String::from_utf16_lossy(&b[..n]) }

unsafe extern "system" fn wndproc(hw: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let (lx, ly) = ((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32);
    match m {
        WM_DESTROY => { PostQuitMessage(0); 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint(hw); 0 }
        WM_SIZE => { round(hw); relayout(hw); 0 }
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
            let d = ((wp >> 16) & 0xffff) as i16 as i32;
            ST.with(|s| s.borrow_mut().scroll -= d * sc(60) / 120);
            relayout(hw); 0
        }
        WM_MOUSEMOVE => {
            let mut t = TRACKMOUSEEVENT { cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hw, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
            let a = hit_at(lx, ly);
            if ST.with(|s| { let mut s = s.borrow_mut(); let c = s.hover != a; s.hover = a; c }) { InvalidateRect(hw, null(), 0); }
            0
        }
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT && ST.with(|s| s.borrow().hover.is_some()) => { SetCursor(LoadCursorW(null_mut(), IDC_HAND)); 1 }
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
    SC.with(|c| c.set(dpi * 100 / 96));
    let font = |sz: i32, wt: i32, face: &str| CreateFontW(-sc(sz), 0, 0, 0, wt, 0, 0, 0, 1, 0, 0, 5, 0, wz(face).as_ptr()) as isize;
    ST.with(|s| { let mut s = s.borrow_mut();
        s.pins = load_pins(); s.brush = CreateSolidBrush(PANEL) as isize; s.ph = true;
        s.fonts = [font(14, 400, "Segoe UI"), font(12, 400, "Segoe UI"), font(17, 700, "Segoe UI"), font(11, 400, "Consolas"), font(20, 700, "Segoe UI"), font(12, 400, "Segoe UI Symbol")]; });
    refresh();
    let hi = GetModuleHandleW(null());
    let cn = wz("CorexSuite");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(wndproc); wc.hInstance = hi; wc.lpszClassName = cn.as_ptr();
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    RegisterClassW(&wc);
    let hw = CreateWindowExW(0, cn.as_ptr(), wz("Corex Suite").as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        CW_USEDEFAULT, CW_USEDEFAULT, sc(1500), sc(900), null_mut(), null_mut(), hi, null());
    HWND_G.store(hw as isize, Relaxed);
    let pref: i32 = 2; // DWMWCP_ROUND (Windows 11) ; sinon repli par région
    if DwmSetWindowAttribute(hw, 33, &pref as *const i32 as *const c_void, 4) != 0 { USE_RGN.store(true, Relaxed); }
    round(hw);
    let e = CreateWindowExW(0, wz("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, 0, 0, 10, 10, hw, 100usize as HMENU, hi, null());
    let f0 = ST.with(|s| s.borrow().fonts[0]);
    SendMessageW(e, WM_SETFONT, f0 as usize, 1);
    ST.with(|s| s.borrow_mut().edit = e as isize);
    SetWindowTextW(e, wz(PLACEHOLDER).as_ptr());
    SetWindowPos(hw, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
    relayout(hw);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
} }
