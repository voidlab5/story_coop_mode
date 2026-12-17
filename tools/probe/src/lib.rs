//! revived-probe.dll (A65): a throwaway probe for larp's `mods\` loader. It answers the open items of
//! docs/blueprint.md §3 on the tester's PC and writes words, addresses and numbers to a log of its own.
//!
//! It **never writes** to the title and **installs no hook**. Every read of title memory goes through
//! `ReadProcessMemory` on our own process, so a page that isn't there is a failed call, not a crash
//! (as xVIce's teleport.rs does).
//!
//! What it logs (to `<Larp>\logs\revived-probe-<unix time>.log`, or beside the DLL):
//! - its own load: time, process, larp.exe path and SHA-256;
//! - every thread that starts after it (first 300): time, stack reserve, start address and module,
//!   to find the title's main thread (larp starts it after all of its own hooks);
//! - when the title image (`larp-image-<hash>.dll`) is mapped: base, size, stack reserve in its header;
//! - the bytes at the hook sites ReVIved may use, at map time, when the title's main thread starts and
//!   60 s later: still original, or patched (by larp's own hooks);
//! - the RVA of the player-ped global found by the position function's pattern (game-facts.md),
//!   compared with larp's `LOCAL_PLAYER`;
//! - once a second (a line when something changes, at least every 5 s): the player ped, its world
//!   position, the pause and UI flags, engine time, and the dominant camera director's render state.
//!
//! `REVIVED_PROBE_SECONDS` (default 900) is how long it keeps reading after the image is mapped.
//!
//! 0.0.2 (A66, for the ReVIved runner, tools/runner):
//! - `REVIVED_STATUS_FILE`: rewritten every second with `key=value` lines (`phase=loading|in_world`,
//!   engine time, ped, position, flags), so the runner knows when the world is reached.
//! - `REVIVED_SNAP_DIR`: while in the world, every 250 ms a record of the player ped's first 0x800 bytes and
//!   the dominant and gameplay camera directors' first 0x600 bytes goes to `snapshots.bin` there (raw
//!   memory: it stays on the PC; only the offsets found from it go in git). Format: see `SNAP_*`.
//! - title-main: start address inside larp.exe and a 1 MiB reserve (probe run 1: reserve alone matched driver
//!   threads too).
//!
//! 0.0.3: `phase` is strict (runner job a66-01: a non-zero position already showed on the loading screen and in a
//! cutscene): `loading` (no ped/position), `paused` (front end or any pause flag), `cutscene` (the dominant camera
//! director isn't the gameplay director), `in_world` (none of those, and engine time moving). Snapshots only in
//! `in_world`.
//!
//! 0.0.4 (A68): every 5 s in the world, the ped pool (larp vehicle.rs: `[0x0abb6918]`, else `[0x0abbe7d8]`;
//! storage +0x00, element size u32 +0x08, flags +0x28, occupied mask u32 +0x30) is walked read-only: its header's
//! first 0x40 bytes, the number of occupied slots, and the 12 peds nearest the player (slot, address, distance,
//! position, entity type byte, model info pointer and its u32s at +0x00..+0x20).

#![allow(clippy::missing_safety_doc)]

use std::ffi::c_void;
use std::fmt::Write as _;
use std::io::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{BOOL, FALSE, HANDLE, HMODULE, TRUE};
use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GetModuleHandleW, GetProcAddress,
    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows_sys::Win32::System::ProcessStatus::{EnumProcessModules, GetModuleBaseNameW};
use windows_sys::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, DLL_THREAD_ATTACH};
use windows_sys::Win32::System::Threading::{
    CreateThread, GetCurrentProcess, GetCurrentProcessId, GetCurrentThread, GetCurrentThreadId,
};

const VERSION: &str = "revived-probe 0.0.4 (A65/A66/A68, read-only, no hooks)";

/// RVAs at the preferred base 0x140000000 (docs/game-facts.md; larp's mousehook.rs, vehicle.rs, mapmouse.rs).
const LOCAL_PLAYER: usize = 0x0ab5_6e38;
const ENGINE_TIME_MS: usize = 0x0abb_ef40;
const UI_FRONTEND_ACTIVE: usize = 0x0984_8c01;
const USER_PAUSE: usize = 0x0abb_e2e0;
const MENU_PAUSE: usize = 0x0abb_e2e1;
const SYS_PAUSE: usize = 0x0744_6278;
const CAM_DOMINANT_DIRECTOR: usize = 0x098c_14e8;
const CAM_GAMEPLAY_DIRECTOR: usize = 0x099f_ece8;
const PED_POOL: usize = 0x0abb_6918;
const ENTITY_POOL_PED: usize = 0x0abb_e7d8;
const CAM_DIR_RENDER_STATE_OFF: usize = 0x258;
const PED_POSITION_OFF: usize = 0x70;
const SECTOR: f64 = 32.0;

/// The title's "player position" function (game-facts.md, from xVIce teleport.rs / mandy):
/// `sub rsp,38h; mov rax,[rip+disp]; mov rdx,rcx; test rax,rax; je +1Bh; vmovaps xmm0,[rax+70h]`.
const PLAYER_PED_PATTERN: &str = "48 83 EC 38 48 8B 05 ?? ?? ?? ?? 48 89 CA 48 85 C0 74 1B C5 F8 28 40 70";

enum Expect {
    /// A function entry and its prologue.
    Entry(&'static [u8]),
    /// A `call rel32` site and the RVA it calls.
    Call(usize),
}

/// Sites ReVIved might hook, with what larp does to them (docs/findings/a65-larp-deep-dive.md).
const SITES: &[(&str, usize, Expect)] = &[
    ("look_pull entry (larp hooks it only with LARP_MOUSE_CAMERA=direct)", 0x00e4_e3d0, Expect::Entry(&[0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53])),
    ("pause-map update entry (larp map mouse, on with M&K)", 0x0232_2ea0, Expect::Entry(&[0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54])),
    ("pause-map bind-input entry (larp map mouse)", 0x0232_3df0, Expect::Entry(&[0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x40])),
    ("pause-map get-camera call (larp map mouse)", 0x0232_2ec3, Expect::Call(0x0232_4020)),
    ("pause-map hover call (larp map mouse)", 0x0232_3009, Expect::Call(0x0232_4d50)),
    ("follow-cam auto-centre call (larp only with vehicle_auto_center=0)", 0x007c_5ee1, Expect::Call(0x00b6_9900)),
];

static START: OnceLock<Instant> = OnceLock::new();
static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OUR_MODULE: AtomicUsize = AtomicUsize::new(0);
static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static IMAGE_STACK_RESERVE: AtomicUsize = AtomicUsize::new(0);
static THREADS_SEEN: AtomicU32 = AtomicU32::new(0);
static TITLE_MAIN_SEEN: AtomicBool = AtomicBool::new(false);
static QUERY_THREAD: AtomicUsize = AtomicUsize::new(0);
static HOST_BASE: AtomicUsize = AtomicUsize::new(0);
static HOST_END: AtomicUsize = AtomicUsize::new(0);

/// Snapshot record: magic, then little-endian fields, then the three byte blocks.
const SNAP_MAGIC: u32 = 0x5250_4e53; // "SNPR"
const SNAP_PED_BYTES: usize = 0x800;
const SNAP_DIR_BYTES: usize = 0x600;
// record = u32 magic | u32 seq | f64 ms since map | u64 ped | u64 dominant | u64 gameplay | f64 x,y,z
//          | ped[0x800] | dominant[0x600] | gameplay[0x600]

fn ms() -> f64 {
    START.get().map_or(0.0, |s| s.elapsed().as_secs_f64() * 1000.0)
}

fn log(line: String) {
    let stamped = format!("{:>10.1} ms  {line}", ms());
    if let Ok(mut lines) = LINES.lock() {
        lines.push(stamped);
    }
}

// ---------- safe reads of our own memory ----------

fn read(at: usize, out: &mut [u8]) -> bool {
    if at < 0x10000 {
        return false;
    }
    let mut got = 0usize;
    // SAFETY: our own process; a page that isn't readable makes the call fail.
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const c_void, out.as_mut_ptr().cast(), out.len(), &mut got) };
    ok != 0 && got == out.len()
}

fn read_u64(at: usize) -> Option<u64> {
    let mut b = [0u8; 8];
    read(at, &mut b).then(|| u64::from_le_bytes(b))
}
fn read_u32(at: usize) -> Option<u32> {
    let mut b = [0u8; 4];
    read(at, &mut b).then(|| u32::from_le_bytes(b))
}
fn read_u8(at: usize) -> Option<u8> {
    let mut b = [0u8; 1];
    read(at, &mut b).then_some(b[0])
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{b:02x}");
    }
    s
}

// ---------- modules ----------

fn wide_to_string(w: &[u16]) -> String {
    let n = w.iter().position(|&c| c == 0).unwrap_or(w.len());
    String::from_utf16_lossy(&w[..n])
}

fn module_path(module: HMODULE) -> String {
    let mut buf = [0u16; 1024];
    // SAFETY: our buffer and its length.
    let n = unsafe { GetModuleFileNameW(module, buf.as_mut_ptr(), buf.len() as u32) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

/// (base, file name) of every module in the process.
fn modules() -> Vec<(usize, String)> {
    let mut handles = vec![std::ptr::null_mut::<c_void>(); 1024];
    let mut needed = 0u32;
    // SAFETY: our buffer and its size in bytes.
    let ok = unsafe {
        EnumProcessModules(GetCurrentProcess(), handles.as_mut_ptr(), (handles.len() * 8) as u32, &mut needed)
    };
    if ok == 0 {
        return Vec::new();
    }
    let count = (needed as usize / 8).min(handles.len());
    handles[..count]
        .iter()
        .map(|&h| {
            let mut name = [0u16; 260];
            // SAFETY: our buffer and its length.
            unsafe { GetModuleBaseNameW(GetCurrentProcess(), h, name.as_mut_ptr(), name.len() as u32) };
            (h as usize, wide_to_string(&name))
        })
        .collect()
}

fn module_of(address: usize) -> String {
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: FROM_ADDRESS takes any address; UNCHANGED_REFCOUNT leaves the count alone.
    let ok = unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            address as *const u16,
            &mut module,
        )
    };
    if ok == 0 {
        return "(no module)".into();
    }
    let path = module_path(module);
    let name = path.rsplit(['\\', '/']).next().unwrap_or(&path).to_owned();
    format!("{name}+{:#x}", address - module as usize)
}

// ---------- PE header ----------

/// (SizeOfImage, SizeOfStackReserve) from a mapped image's headers.
fn pe_sizes(base: usize) -> Option<(usize, usize)> {
    let e_lfanew = read_u32(base + 0x3c)? as usize;
    let nt = base + e_lfanew;
    if read_u32(nt)? != 0x0000_4550 {
        return None;
    }
    let opt = nt + 24;
    let size_of_image = read_u32(opt + 56)? as usize;
    let stack_reserve = read_u64(opt + 72)? as usize;
    Some((size_of_image, stack_reserve))
}

// ---------- threads ----------

/// The current thread's stack reserve, from its TEB (StackBase − DeallocationStack).
fn current_stack_reserve() -> usize {
    let teb: usize;
    // SAFETY: gs:[0x30] is the TEB's own address on x64 Windows.
    unsafe { std::arch::asm!("mov {}, gs:[0x30]", out(reg) teb, options(nostack, readonly, preserves_flags)) };
    let stack_base = read_u64(teb + 0x08).unwrap_or(0) as usize;
    let deallocation = read_u64(teb + 0x1478).unwrap_or(0) as usize;
    stack_base.saturating_sub(deallocation)
}

type NtQueryInformationThread = unsafe extern "system" fn(HANDLE, u32, *mut c_void, u32, *mut u32) -> i32;

fn current_start_address() -> usize {
    let f = QUERY_THREAD.load(Ordering::Relaxed);
    if f == 0 {
        return 0;
    }
    // SAFETY: looked up from ntdll at attach.
    let query: NtQueryInformationThread = unsafe { std::mem::transmute(f) };
    let mut start = 0usize;
    // ThreadQuerySetWin32StartAddress = 9.
    let status = unsafe { query(GetCurrentThread(), 9, (&mut start as *mut usize).cast(), 8, std::ptr::null_mut()) };
    if status >= 0 { start } else { 0 }
}

/// larp starts the title's main thread with the header's stack reserve, at least 1 MiB
/// (larp-loader `spawn_main`); Windows rounds a reserve up to the 64 KiB allocation granularity.
fn reserve_matches(reserve: usize, header: usize) -> bool {
    let want = header.max(1 << 20).next_multiple_of(64 * 1024);
    reserve.abs_diff(want) <= 64 * 1024
}

/// Is `address` inside larp.exe (the host program)? larp's Rust threads start there.
fn in_host(address: usize) -> bool {
    let (b, e) = (HOST_BASE.load(Ordering::Relaxed), HOST_END.load(Ordering::Relaxed));
    b != 0 && address >= b && address < e
}

fn on_thread_attach() {
    let n = THREADS_SEEN.fetch_add(1, Ordering::Relaxed) + 1;
    let base = IMAGE_BASE.load(Ordering::Acquire);
    let reserve = current_stack_reserve();
    let image_reserve = IMAGE_STACK_RESERVE.load(Ordering::Relaxed);
    let start = current_start_address();
    // probe run 1: a 1 MiB reserve alone also matches driver threads; title-main is larp's own (Rust) thread.
    let title_main = base != 0 && image_reserve != 0 && in_host(start) && reserve_matches(reserve, image_reserve);
    if n <= 300 {
        log(format!(
            "thread #{n} tid {} start {} stack reserve {} KiB{}{}",
            unsafe { GetCurrentThreadId() },
            if start == 0 { "?".to_owned() } else { module_of(start) },
            reserve / 1024,
            if base == 0 { "  (title not mapped yet)" } else { "" },
            if title_main {
                "  <- larp.exe thread with the title header's reserve: TITLE-MAIN"
            } else {
                ""
            }
        ));
    }
    // The first thread after the image is mapped whose reserve matches: the sites as the title starts.
    if title_main && !TITLE_MAIN_SEEN.swap(true, Ordering::AcqRel) {
        log("title-main starting: hook sites as the title's first code is about to run:".into());
        check_sites(base);
    }
}

// ---------- hook sites ----------

fn check_sites(base: usize) {
    for (name, rva, expect) in SITES {
        let at = base + rva;
        let mut b = [0u8; 8];
        if !read(at, &mut b) {
            log(format!("  site {:#x} {name}: unreadable", 0x1_4000_0000 + rva));
            continue;
        }
        let verdict = match expect {
            Expect::Entry(prologue) => {
                if b.starts_with(prologue) {
                    "original".to_owned()
                } else if b[0] == 0xE9 || (b[0] == 0xFF && b[1] == 0x25) {
                    format!("PATCHED (jump to {})", jump_target(at, &b).map_or("?".to_owned(), module_of))
                } else {
                    "DIFFERENT bytes (another build?)".to_owned()
                }
            }
            Expect::Call(target) => {
                let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64;
                let to = (at as i64 + 5 + rel) as usize;
                if b[0] == 0xE8 && to == base + target {
                    "original".to_owned()
                } else if b[0] == 0xE8 {
                    format!("PATCHED (calls {})", module_of(to))
                } else {
                    "DIFFERENT bytes (another build?)".to_owned()
                }
            }
        };
        log(format!("  site {:#x} {name}: [{}] {verdict}", 0x1_4000_0000 + rva, hex(&b)));
    }
}

fn jump_target(at: usize, b: &[u8; 8]) -> Option<usize> {
    if b[0] == 0xE9 {
        let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]) as i64;
        return Some((at as i64 + 5 + rel) as usize);
    }
    if b[0] == 0xFF && b[1] == 0x25 {
        let rel = i32::from_le_bytes([b[2], b[3], b[4], b[5]]) as i64;
        let slot = (at as i64 + 6 + rel) as usize;
        return read_u64(slot).map(|v| v as usize);
    }
    None
}

// ---------- pattern ----------

fn parse_pattern(text: &str) -> Vec<Option<u8>> {
    text.split_whitespace()
        .map(|t| if t == "??" { None } else { u8::from_str_radix(t, 16).ok() })
        .collect()
}

/// Finds the player-ped global's RVA from the position function, scanning the image 1 MiB at a time.
fn find_player_global(base: usize, size: usize) -> Option<(usize, usize, usize)> {
    let pat = parse_pattern(PLAYER_PED_PATTERN);
    let mut hits = 0usize;
    let mut first = None;
    const BLOCK: usize = 1 << 20;
    let mut buf = vec![0u8; BLOCK + pat.len()];
    let mut off = 0;
    while off < size {
        let len = (BLOCK + pat.len()).min(size - off);
        if read(base + off, &mut buf[..len]) {
            for i in 0..len.saturating_sub(pat.len()) {
                if i >= BLOCK {
                    break;
                }
                if pat.iter().enumerate().all(|(j, p)| p.is_none_or(|v| buf[i + j] == v)) {
                    hits += 1;
                    if first.is_none() {
                        let disp = i32::from_le_bytes([buf[i + 7], buf[i + 8], buf[i + 9], buf[i + 10]]) as i64;
                        let global = (off + i + 11) as i64 + disp;
                        first = Some((off + i, global as usize));
                    }
                }
            }
        }
        off += BLOCK;
    }
    first.map(|(f, g)| (f, g, hits))
}

// ---------- the probe thread ----------

fn world_position(ped: usize) -> Option<[f64; 3]> {
    let mut b = [0u8; 16];
    if !read(ped + PED_POSITION_OFF, &mut b) {
        return None;
    }
    let f = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as f64;
    let sx = i16::from_le_bytes([b[12], b[13]]) as f64;
    let sy = i16::from_le_bytes([b[14], b[15]]) as f64;
    Some([f(0) + SECTOR * sx, f(4) + SECTOR * sy, f(8)])
}

fn flush(file: &mut Option<std::fs::File>) {
    let lines: Vec<String> = match LINES.lock() {
        Ok(mut l) => std::mem::take(&mut *l),
        Err(_) => return,
    };
    if let Some(f) = file {
        for line in lines {
            let _ = writeln!(f, "{line}");
        }
        let _ = f.flush();
    }
}

fn open_log() -> Option<std::fs::File> {
    let dll = module_path(OUR_MODULE.load(Ordering::Relaxed) as HMODULE);
    let dll_dir = std::path::Path::new(&dll).parent()?.to_path_buf();
    // <Larp>\mods\revived-probe.dll -> <Larp>\logs, if it exists.
    let logs = dll_dir.parent().map(|p| p.join("logs")).filter(|p| p.is_dir()).unwrap_or(dll_dir);
    let unix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    std::fs::File::create(logs.join(format!("revived-probe-{unix}.log"))).ok()
}

fn sha256_file(path: &str) -> String {
    use sha2::Digest;
    match std::fs::read(path) {
        Ok(bytes) => {
            let digest = sha2::Sha256::digest(&bytes);
            let mut s = String::with_capacity(64);
            for b in digest {
                let _ = write!(s, "{b:02X}");
            }
            s
        }
        Err(e) => format!("(unreadable: {e})"),
    }
}

unsafe extern "system" fn probe_thread(_: *mut c_void) -> u32 {
    let mut file = open_log();
    let exe = module_path(std::ptr::null_mut());
    log(format!("larp exe {exe} SHA-256 {}", sha256_file(&exe)));
    log(format!(
        "at load: dxgi.dll {}, d3d12.dll {}, ws2_32.dll {}",
        loaded("dxgi.dll"),
        loaded("d3d12.dll"),
        loaded("ws2_32.dll")
    ));
    flush(&mut file);

    let seconds: u64 = std::env::var("REVIVED_PROBE_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(900);

    // 1. Wait for the title image (polled every millisecond; up to 10 minutes).
    let wait_start = Instant::now();
    let base = loop {
        if let Some((b, name)) = modules().into_iter().find(|(_, n)| n.to_ascii_lowercase().starts_with("larp-image-")) {
            let (size, reserve) = pe_sizes(b).unwrap_or((0, 0));
            IMAGE_STACK_RESERVE.store(reserve, Ordering::Relaxed);
            IMAGE_BASE.store(b, Ordering::Release);
            log(format!(
                "title image mapped: {name} at {b:#x} (preferred 0x140000000), size {size:#x}, header stack reserve {} KiB",
                reserve / 1024
            ));
            log(format!(
                "at map: dxgi.dll {}, d3d12.dll {}, ws2_32.dll {}",
                loaded("dxgi.dll"),
                loaded("d3d12.dll"),
                loaded("ws2_32.dll")
            ));
            log("hook sites at map time:".into());
            check_sites(b);
            flush(&mut file);
            break (b, size);
        }
        if wait_start.elapsed() > Duration::from_secs(600) {
            log("no larp-image-*.dll after 10 minutes: giving up".into());
            flush(&mut file);
            return 0;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let (base, size) = base;

    // 2. The player-ped global from the pattern, against larp's LOCAL_PLAYER.
    match find_player_global(base, size) {
        Some((func, global, hits)) => log(format!(
            "player position function at rva {func:#x} ({hits} match(es)); its global at rva {global:#x}; larp's LOCAL_PLAYER rva {LOCAL_PLAYER:#x}: {}",
            if global == LOCAL_PLAYER { "SAME" } else { "different" }
        )),
        None => log("player position pattern: no match".into()),
    }
    flush(&mut file);

    // 3. Reads once a second (and snapshots every 250 ms in the world).
    let status_path = std::env::var("REVIVED_STATUS_FILE").ok();
    let mut snaps = std::env::var("REVIVED_SNAP_DIR").ok().and_then(|d| {
        let _ = std::fs::create_dir_all(&d);
        std::fs::File::create(std::path::Path::new(&d).join("snapshots.bin")).ok()
    });
    let mut snap_seq = 0u32;
    let mapped_at = Instant::now();
    let mut last = String::new();
    let mut last_written = Instant::now() - Duration::from_secs(60);
    let mut sites_again = false;
    let mut in_world = false;
    let mut phase = "loading";
    let mut last_phase = "loading";
    let mut last_time: Option<u32> = None;
    let mut last_pool = Instant::now() - Duration::from_secs(60);
    while mapped_at.elapsed() < Duration::from_secs(seconds) {
        if !sites_again && mapped_at.elapsed() > Duration::from_secs(60) {
            sites_again = true;
            log("hook sites 60 s after map:".into());
            check_sites(base);
        }
        let ped = read_u64(base + LOCAL_PLAYER).unwrap_or(0) as usize;
        let pos = if ped != 0 { world_position(ped) } else { None };
        let flags = [UI_FRONTEND_ACTIVE, USER_PAUSE, MENU_PAUSE, SYS_PAUSE]
            .map(|rva| read_u8(base + rva).map_or("?".to_owned(), |v| v.to_string()));
        let time = read_u32(base + ENGINE_TIME_MS);
        let director = read_u64(base + CAM_DOMINANT_DIRECTOR).unwrap_or(0) as usize;
        let render_state = if director != 0 { read_u8(director + CAM_DIR_RENDER_STATE_OFF) } else { None };
        let state = format!(
            "ped {} pos {} | frontend {} user-pause {} menu-pause {} sys-pause {} | dominant director {} render-state {}",
            if ped == 0 { "0".to_owned() } else { format!("{ped:#x}") },
            pos.map_or("-".to_owned(), |p| format!("({:.2}, {:.2}, {:.2})", p[0], p[1], p[2])),
            flags[0],
            flags[1],
            flags[2],
            flags[3],
            if director == 0 { "0".to_owned() } else { format!("{director:#x}") },
            render_state.map_or("-".to_owned(), |v| v.to_string()),
        );
        let gameplay = read_u64(base + CAM_GAMEPLAY_DIRECTOR).unwrap_or(0) as usize;
        let has_pos = pos.is_some_and(|p| p.iter().any(|v| v.abs() > 1.0));
        let paused = flags.iter().any(|f| f != "0");
        let moving = match (time, last_time) {
            (Some(t), Some(l)) => t > l,
            _ => false,
        };
        last_time = time;
        phase = if !has_pos {
            "loading"
        } else if paused {
            "paused"
        } else if director != 0 && gameplay != 0 && director != gameplay {
            "cutscene"
        } else if moving {
            "in_world"
        } else {
            "paused"
        };
        if phase != last_phase {
            log(format!("phase {last_phase} -> {phase} at {:.1} s after map", mapped_at.elapsed().as_secs_f64()));
            last_phase = phase;
        }
        in_world = phase == "in_world";
        // A line when something changed (positions rounded to the metre), and at least every 5 s.
        let key = format!(
            "{ped:x}{:?}{flags:?}{director:x}{render_state:?}",
            pos.map(|p| [p[0].round(), p[1].round(), p[2].round()])
        );
        if key != last || last_written.elapsed() >= Duration::from_secs(5) {
            log(format!("engine time {} | {state}", time.map_or("?".to_owned(), |t| t.to_string())));
            last = key;
            last_written = Instant::now();
        }
        if in_world && last_pool.elapsed() >= Duration::from_secs(5) {
            dump_ped_pool(base, pos, ped);
            last_pool = Instant::now();
        }
        if let Some(path) = &status_path {
            let text = format!(
                "probe={VERSION}\nphase={}\nseconds_since_map={:.1}\nengine_ms={}\nped={ped:#x}\npos={}\nfrontend={}\nuser_pause={}\nmenu_pause={}\nsys_pause={}\ndominant_director={director:#x}\nrender_state={}\n",
                phase,
                mapped_at.elapsed().as_secs_f64(),
                time.map_or("?".to_owned(), |t| t.to_string()),
                pos.map_or("-".to_owned(), |p| format!("{:.2},{:.2},{:.2}", p[0], p[1], p[2])),
                flags[0], flags[1], flags[2], flags[3],
                render_state.map_or("-".to_owned(), |v| v.to_string()),
            );
            let tmp = format!("{path}.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, path);
            }
        }
        flush(&mut file);
        // Four snapshots a second while in the world, else one read a second.
        if in_world && snaps.is_some() {
            for _ in 0..4 {
                if let Some(f) = snaps.as_mut() {
                    snap_seq += 1;
                    write_snapshot(f, base, snap_seq, mapped_at.elapsed().as_secs_f64() * 1000.0);
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        } else {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    log(format!("done after {seconds} s (REVIVED_PROBE_SECONDS); threads seen {}", THREADS_SEEN.load(Ordering::Relaxed)));
    flush(&mut file);
    0
}

fn write_snapshot(f: &mut std::fs::File, base: usize, seq: u32, ms: f64) {
    let ped = read_u64(base + LOCAL_PLAYER).unwrap_or(0) as usize;
    let dominant = read_u64(base + CAM_DOMINANT_DIRECTOR).unwrap_or(0) as usize;
    let gameplay = read_u64(base + CAM_GAMEPLAY_DIRECTOR).unwrap_or(0) as usize;
    let pos = if ped != 0 { world_position(ped).unwrap_or([0.0; 3]) } else { [0.0; 3] };
    let mut rec = Vec::with_capacity(64 + SNAP_PED_BYTES + 2 * SNAP_DIR_BYTES);
    rec.extend_from_slice(&SNAP_MAGIC.to_le_bytes());
    rec.extend_from_slice(&seq.to_le_bytes());
    rec.extend_from_slice(&ms.to_le_bytes());
    for v in [ped, dominant, gameplay] {
        rec.extend_from_slice(&(v as u64).to_le_bytes());
    }
    for v in pos {
        rec.extend_from_slice(&v.to_le_bytes());
    }
    for (at, len) in [(ped, SNAP_PED_BYTES), (dominant, SNAP_DIR_BYTES), (gameplay, SNAP_DIR_BYTES)] {
        let mut b = vec![0u8; len];
        if at != 0 {
            // Unreadable tail pages stay zero: read in 0x100 pieces.
            for (i, chunk) in b.chunks_mut(0x100).enumerate() {
                let _ = read(at + i * 0x100, chunk);
            }
        }
        rec.extend_from_slice(&b);
    }
    let _ = f.write_all(&rec);
}

/// A68: walks the ped pool read-only and logs what it finds.
fn dump_ped_pool(base: usize, player_pos: Option<[f64; 3]>, player: usize) {
    let mut pool = read_u64(base + PED_POOL).unwrap_or(0) as usize;
    let mut which = "0x0abb6918";
    if pool < 0x10000 {
        pool = read_u64(base + ENTITY_POOL_PED).unwrap_or(0) as usize;
        which = "0x0abbe7d8";
    }
    let mut head = [0u8; 0x40];
    if pool < 0x10000 || !read(pool, &mut head) {
        log(format!("ped pool: none ({which} = {pool:#x})"));
        return;
    }
    let u32_at = |o: usize| u32::from_le_bytes([head[o], head[o + 1], head[o + 2], head[o + 3]]);
    let u64_at = |o: usize| u64::from_le_bytes(head[o..o + 8].try_into().unwrap()) as usize;
    let storage = u64_at(0);
    let elem = u32_at(8) as usize;
    let flags_ptr = u64_at(0x28);
    let occ = u32_at(0x30);
    log(format!("ped pool {which} at {pool:#x}: header [{}]", hex(&head)));
    if storage < 0x10000 || flags_ptr < 0x10000 || elem == 0 || elem > 0x4_0000 || occ == 0 {
        log(format!("ped pool: unusable (storage {storage:#x}, elem {elem:#x}, flags {flags_ptr:#x}, occ {occ:#x})"));
        return;
    }
    // Capacity is not known yet: read flags until they stop being readable, at most 4096 slots.
    let mut found: Vec<(f64, usize, usize, [f64; 3], u8, usize)> = Vec::new();
    let mut occupied = 0usize;
    let mut slots = 0usize;
    for idx in 0..4096usize {
        let Some(flag) = read_u32(flags_ptr + idx * 4) else { break };
        slots += 1;
        if flag & occ != occ {
            continue;
        }
        occupied += 1;
        let ped = storage + idx * elem;
        let ty = read_u8(ped + 0x30).unwrap_or(0xff);
        let Some(pos) = world_position(ped) else { continue };
        let d = player_pos.map_or(0.0, |p| ((pos[0] - p[0]).powi(2) + (pos[1] - p[1]).powi(2) + (pos[2] - p[2]).powi(2)).sqrt());
        let mi = read_u64(ped + 0x20).unwrap_or(0) as usize;
        found.push((d, idx, ped, pos, ty, mi));
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    log(format!(
        "ped pool: {slots} slots readable, {occupied} occupied (elem {elem:#x}); player {player:#x} in pool: {}",
        found.iter().any(|f| f.2 == player)
    ));
    for (d, idx, ped, pos, ty, mi) in found.iter().take(12) {
        let mut mib = [0u8; 0x20];
        let mis = if *mi >= 0x10000 && read(*mi, &mut mib) { hex(&mib) } else { "-".into() };
        log(format!(
            "  slot {idx} ped {ped:#x}{} d {d:.1} m pos ({:.1}, {:.1}, {:.1}) type {ty} model_info {mi:#x} [{mis}]",
            if *ped == player { " (PLAYER)" } else { "" },
            pos[0], pos[1], pos[2]
        ));
    }
}

fn loaded(name: &str) -> &'static str {
    let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    // SAFETY: NUL-terminated name.
    if unsafe { GetModuleHandleW(wide.as_ptr()) }.is_null() { "not loaded" } else { "loaded" }
}

/// # Safety
/// Called by the Windows loader.
#[no_mangle]
pub unsafe extern "system" fn DllMain(module: HMODULE, reason: u32, _: *mut c_void) -> BOOL {
    match reason {
        DLL_PROCESS_ATTACH => {
            let _ = START.set(Instant::now());
            OUR_MODULE.store(module as usize, Ordering::Relaxed);
            let ntdll: Vec<u16> = "ntdll.dll".encode_utf16().chain(Some(0)).collect();
            // SAFETY: ntdll is always loaded; a NUL-terminated export name.
            let nt = unsafe { GetModuleHandleW(ntdll.as_ptr()) };
            if let Some(f) = unsafe { GetProcAddress(nt, c"NtQueryInformationThread".as_ptr().cast()) } {
                QUERY_THREAD.store(f as usize, Ordering::Relaxed);
            }
            // larp.exe's range, for the title-main rule.
            let host = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
            if let Some((size, _)) = pe_sizes(host) {
                HOST_BASE.store(host, Ordering::Relaxed);
                HOST_END.store(host + size, Ordering::Relaxed);
            }
            log(format!("{VERSION} loaded: pid {}, from {}", unsafe { GetCurrentProcessId() }, module_path(module)));
            log(format!(
                "at DllMain: title image mapped already? {}",
                if modules().iter().any(|(_, n)| n.to_ascii_lowercase().starts_with("larp-image-")) { "yes" } else { "no" }
            ));
            // The probe's own thread; it starts once the loader lock is free.
            // SAFETY: a plain thread with our routine.
            let thread = unsafe { CreateThread(std::ptr::null(), 0, Some(probe_thread), std::ptr::null(), 0, std::ptr::null_mut()) };
            if thread.is_null() {
                return FALSE;
            }
            TRUE
        }
        DLL_THREAD_ATTACH => {
            on_thread_attach();
            TRUE
        }
        _ => TRUE,
    }
}
