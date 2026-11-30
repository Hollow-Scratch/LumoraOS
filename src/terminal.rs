use core::ffi::{c_char,c_int , c_void};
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
        _malloc: MallocFn;
        _free: FreeFn;
        framebuffer: *mut u32,
        width: usize,
        height: usize,
        pitch: usize,
        red_mask_size: u8,
        red_mask_shift: u8,
        green_mask_size: u8,
        green_mask_sift: u8,
        blue_mask_size: u8,
        blue_mask_sift: u8,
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
        margin: usize,
        rotation: c_int,
        autoflush: bool
        ) -> *mut FlantermContext;

    pub fn flanterm_write(flanterm: *mut FlantermContext, msg: c_char, size: usize);
}

