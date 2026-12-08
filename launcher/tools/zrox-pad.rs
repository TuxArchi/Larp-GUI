//! Puente de mando para Z-ROX bajo Larp.
//!
//! Z-ROX espera que el host (VIctory) publique una página con los botones del
//! mando en `0x5A524F580000`. Larp no la crea, así que el mod cae al estado de
//! controles del juego, los desactiva al abrir el menú y deja de verlos. Este
//! programa crea esa página en el proceso del juego y escribe en ella el estado
//! real del mando leído por XInput.

#![no_std]
#![no_main]

use core::ffi::c_void;

#[panic_handler]
fn ph(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
#[no_mangle]
pub extern "C" fn rust_eh_personality() {}

type HANDLE = *mut c_void;
type BOOL = i32;
type HMODULE = *mut c_void;

#[repr(C)]
struct ProcEntry {
    dw_size: u32,
    cnt_usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    ppid: u32,
    pri: i32,
    flags: u32,
    exe: [u16; 260],
}

#[repr(C)]
struct XInputState {
    packet: u32,
    buttons: u16,
    lt: u8,
    rt: u8,
    lx: i16,
    ly: i16,
    rx: i16,
    ry: i16,
}

const TH32CS_SNAPPROCESS: u32 = 0x2;
const PAGE_READWRITE: u32 = 0x04;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_ADDR: usize = 0x5A52_4F58_0000;
const MAGIC: u32 = 0x5A52_4F58;

const XINPUT_DPAD_UP: u16 = 0x0001;
const XINPUT_DPAD_DOWN: u16 = 0x0002;
const XINPUT_DPAD_LEFT: u16 = 0x0004;
const XINPUT_A: u16 = 0x1000;
const XINPUT_B: u16 = 0x2000;
const XINPUT_LB: u16 = 0x0100;
const XINPUT_RB: u16 = 0x0200;

extern "system" {
    fn Sleep(ms: u32);
    fn ExitProcess(code: u32) -> !;
    fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    fn CloseHandle(h: HANDLE) -> BOOL;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(h: HANDLE, e: *mut ProcEntry) -> BOOL;
    fn Process32NextW(h: HANDLE, e: *mut ProcEntry) -> BOOL;
    fn VirtualAllocEx(h: HANDLE, addr: *mut c_void, size: usize, typ: u32, protect: u32) -> *mut c_void;
    fn WriteProcessMemory(h: HANDLE, addr: *const c_void, buf: *const c_void, size: usize, written: *mut usize) -> BOOL;
    fn LoadLibraryW(name: *const u16) -> HMODULE;
    fn GetProcAddress(h: HMODULE, name: *const u8) -> *const c_void;
    fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
}

fn wide(e: &ProcEntry) -> &[u16] {
    let mut i = 0;
    while i < 260 && e.exe[i] != 0 {
        i += 1;
    }
    &e.exe[..i]
}

fn is_larp(w: &[u16]) -> bool {
    let s: [u16; 8] = [
        b'l' as u16, b'a' as u16, b'r' as u16, b'p' as u16,
        b'.' as u16, b'e' as u16, b'x' as u16, b'e' as u16,
    ];
    w.len() >= 8 && w[..8] == s
}

unsafe fn find_game() -> u32 {
    let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if snap == (-1isize) as HANDLE {
        return 0;
    }
    let mut e: ProcEntry = core::mem::zeroed();
    e.dw_size = core::mem::size_of::<ProcEntry>() as u32;
    let mut ok = Process32FirstW(snap, &mut e);
    let mut pid = 0;
    while ok != 0 {
        if is_larp(wide(&e)) {
            pid = e.pid;
            break;
        }
        ok = Process32NextW(snap, &mut e);
    }
    CloseHandle(snap);
    pid
}

unsafe fn xinput() -> Option<unsafe extern "system" fn(u32, *mut XInputState) -> u32> {
    let name = [
        b'x' as u16, b'i' as u16, b'n' as u16, b'p' as u16, b'u' as u16,
        b't' as u16, b'1' as u16, b'_' as u16, b'4' as u16, b'.' as u16,
        b'd' as u16, b'l' as u16, b'l' as u16, 0,
    ];
    let h = LoadLibraryW(name.as_ptr());
    if h.is_null() {
        return None;
    }
    let p = GetProcAddress(h, b"XInputGetState\0".as_ptr());
    if p.is_null() {
        return None;
    }
    Some(core::mem::transmute(p))
}

fn map_buttons(buttons: u16) -> u32 {
    let mut b = 0u32;
    if buttons & XINPUT_DPAD_UP != 0 { b |= 0x040; }
    if buttons & XINPUT_DPAD_DOWN != 0 { b |= 0x080; }
    if buttons & XINPUT_DPAD_LEFT != 0 { b |= 0x100; }
    if buttons & XINPUT_A != 0 { b |= 0x004; }
    if buttons & XINPUT_B != 0 { b |= 0x008; }
    if buttons & XINPUT_LB != 0 { b |= 0x400; }
    if buttons & XINPUT_RB != 0 { b |= 0x800; }
    b
}

#[no_mangle]
pub extern "system" fn mainCRTStartup() -> ! {
    unsafe {
        // El juego tarda en arrancar; espera hasta 3 minutos.
        let mut pid = 0u32;
        for _ in 0..1800 {
            pid = find_game();
            if pid != 0 {
                break;
            }
            Sleep(100);
        }
        if pid == 0 {
            ExitProcess(2);
        }
        let h = OpenProcess(0x1F0FFF, 0, pid);
        if h.is_null() {
            ExitProcess(3);
        }
        let page = VirtualAllocEx(
            h,
            PAGE_ADDR as *mut c_void,
            0x1000,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        );
        // Si ya existe (por una ejecución anterior), se escribe igualmente.
        let _ = page;
        let mut n = 0usize;
        if WriteProcessMemory(
            h,
            PAGE_ADDR as *const c_void,
            &MAGIC as *const u32 as *const c_void,
            4,
            &mut n,
        ) == 0
        {
            CloseHandle(h);
            ExitProcess(4);
        }
        let Some(get) = xinput() else {
            CloseHandle(h);
            ExitProcess(5);
        };
        let mut last = 0u32;
        let mut tick = 0u32;
        loop {
            let mut bits = 0u32;
            for i in 0..4u32 {
                let mut st: XInputState = core::mem::zeroed();
                if get(i, &mut st) == 0 {
                    bits |= map_buttons(st.buttons);
                }
            }
            if bits != last {
                let mut w = 0usize;
                if WriteProcessMemory(
                    h,
                    (PAGE_ADDR + 8) as *const c_void,
                    &bits as *const u32 as *const c_void,
                    4,
                    &mut w,
                ) == 0
                {
                    break;
                }
                last = bits;
            }
            tick += 1;
            if tick >= 64 {
                tick = 0;
                if WaitForSingleObject(h, 0) == 0 {
                    break; // el juego terminó
                }
            }
            Sleep(8);
        }
        CloseHandle(h);
        ExitProcess(0)
    }
}
