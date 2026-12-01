use core::ffi::{c_char, c_int, c_void};
use core::fmt::{self, Write};
use core::ptr;
use limine::framebuffer::{self, Framebuffer};

#[repr(C)]
pub struct FlantermContext {
    _private: [u8; 0],
}

type MallocFn = Option<unsafe extern "C" fn(size: usize) -> *mut c_void>;
type FreeFn = Option<unsafe extern "C" fn(ptr: *mut c_void, size: usize)>;

unsafe extern "C" {
    pub fn flanterm_fb_init(
        _malloc: MallocFn,
        _free: FreeFn,
        framebuffer: *mut u32,
        width: usize,
        height: usize,
        pitch: usize,
        red_mask_size: u8,
        red_mask_shift: u8,
        green_mask_size: u8,
        green_mask_shift: u8,
        blue_mask_size: u8,
        blue_mask_shift: u8,
        canvas: *const u32,
        ansi_colours: *const u32,
        ansi_bright_colours: *const u32,
        default_bg: *const u32,
        default_fg: *const u32,
        default_bg_bright: *const u32,
        default_fg_bright: *const u32,
        font: *const c_void,
        font_width: usize,
        font_height: usize,
        font_spacing: usize,
        font_scale_x: usize,
        font_scale_y: usize,
        margin: usize,
        rotation: c_int,
        autoflush: bool,
    ) -> *mut FlantermContext;

    pub fn flanterm_write(context: *mut FlantermContext, msg: *const c_char, size: usize);
}

pub fn init(framebuffer: &Framebuffer<'_>) -> *mut FlantermContext {
    unsafe {
        flanterm_fb_init(
            None, // malloc
            None, // free
            framebuffer.addr().cast::<u32>(),
            framebuffer.width() as usize,
            framebuffer.height() as usize,
            framebuffer.pitch() as usize,
            framebuffer.red_mask_size(),
            framebuffer.red_mask_shift(),
            framebuffer.green_mask_size(),
            framebuffer.green_mask_shift(),
            framebuffer.blue_mask_size(),
            framebuffer.blue_mask_shift(),
            ptr::null(), // canvas
            ptr::null(), // ANSI colours
            ptr::null(), // bright ANSI colours
            ptr::null(), // default background
            ptr::null(), // default foreground
            ptr::null(), // bright background
            ptr::null(), // bright foreground
            ptr::null(), // default font
            0,           // font width
            0,           // font height
            0,           // font spacing
            1,           // horizontal font scale
            1,           // vertical font scale
            0,           // margin
            0,           // rotation
            true,        // autoflush
        )
    }
}
