use core::{arch::asm, mem::size_of};

#[repr(C, align(8))]
struct GdtEntry {
    limit: u16,
    base: u16,
    base_1: u8,
    access_byte: u8,
    flags_limits: u8,
    base_2: u8,
}

const _: () = assert!(size_of::<GdtEntry>() == 8);

#[repr(C, packed)]
struct GdtPointer {
    limit: u16,
    base: u64,
}

const _: () = assert!(size_of::<GdtPointer>() == 10);

impl GdtEntry {
    const fn init(
        base: u32,
        limit: u32,
        access_byte: u8,
        flags: u8,
    ) -> Self {
        Self {
            limit: (limit & 0xFFFF) as u16,
            base: (base & 0xFFFF) as u16,
            base_1: ((base >> 16) & 0xFF) as u8,
            base_2: ((base >> 24) & 0xFF) as u8,
            access_byte,
            flags_limits: (flags & 0xF0)
                | (((limit >> 16) & 0x0F) as u8),
        }
    }

    const fn null_desp() -> Self {
        Self::init(0, 0, 0x00, 0x00)
    }

    const fn kernel_code() -> Self {
        Self::init(0, 0xFFFFF, 0x9B, 0xA0)
    }

    const fn kernel_data() -> Self {
        Self::init(0, 0xFFFFF, 0x93, 0xC0)
    }

    const fn user_code() -> Self {
        Self::init(0, 0xFFFFF, 0xFB, 0xA0)
    }

    const fn user_data() -> Self {
        Self::init(0, 0xFFFFF, 0xF3, 0xC0)
    }
}

#[repr(C, align(8))]
struct Gdt {
    null: GdtEntry,
    kernel_code: GdtEntry,
    kernel_data: GdtEntry,
    user_data: GdtEntry,
    user_code: GdtEntry,
}

const _: () = assert!(size_of::<Gdt>() == 40);

static GDT: Gdt = Gdt {
    null: GdtEntry::null_desp(),
    kernel_code: GdtEntry::kernel_code(),
    kernel_data: GdtEntry::kernel_data(),
    user_data: GdtEntry::user_data(),
    user_code: GdtEntry::user_code(),
};

pub unsafe fn init_gdt() {
    let gdt_ptr = GdtPointer {
        limit: (size_of::<Gdt>() - 1) as u16,
        base: &GDT as *const Gdt as u64,
    };

    unsafe {
        asm!(
            "lgdt [{}]",
            in(reg) &gdt_ptr,
            options(readonly, nostack, preserves_flags)
        );

        asm!(
            "push 0x08",
                "lea {tmp}, [rip + 2f]",
                "push {tmp}",
            "retfq",
            "2:",
            "mov ds, {data_sel:x}",
            "mov es, {data_sel:x}",
            "mov ss, {data_sel:x}",
            tmp = out(reg) _,
            data_sel = in(reg) 0x10u16,
            options(preserves_flags)
        );
    }
}