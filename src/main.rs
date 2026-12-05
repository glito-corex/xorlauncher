#![windows_subsystem = "windows"]
use std::{cell::{Cell, RefCell}, ptr::{null, null_mut}};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::{DataExchange::*, LibraryLoader::*, Memory::*};
use windows_sys::Win32::UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*};

macro_rules! g { ($a:expr) => { concat!("https://github.com/glito-corex/", $a) }; }
struct App { name: &'static str, ver: &'static str, plat: &'static str, gh: &'static str, dl: &'static str, desc: &'static str, more: &'static str, open: bool }
const APPS: [App; 13] = [
 App{name:"YT_install",ver:"1.0.0",plat:"Windows",gh:g!("yt-install"),dl:g!("yt-install/releases/download/v1.0.0/YT-install.zip"),open:false,
  desc:"Get music or videos from a YouTube link or playlist. Paste the address and the program does the rest, saving the files to your device.",
  more:"YT_install runs with standard user rights: you don’t need to launch it as administrator. It relies on the IXD library, described in the documentation."},
 App{name:"Sonora",ver:"1.0.0",plat:"Windows",gh:g!("Sonora"),dl:g!("Sonora/releases/download/v1.0.0/sonora.exe"),open:false,
  desc:"An audio player for your music and podcasts. Sound only, no video: the interface stays light, fast and free of unnecessary elements.",
  more:"To fill Sonora, download your music and podcasts with YT_install. Like it, Sonora works without administrator rights."},
 App{name:"Ultra Booster",ver:"9.7",plat:"Chrome, Brave, Opera",gh:"https://codeberg.org/glito/Code_Ultra_Booster_V9",dl:"https://codeberg.org/glito/Code_Ultra_Booster_V9/releases/download/srcV9/chatgpt-booster-v9.7z",open:false,
  desc:"An extension that optimizes the sites you use every day: YouTube, Instagram, TikTok, Snapchat, Facebook, X, and AI sites like ChatGPT, Claude and Gemini.",
  more:"The extension stays light, needs no complex setup, and only asks for the permissions it needs to work."},
 App{name:"BlockDeck",ver:"1.1.0",plat:"Windows",gh:"https://codeberg.org/glito/blockdesk",dl:"https://codeberg.org/glito/blockdesk/releases/download/blockdesk-v1.1.0/BlockDeck-Setup-1.1.0.exe",open:false,
  desc:"A Windows app made for Minecraft players, with a blocky look inspired by the game.",more:""},
 App{name:"Plants vs Zombies",ver:"1.0.0",plat:"Windows",gh:g!("Plants-vs-Zombies"),dl:g!("Plants-vs-Zombies/releases/download/v1.0.0/Plant-VS-Zombies.Setup.exe"),open:false,
  desc:"The garden-defense game, as a desktop version. Install it and play, no browser needed.",more:""},
 App{name:"Corex AI",ver:"Web",plat:"Navigateur",gh:g!("Corex-Aria"),dl:"https://corexinstitut.netlify.app/corexai",open:true,
  desc:"An assistant that answers your questions, searches the internet and reads your images and files, plus an image generator. Available in the browser and as an app.",more:""},
 App{name:"Corex Aria",ver:"1.2.0",plat:"Desktop, Android",gh:g!("Corex-Aria"),dl:g!("Corex-Aria/releases/download/v1.2.0/Corex.Aria.setup.exe"),open:false,
  desc:"The assistant for desktop and Android. It helps you, does research and reads the files and images from Corex Nuage and Corex Aria img.",more:""},
 App{name:"Corex Aria img",ver:"1.2.0",plat:"Windows",gh:g!("Corex-Aria-Img"),dl:g!("Corex-Aria-Img/releases/download/v1.2.0/Corex.Aria.img.setup.exe"),open:false,
  desc:"Generates images from your description, including adult (18+) content with adult mode, which is off by default. Illegal content remains forbidden.",more:""},
 App{name:"Corex Aria VD",ver:"1.2.0",plat:"Windows",gh:g!("Corex-Aria-Vd"),dl:g!("Corex-Aria-Vd/releases/download/v1.2.0/Corex-Aria-vd.setup.exe"),open:false,
  desc:"Drop in a video, a sound or an image: trimming, conversion, compression or audio extraction, right on your device. Nothing leaves it.",more:""},
 App{name:"Corex Xorion",ver:"1.2.0",plat:"Windows",gh:g!("Corex-Xorion"),dl:g!("Corex-Xorion/releases/download/v1.2.0/Corex.xorion.setup.exe"),open:false,
  desc:"An advanced image-generation studio built for professional use: logos, icons, banners, avatars, realistic photos. Describe your idea, Xorion writes the detailed prompt and generates the image, which you can refine by continuing the conversation. No adult content.",more:""},
 App{name:"Corex Meta",ver:"1.1.0",plat:"Windows",gh:g!("Corex-Meta"),dl:g!("Corex-Meta/releases/download/v1.1.0/Meta.setup.exe"),open:false,
  desc:"Meta AI (meta.ai), Meta’s AI assistant, in a Windows app: chat, ask questions and create images without going through the browser.",more:""},
 App{name:"Corex DeepSeek",ver:"1.0.0",plat:"Windows",gh:g!("Corex-Deepseek"),dl:g!("Corex-Deepseek/releases/download/v1.0.0/DeepSeek_1.0.0.setup.exe"),open:false,
  desc:"DeepSeek, the AI assistant, in a Windows app: chat and ask your questions without going through the browser.",more:""},
 App{name:"Corex Nuage",ver:"1.2.0",plat:"Desktop",gh:g!("Corex-Nuage"),dl:g!("Corex-Nuage/releases/download/v1.2.0/Corex.Nuage.setup.exe"),open:false,
  desc:"Your file space, which Corex Aria can read to help you. Desktop app.",more:""},
];

#[derive(Clone, Copy, PartialEq)]
enum Act { Gh(usize), Dl(usize), Pin(usize), More(usize), Sort }
#[derive(Default)]
struct St { scroll: i32, query: String, sort: u8, pins: Vec<usize>, hits: Vec<(RECT, Act)>, hover: Option<Act>, edit: isize, brush: isize, fonts: [isize; 6] }
thread_local! { static ST: RefCell<St> = RefCell::new(St::default()); static SC: Cell<i32> = Cell::new(100); }

const BG: u32 = rgb(15, 16, 20); const PANEL: u32 = rgb(19, 20, 26); const LINE: u32 = rgb(35, 37, 46);
const TEXT: u32 = rgb(242, 243, 245); const MUTE: u32 = rgb(139, 142, 154); const BLUE: u32 = rgb(110, 168, 255);
const fn rgb(r: u32, g: u32, b: u32) -> u32 { r | g << 8 | b << 16 }
fn sc(v: i32) -> i32 { SC.with(|c| v * c.get() / 100) }
fn r(l: i32, t: i32, rr: i32, b: i32) -> RECT { RECT { left: l, top: t, right: rr, bottom: b } }
fn wz(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn top() -> i32 { sc(108) }
fn cols(cw: i32) -> i32 { if cw - 2 * sc(20) >= sc(1300) { 2 } else { 1 } }

fn order_of(s: &St) -> Vec<usize> {
    let mut v: Vec<usize> = (0..APPS.len()).filter(|&i| s.query.is_empty() ||
        format!("{} {}", APPS[i].name, APPS[i].desc).to_lowercase().contains(&s.query)).collect();
    match s.sort { 1 => v.sort_by_key(|&i| APPS[i].name.to_lowercase()),
        2 => v.sort_by_key(|&i| (!s.pins.contains(&i), APPS[i].name.to_lowercase())), _ => {} }
    v
}
fn pins_path() -> std::path::PathBuf { std::path::Path::new(&std::env::var("APPDATA").unwrap_or(".".into())).join("CorexSuite").join("pins.txt") }
fn save_pins(p: &[usize]) {
    let path = pins_path(); let _ = std::fs::create_dir_all(path.parent().unwrap());
    let _ = std::fs::write(path, p.iter().map(|&i| APPS[i].name).collect::<Vec<_>>().join("\n"));
}
fn load_pins() -> Vec<usize> {
    std::fs::read_to_string(pins_path()).map(|t| t.lines().filter_map(|l| APPS.iter().position(|a| a.name == l)).collect()).unwrap_or_default()
}

unsafe fn fill(h: HDC, rc: &RECT, c: u32) { let b = CreateSolidBrush(c); FillRect(h, rc, b); DeleteObject(b); }
unsafe fn frame(h: HDC, rc: &RECT, c: u32) { let b = CreateSolidBrush(c); FrameRect(h, rc, b); DeleteObject(b); }
unsafe fn txt(h: HDC, t: &str, mut rc: RECT, font: isize, c: u32, f: u32) {
    SelectObject(h, font as HGDIOBJ); SetTextColor(h, c);
    let v: Vec<u16> = t.encode_utf16().collect(); DrawTextW(h, v.as_ptr(), v.len() as i32, &mut rc, f | DT_NOPREFIX);
}
unsafe fn measure(h: HDC, t: &str, wd: i32, font: isize) -> i32 {
    let mut rc = r(0, 0, wd, 0); SelectObject(h, font as HGDIOBJ);
    let v: Vec<u16> = t.encode_utf16().collect(); DrawTextW(h, v.as_ptr(), v.len() as i32, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX); rc.bottom
}
const CV: u32 = DT_SINGLELINE | DT_VCENTER;

fn toolbar(cw: i32) -> (RECT, RECT, RECT, RECT) {
    let by = sc(48) + sc(14); let bh = sc(32);
    let bx = r(cw - sc(20) - sc(400), by, cw - sc(20), by + bh);
    let so = r(bx.left - sc(12) - sc(210), by, bx.left - sc(12), by + bh);
    let tab = r(sc(20), by, sc(20) + sc(140), by + bh);
    let ed = r(bx.left + sc(104), by + sc(6), bx.right - sc(8), by + bh - sc(5));
    (tab, so, bx, ed)
}

unsafe fn draw(h: HDC, cw: i32, ch: i32) {
    let (ord, pins, hover, sort, scroll, f) = ST.with(|s| { let s = s.borrow(); (order_of(&s), s.pins.clone(), s.hover, s.sort, s.scroll, s.fonts) });
    let mut hits: Vec<(RECT, Act)> = vec![];
    fill(h, &r(0, 0, cw, ch), BG); SetBkMode(h, TRANSPARENT as i32);
    let (tab, so, bx, _) = toolbar(cw);
    hits.push((so, Act::Sort));
    let (m, ih, cwid) = (sc(20), sc(190), sc(330));
    let nc = cols(cw); let iw = (cw - 2 * m) / nc;
    let pal = [rgb(58, 66, 92), rgb(70, 52, 88), rgb(44, 80, 82), rgb(92, 62, 48), rgb(52, 70, 50), rgb(84, 50, 60)];
    for (n, &k) in ord.iter().enumerate() {
        let a = &APPS[k]; let (x, y) = (m + (n as i32 % nc) * iw, top() - scroll + (n as i32 / nc) * ih);
        if y + ih < top() || y > ch { continue; }
        let pin = pins.contains(&k);
        fill(h, &r(x, y, x + cwid, y + ih), PANEL);
        if pin { fill(h, &r(x, y, x + sc(3), y + ih), BLUE); }
        frame(h, &r(x, y, x + iw + 1, y + ih + 1), LINE);
        fill(h, &r(x + cwid, y, x + cwid + 1, y + ih), LINE);
        fill(h, &r(x, y + sc(30), x + cwid, y + sc(31)), LINE);
        txt(h, &format!("V{}", a.ver), r(x + sc(16), y, x + sc(150), y + sc(30)), f[3], MUTE, CV);
        let gh = r(x + cwid - sc(110), y, x + cwid - sc(8), y + sc(30));
        txt(h, "GITHUB ↗", gh, f[5], if hover == Some(Act::Gh(k)) { TEXT } else { MUTE }, CV | DT_RIGHT);
        hits.push((r(gh.left, gh.top, gh.right, gh.bottom), Act::Gh(k)));
        // icône
        let (ix, iy, isz) = (x + sc(16), y + sc(44), sc(46));
        let np = GetStockObject(NULL_PEN); let op = SelectObject(h, np);
        let br = CreateSolidBrush(pal[k % 6]); let ob = SelectObject(h, br);
        RoundRect(h, ix, iy, ix + isz, iy + isz, sc(12), sc(12));
        SelectObject(h, ob); SelectObject(h, op); DeleteObject(br);
        txt(h, &a.name[..1].to_uppercase(), r(ix, iy, ix + isz, iy + isz), f[4], TEXT, CV | DT_CENTER);
        txt(h, a.name, r(x + sc(74), y + sc(42), x + cwid - sc(8), y + sc(66)), f[2], TEXT, CV | DT_END_ELLIPSIS);
        txt(h, a.plat, r(x + sc(74), y + sc(67), x + cwid - sc(8), y + sc(86)), f[1], MUTE, CV | DT_END_ELLIPSIS);
        let tg = r(x + sc(16), y + sc(102), x + sc(16) + sc(200), y + sc(122));
        fill(h, &tg, rgb(20, 32, 58)); frame(h, &tg, rgb(42, 58, 92));
        txt(h, "DISPONIBLE À L'INSTALLATION", tg, f[3], BLUE, CV | DT_CENTER);
        // boutons
        let by = y + sc(146); let bh = sc(30);
        let mo = r(x + cwid - sc(16) - sc(34), by, x + cwid - sc(16), by + bh);
        let pn = r(mo.left - sc(6) - sc(34), by, mo.left - sc(6), by + bh);
        let dl = r(x + sc(16), by, pn.left - sc(6), by + bh);
        fill(h, &dl, if hover == Some(Act::Dl(k)) { rgb(255, 255, 255) } else { rgb(225, 226, 230) });
        txt(h, if a.open { "OUVRIR" } else { "INSTALLER" }, dl, f[3], 0, CV | DT_CENTER);
        for (b, act, label, on) in [(pn, Act::Pin(k), if pin { "★" } else { "☆" }, pin), (mo, Act::More(k), "···", false)] {
            fill(h, &b, rgb(23, 25, 33));
            frame(h, &b, if on { BLUE } else if hover == Some(act) { rgb(110, 114, 130) } else { LINE });
            txt(h, label, b, f[5], if on { BLUE } else { TEXT }, CV | DT_CENTER);
            hits.push((b, act));
        }
        hits.push((dl, Act::Dl(k)));
        // description (hors de la card)
        let (dx, dw) = (x + cwid + sc(24), iw - cwid - sc(48));
        let hp = measure(h, a.desc, dw, f[0]);
        let hm = if a.more.is_empty() { 0 } else { measure(h, a.more, dw - sc(12), f[1]) + sc(12) };
        let mut yy = y + (ih - hp - hm) / 2;
        txt(h, a.desc, r(dx, yy, dx + dw, yy + hp), f[0], TEXT, DT_WORDBREAK);
        yy += hp + sc(12);
        if hm > 0 {
            fill(h, &r(dx, yy, dx + sc(2), yy + hm - sc(12)), LINE);
            txt(h, a.more, r(dx + sc(12), yy, dx + dw, yy + hm), f[1], MUTE, DT_WORDBREAK);
        }
    }
    if ord.is_empty() { txt(h, "Aucune application trouvée.", r(m, top() + sc(20), cw, top() + sc(50)), f[0], MUTE, DT_SINGLELINE); }
    // en-tête + barre d'outils (fixes)
    fill(h, &r(0, 0, cw, top()), BG);
    fill(h, &r(0, sc(47), cw, sc(48)), LINE);
    txt(h, "COREX", r(m, 0, m + sc(100), sc(48)), f[2], TEXT, CV);
    fill(h, &r(m + sc(104), sc(14), m + sc(105), sc(34)), LINE);
    txt(h, "COREX APP SUITE", r(m + sc(120), 0, m + sc(400), sc(48)), f[3], MUTE, CV);
    fill(h, &tab, rgb(245, 245, 245)); txt(h, "APPLICATIONS", tab, f[3], 0, CV | DT_CENTER);
    let lbl = ["SITE", "NOM", "ÉPINGLÉES"][sort as usize];
    fill(h, &so, PANEL); frame(h, &so, if hover == Some(Act::Sort) { rgb(110, 114, 130) } else { LINE });
    txt(h, &format!("TRI : {}", lbl), so, f[3], TEXT, CV | DT_CENTER);
    fill(h, &bx, PANEL); frame(h, &bx, LINE);
    txt(h, "RECHERCHE", r(bx.left + sc(12), bx.top, bx.left + sc(100), bx.bottom), f[3], MUTE, CV);
    ST.with(|s| s.borrow_mut().hits = hits);
}

unsafe fn paint(hw: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed(); let dc = BeginPaint(hw, &mut ps);
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (cw, ch) = (cr.right, cr.bottom);
    let mem = CreateCompatibleDC(dc); let bmp = CreateCompatibleBitmap(dc, cw, ch); let old = SelectObject(mem, bmp);
    draw(mem, cw, ch);
    BitBlt(dc, 0, 0, cw, ch, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old); DeleteObject(bmp); DeleteDC(mem); EndPaint(hw, &ps);
}
unsafe fn relayout(hw: HWND) {
    let mut cr: RECT = std::mem::zeroed(); GetClientRect(hw, &mut cr);
    let (_, _, _, ed) = toolbar(cr.right);
    let e = ST.with(|s| s.borrow().edit);
    if e != 0 { MoveWindow(e as HWND, ed.left, ed.top, ed.right - ed.left, ed.bottom - ed.top, 1); }
    ST.with(|s| { let mut s = s.borrow_mut();
        let rows = (order_of(&s).len() as i32 + cols(cr.right) - 1) / cols(cr.right);
        let max = (rows * sc(190) + sc(24) - (cr.bottom - top())).max(0);
        s.scroll = s.scroll.clamp(0, max); });
    InvalidateRect(hw, null(), 0);
}
fn hit_at(x: i32, y: i32) -> Option<Act> {
    ST.with(|s| s.borrow().hits.iter().find(|(b, a)| x >= b.left && x < b.right && y >= b.top && y < b.bottom && (y >= top() || *a == Act::Sort)).map(|(_, a)| *a))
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
        Act::Gh(k) => open(APPS[k].gh),
        Act::Dl(k) => open(APPS[k].dl),
        Act::Sort => { ST.with(|s| { let mut s = s.borrow_mut(); s.sort = (s.sort + 1) % 3; s.scroll = 0; }); relayout(hw); }
        Act::Pin(k) => { ST.with(|s| { let mut s = s.borrow_mut();
            if let Some(p) = s.pins.iter().position(|&i| i == k) { s.pins.remove(p); } else { s.pins.push(k); }
            save_pins(&s.pins); }); relayout(hw); }
        Act::More(k) => {
            let b = ST.with(|s| s.borrow().hits.iter().find(|(_, a)| *a == Act::More(k)).map(|(b, _)| *b));
            let Some(b) = b else { return };
            let hm = CreatePopupMenu();
            for (id, t) in [(1usize, "Copier le lien de téléchargement"), (2, "Code source"), (3, "Site Corex Institut")] { let w = wz(t); AppendMenuW(hm, MF_STRING, id, w.as_ptr()); }
            let mut p = POINT { x: b.left, y: b.bottom }; ClientToScreen(hw, &mut p);
            let cmd = TrackPopupMenu(hm, TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN, p.x, p.y, 0, hw, null());
            DestroyMenu(hm);
            match cmd { 1 => copy(hw, APPS[k].dl), 2 => open(APPS[k].gh), 3 => open("https://corexinstitut.netlify.app"), _ => {} }
        }
    }
}

unsafe extern "system" fn wndproc(hw: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_DESTROY => { PostQuitMessage(0); 0 }
        WM_ERASEBKGND => 1,
        WM_PAINT => { paint(hw); 0 }
        WM_SIZE => { relayout(hw); 0 }
        WM_MOUSEWHEEL => {
            let d = ((wp >> 16) & 0xffff) as i16 as i32;
            ST.with(|s| { let mut s = s.borrow_mut(); s.scroll -= d * sc(60) / 120; });
            relayout(hw); 0
        }
        WM_MOUSEMOVE => {
            let (x, y) = ((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32);
            let a = hit_at(x, y);
            if ST.with(|s| { let mut s = s.borrow_mut(); let ch = s.hover != a; s.hover = a; ch }) { InvalidateRect(hw, null(), 0); }
            0
        }
        WM_SETCURSOR if (lp & 0xffff) as u32 == HTCLIENT && ST.with(|s| s.borrow().hover.is_some()) => { SetCursor(LoadCursorW(null_mut(), IDC_HAND)); 1 }
        WM_LBUTTONDOWN => { if let Some(a) = hit_at((lp & 0xffff) as i16 as i32, ((lp >> 16) & 0xffff) as i16 as i32) { click(hw, a); } 0 }
        WM_COMMAND if (wp & 0xffff) == 100 && ((wp >> 16) & 0xffff) == 0x0300 => {
            let mut buf = [0u16; 256]; let e = ST.with(|s| s.borrow().edit);
            let n = GetWindowTextW(e as HWND, buf.as_mut_ptr(), 256).max(0) as usize;
            ST.with(|s| { let mut s = s.borrow_mut(); s.query = String::from_utf16_lossy(&buf[..n]).to_lowercase(); s.scroll = 0; });
            relayout(hw); 0
        }
        WM_CTLCOLOREDIT => { SetTextColor(wp as HDC, TEXT); SetBkColor(wp as HDC, PANEL); ST.with(|s| s.borrow().brush) }
        _ => DefWindowProcW(hw, m, wp, lp),
    }
}

fn main() { unsafe {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let sdc = GetDC(null_mut()); let dpi = GetDeviceCaps(sdc, 88); ReleaseDC(null_mut(), sdc);
    SC.with(|c| c.set(dpi * 100 / 96));
    let font = |sz: i32, wt: i32, face: &str| CreateFontW(-sc(sz), 0, 0, 0, wt, 0, 0, 0, 1, 0, 0, 5, 0, wz(face).as_ptr()) as isize;
    ST.with(|s| { let mut s = s.borrow_mut();
        s.pins = load_pins(); s.brush = CreateSolidBrush(PANEL) as isize;
        s.fonts = [font(15, 400, "Segoe UI"), font(12, 400, "Segoe UI"), font(19, 700, "Segoe UI"), font(11, 400, "Consolas"), font(22, 700, "Segoe UI"), font(12, 400, "Segoe UI Symbol")]; });
    let hi = GetModuleHandleW(null());
    let cn = wz("CorexSuite");
    let mut wc: WNDCLASSW = std::mem::zeroed();
    wc.lpfnWndProc = Some(wndproc); wc.hInstance = hi; wc.lpszClassName = cn.as_ptr();
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    RegisterClassW(&wc);
    let hw = CreateWindowExW(0, cn.as_ptr(), wz("Corex Suite").as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE,
        CW_USEDEFAULT, CW_USEDEFAULT, sc(1500), sc(900), null_mut(), null_mut(), hi, null());
    let dark: i32 = 1; DwmSetWindowAttribute(hw, 20, &dark as *const i32 as *const _, 4);
    let e = CreateWindowExW(0, wz("EDIT").as_ptr(), null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, 0, 0, 10, 10, hw, 100usize as HMENU, hi, null());
    let f0 = ST.with(|s| s.borrow().fonts[0]);
    SendMessageW(e, WM_SETFONT, f0 as usize, 1);
    ST.with(|s| s.borrow_mut().edit = e as isize);
    relayout(hw);
    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 { TranslateMessage(&msg); DispatchMessageW(&msg); }
} }
