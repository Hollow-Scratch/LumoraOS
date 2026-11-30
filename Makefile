MAKEFLAGS += --warn-undefined-variables

.DEFAULT_GOAL := all

# Project configuration
ARCH := x86_64
NAME := LumoraOS
TARGET := x86_64.json

# Paths
KERNEL := target/x86_64/debug/$(NAME)
ISO_DIR := iso
ISO := $(NAME).iso

# Limine configuration
LIMINE_DIR := limine-binary
LIMINE_ARCHIVE := limine-binary.tar.gz
LIMINE_URL := https://github.com/Limine-Bootloader/Limine/releases/latest/download/limine-binary.tar.gz

# OVMF configuration
# OVMF configuration
OVMF_CODE ?= /usr/share/edk2/x64/OVMF_CODE.4m.fd
OVMF_VARS := OVMF_VARS.fd
OVMF_VARS_TEMPLATE ?= /usr/share/edk2/x64/OVMF_VARS.4m.fd


# QEMU configuration
QEMU := qemu-system-x86_64
QEMU_FLAGS := -machine q35 \
              -m 512M \
              -serial stdio \
              -no-reboot -no-shutdown \
              -drive if=pflash,format=raw,readonly=on,file=$(OVMF_CODE) \
              -drive if=pflash,format=raw,file=$(OVMF_VARS) \
              -d int,cpu_reset,guest_errors \
              -D qemu.log

.PHONY: all build iso run clean distclean limine_src

all: iso

# Download and prepare Limine
$(LIMINE_DIR)/limine:
	curl -fL $(LIMINE_URL) -o $(LIMINE_ARCHIVE)
	tar -xf $(LIMINE_ARCHIVE)
	$(MAKE) -C $(LIMINE_DIR)
	rm -f $(LIMINE_ARCHIVE)

limine_src: $(LIMINE_DIR)/limine

# Compile the Rust kernel
build:
	cargo build -Zjson-target-spec  --target $(TARGET)

# Generate bootable ISO
iso: build limine_src
	mkdir -p $(ISO_DIR)/boot/limine
	mkdir -p $(ISO_DIR)/EFI/BOOT

	cp $(KERNEL) $(ISO_DIR)/boot/
	cp limine.conf $(ISO_DIR)/boot/limine/

	cp $(LIMINE_DIR)/limine-bios.sys \
	   $(LIMINE_DIR)/limine-bios-cd.bin \
	   $(LIMINE_DIR)/limine-uefi-cd.bin \
	   $(ISO_DIR)/boot/limine/

	cp $(LIMINE_DIR)/BOOTX64.EFI \
	   $(ISO_DIR)/EFI/BOOT/

	xorriso -as mkisofs \
		-R -r -J \
		-b boot/limine/limine-bios-cd.bin \
		-no-emul-boot \
		-boot-load-size 4 \
		-boot-info-table \
		--efi-boot boot/limine/limine-uefi-cd.bin \
		-efi-boot-part \
		--efi-boot-image \
		--protective-msdos-label \
		-V "$(NAME)" \
		-o $(ISO) \
		$(ISO_DIR)

	$(LIMINE_DIR)/limine bios-install $(ISO)

$(OVMF_VARS):
	cp $(OVMF_VARS_TEMPLATE) $(OVMF_VARS)


# Boot inside QEMU
run: iso $(OVMF_VARS)
	$(QEMU) $(QEMU_FLAGS) -cdrom $(ISO)

# Remove build artifacts
clean:
	cargo clean
	rm -rf $(ISO_DIR)
	rm -f $(ISO)

# Remove build artifacts and Limine
distclean: clean
	rm -rf $(LIMINE_DIR)
	rm -f $(LIMINE_ARCHIVE)
	rm -f $(OVMF_VARS)
	rm -f qemu.log