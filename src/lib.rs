#![no_std]
#![doc = "Rust SDK for risc96 fantasy console cartridges."]
#![doc = ""]
#![doc = "RISC-V bare-metal targets are supported as first-class cartridge"]
#![doc = "targets. The `experimental-freestanding` feature enables opt-in"]
#![doc = "compilation for non-RISC-V bare-metal `target_os = \"none\"` targets"]
#![doc = "such as ARMv7-A, AArch64, x86_64, and Cortex-M Thumb targets."]

#[cfg(all(
    target_os = "none",
    not(any(target_arch = "riscv32", target_arch = "riscv64")),
    not(feature = "experimental-freestanding")
))]
compile_error!(
    "non-RISC-V freestanding target_os=\"none\" builds are experimental; \
     enable the `experimental-freestanding` feature to opt in"
);

#[cfg(all(
    feature = "experimental-freestanding",
    target_os = "none",
    not(any(target_arch = "riscv32", target_arch = "riscv64")),
    not(any(target_arch = "arm", target_arch = "aarch64", target_arch = "x86_64",))
))]
compile_error!(
    "experimental non-RISC-V freestanding support is currently limited to ARM, \
     AArch64, and x86_64 target families"
);

pub const FB_WIDTH: usize = 320;
pub const FB_HEIGHT: usize = 224;
pub const FB_MAX_WIDTH: usize = 1024;
pub const FB_MAX_HEIGHT: usize = 1024;
pub const FB_PIXEL_BYTES: usize = 4;
pub const FB_PIXELS: usize = FB_WIDTH * FB_HEIGHT;
pub const FB_SIZE: usize = FB_PIXELS * FB_PIXEL_BYTES;
pub const FB_PITCH: usize = FB_WIDTH * FB_PIXEL_BYTES;

pub const AUDIO_SAMPLE_RATE: usize = 48_000;
pub const AUDIO_CHANNELS: usize = 2;
pub const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = 800;
pub const AUDIO_SAMPLES: usize = AUDIO_FRAMES_PER_VIDEO_FRAME * AUDIO_CHANNELS;
pub const AUDIO_SIZE: usize = AUDIO_SAMPLES * core::mem::size_of::<i16>();

pub const CONTROLLER_BUTTONS: usize = 12;
pub const CONTROLLER_PACKED_BYTES: usize = 3;
pub const SRAM_SIZE: usize = 64 * 1024;

const SYS_GET_FRAMEBUFFER: usize = 500;
const SYS_GET_AUDIOBUFFER: usize = 501;
const SYS_CONTROLLER_1: usize = 502;
const SYS_CONTROLLER_2: usize = 503;
const SYS_CONTROLLER_3: usize = 504;
const SYS_CONTROLLER_4: usize = 505;
const SYS_PRESENT: usize = 506;
const SYS_SET_RESOLUTION: usize = 507;
const SYS_SRAM_SIZE: usize = 508;
const SYS_SRAM_READ: usize = 509;
const SYS_SRAM_WRITE: usize = 510;
const SYS_CONTROLLER_COUNT: usize = 491;
const SYS_CONTROLLER_INFO: usize = 492;
const SYS_TIME_MS: usize = 493;
const SYS_DELTA_MS: usize = 494;
const SYS_DEBUG_LOG: usize = 495;
const SYS_DEBUG_TRACE: usize = 496;
const SYS_DEBUG_MEM_READ: usize = 497;
const SYS_DEBUG_MEM_WRITE: usize = 498;

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum Button {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
    A = 4,
    B = 5,
    X = 6,
    Y = 7,
    L1 = 8,
    R1 = 9,
    Start = 10,
    Select = 11,
}

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum ControllerType {
    None = 0,
    Keyboard = 1,
    Gamepad = 2,
    Joystick = 3,
    LibretroJoypad = 4,
}

pub const BUTTONS: [Button; CONTROLLER_BUTTONS] = [
    Button::Up,
    Button::Down,
    Button::Left,
    Button::Right,
    Button::A,
    Button::B,
    Button::X,
    Button::Y,
    Button::L1,
    Button::R1,
    Button::Start,
    Button::Select,
];

#[inline]
fn syscall0(sysno: usize) -> usize {
    #[cfg(target_arch = "riscv32")]
    {
        let mut a0: usize;
        unsafe {
            core::arch::asm!(
                "ecall",
                in("a7") sysno,
                lateout("a0") a0,
                options(nostack)
            );
        }
        a0
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        let _ = sysno;
        0
    }
}

#[inline]
fn syscall1(sysno: usize, arg0: usize) -> usize {
    #[cfg(target_arch = "riscv32")]
    {
        let mut a0: usize;
        unsafe {
            core::arch::asm!(
                "ecall",
                in("a0") arg0,
                in("a7") sysno,
                lateout("a0") a0,
                options(nostack)
            );
        }
        a0
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        let _ = (sysno, arg0);
        0
    }
}

#[inline]
fn syscall2(sysno: usize, arg0: usize, arg1: usize) -> usize {
    #[cfg(target_arch = "riscv32")]
    {
        let mut a0: usize;
        unsafe {
            core::arch::asm!(
                "ecall",
                in("a0") arg0,
                in("a1") arg1,
                in("a7") sysno,
                lateout("a0") a0,
                options(nostack)
            );
        }
        a0
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        let _ = (sysno, arg0, arg1);
        0
    }
}

#[inline]
fn syscall3(sysno: usize, arg0: usize, arg1: usize, arg2: usize) -> usize {
    #[cfg(target_arch = "riscv32")]
    {
        let mut a0: usize;
        unsafe {
            core::arch::asm!(
                "ecall",
                in("a0") arg0,
                in("a1") arg1,
                in("a2") arg2,
                in("a7") sysno,
                lateout("a0") a0,
                options(nostack)
            );
        }
        a0
    }

    #[cfg(not(target_arch = "riscv32"))]
    {
        let _ = (sysno, arg0, arg1, arg2);
        0
    }
}

#[inline]
pub fn framebuffer() -> *mut u32 {
    syscall0(SYS_GET_FRAMEBUFFER) as *mut u32
}

#[inline]
pub fn audiobuffer() -> *mut i16 {
    syscall0(SYS_GET_AUDIOBUFFER) as *mut i16
}

#[inline]
pub fn controller_1() -> *const u8 {
    syscall0(SYS_CONTROLLER_1) as *const u8
}

#[inline]
pub fn controller_2() -> *const u8 {
    syscall0(SYS_CONTROLLER_2) as *const u8
}

#[inline]
pub fn controller_3() -> *const u8 {
    syscall0(SYS_CONTROLLER_3) as *const u8
}

#[inline]
pub fn controller_4() -> *const u8 {
    syscall0(SYS_CONTROLLER_4) as *const u8
}

#[inline]
pub fn present() {
    let _ = syscall0(SYS_PRESENT);
}

#[inline]
pub fn set_resolution(width: usize, height: usize) -> (usize, usize) {
    let packed = syscall2(SYS_SET_RESOLUTION, width, height);
    (packed & 0xFFFF, packed >> 16)
}

#[inline]
pub fn sram_size() -> usize {
    syscall0(SYS_SRAM_SIZE)
}

#[inline]
pub fn sram_read(offset: usize, dst: &mut [u8]) -> usize {
    syscall3(SYS_SRAM_READ, offset, dst.as_mut_ptr() as usize, dst.len())
}

#[inline]
pub fn sram_write(offset: usize, src: &[u8]) -> usize {
    syscall3(SYS_SRAM_WRITE, offset, src.as_ptr() as usize, src.len())
}

#[inline]
pub fn controller_count() -> usize {
    syscall0(SYS_CONTROLLER_COUNT)
}

#[inline]
pub fn controller_info(port: usize) -> usize {
    syscall1(SYS_CONTROLLER_INFO, port)
}

#[inline]
pub fn controller_connected(info: usize) -> bool {
    (info & 1) != 0
}

#[inline]
pub fn controller_type(info: usize) -> ControllerType {
    match (info >> 8) & 0xff {
        1 => ControllerType::Keyboard,
        2 => ControllerType::Gamepad,
        3 => ControllerType::Joystick,
        4 => ControllerType::LibretroJoypad,
        _ => ControllerType::None,
    }
}

#[inline]
pub fn time_ms() -> usize {
    syscall0(SYS_TIME_MS)
}

#[inline]
pub fn delta_ms() -> usize {
    syscall0(SYS_DELTA_MS)
}

#[inline]
pub fn debug_log(src: &[u8]) -> usize {
    syscall2(SYS_DEBUG_LOG, src.as_ptr() as usize, src.len())
}

#[inline]
pub fn debug_trace(a: usize, b: usize, c: usize) {
    let _ = syscall3(SYS_DEBUG_TRACE, a, b, c);
}

#[inline]
pub fn debug_mem_read(src: *const u8, dst: &mut [u8]) -> usize {
    syscall3(
        SYS_DEBUG_MEM_READ,
        src as usize,
        dst.as_mut_ptr() as usize,
        dst.len(),
    )
}

#[inline]
pub fn debug_mem_write(dst: *mut u8, src: &[u8]) -> usize {
    syscall3(
        SYS_DEBUG_MEM_WRITE,
        dst as usize,
        src.as_ptr() as usize,
        src.len(),
    )
}

#[inline]
pub fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

#[inline]
pub fn button_level(packed: *const u8, button: Button) -> u8 {
    let bit = (button as usize) * 2;
    let byte_index = bit >> 3;
    let shift = bit & 7;

    unsafe { ((*packed.add(byte_index) >> shift) & 0x3) as u8 }
}

#[inline]
pub fn button_pressed(packed: *const u8, button: Button) -> bool {
    button_level(packed, button) > 0
}

pub fn unpack_buttons(packed: *const u8) -> [u8; CONTROLLER_BUTTONS] {
    let mut levels = [0u8; CONTROLLER_BUTTONS];
    for (i, button) in BUTTONS.iter().copied().enumerate() {
        levels[i] = button_level(packed, button);
    }
    levels
}

pub fn exit(code: i32) -> ! {
    let _ = syscall1(93, code as usize);
    loop {}
}

pub fn write(fd: usize, buf: &[u8]) -> isize {
    let _ = fd;
    debug_log(buf) as isize
}

pub fn write_str(s: &str) {
    let _ = write(1, s.as_bytes());
}
