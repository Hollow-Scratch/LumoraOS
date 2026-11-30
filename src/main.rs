#![no_std]
#![no_main]

mod terminal;

use core::arch::asm;
use core::panic::PanicInfo;

use limine::{
    BaseRevision, framebuffer,
    request::{
        FramebufferRequest, HhdmRequest, MemoryMapRequest, RequestsEndMarker, RequestsStartMarker,
    },
};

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

    let address = framebuffer.addr();
    let width = framebuffer.width() as usize;
    let height = framebuffer.height() as usize;
    let pitch = framebuffer.pitch() as usize;
    let bpp = framebuffer.bpp();

    // Fill the screen with blue.
    if bpp == 32 {
        for y in 0..height {
            for x in 0..width {
                let offset = y * pitch + x * 4;

                unsafe {
                    let pixel = address.add(offset) as *mut u32;
                    pixel.write_volatile(0x000000FF);
                }
            }
        }
    }

    halt();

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
