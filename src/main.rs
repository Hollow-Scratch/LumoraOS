#![no_std]
#![no_main]

use core::panic::PanicInfo;

use limine::{
    BaseRevison,
    RequestStartMarker,
    RequestEndMarker,
    request::{
        FramebufferRequest,
        MemmapRequest,
        HhdmRequest,
    },
    };

#[used]
#[unsafe(link_section = ".limine_requests_start")]
static START_MARKER: RequestStartMarker =
    RequestStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevison = 
    BaseRevison::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
    static FRAMEBUFFER_REQUEST: FramebufferRequest =
    FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static MEMORY_MAP_REQUESTS: MemmapRequest =
    MemmapRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static HHDM_REQUEST: HhdmRequest =
    HhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_end")]
static END_MARKER: = RequestEndMarker =
    RequestStartMarker::new();

#[unsafe(no_mangle)]
    pub extern "C" in _start() -> ! {
        assert!(BASE_REVISION.is_supported());

        let framebuffer = FRAMEBUFFER_REQUEST.reponse();
        let memory_map = MEMORY_MAP_REQUESTS.reponse();
        let hhdm       = HHDM_REQUEST.reponse();

        halt();
    }

fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("hlt");
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    halt();
}
