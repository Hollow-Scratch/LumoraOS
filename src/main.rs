#![no_std]
#![no_main]

use core::ffi::c_char;

mod terminal;
mod gdt;

use core::arch::asm;
use core::panic::PanicInfo;

use limine::{
    BaseRevision, framebuffer,
    request::{
        FramebufferRequest, HhdmRequest, MemoryMapRequest, RequestsEndMarker, RequestsStartMarker,
    },
};

use crate::terminal::flanterm_write;

// Limine request start marker
#[used]
#[unsafe(link_section = ".limine_requests_start")]
static START_MARKER: RequestsStartMarker = RequestsStartMarker::new();

// Limine base revision
#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

// Framebuffer request
#[used]
#[unsafe(link_section = ".limine_requests")]
static FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest::new();

// Higher Half Direct Map request
#[used]
#[unsafe(link_section = ".limine_requests")]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

// Physical memory map request
#[used]
#[unsafe(link_section = ".limine_requests")]
static MEMORY_MAP_REQUEST: MemoryMapRequest = MemoryMapRequest::new();

// Limine request end marker
#[used]
#[unsafe(link_section = ".limine_requests_end")]
static END_MARKER: RequestsEndMarker = RequestsEndMarker::new();

// Kernel entry point
#[unsafe(no_mangle)]
pub extern "C" fn kmain() -> ! {
    assert!(BASE_REVISION.is_supported());

    let framebuffer = FRAMEBUFFER_REQUEST
        .get_response()
        .expect("Framebuffer unavailable")
        .framebuffers()
        .next()
        .expect("No framebuffer found");

    let _hhdm = HHDM_REQUEST.get_response().expect("HHDM unavailable");

    let _memory_map = MEMORY_MAP_REQUEST
        .get_response()
        .expect("Memory map unavailable");

    unsafe {
        gdt::init_gdt();
    }

    let context = terminal::init(&framebuffer);

    assert!(!context.is_null());

    let msg = "Hello world\n";

    unsafe {
        flanterm_write(context, msg.as_ptr().cast::<c_char>(), msg.len());
    }
    halt();
}

// Halt the processor
fn halt() -> ! {
    unsafe {
        asm!("cli");

        loop {
            asm!("hlt");
        }
    }
}

// Kernel panic handler
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt();
}
