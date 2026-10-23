TARGET_ARCH = x86_64-unknown-none

KERNEL_LBA_OFFSET = 2048

BOOT_BIN = boot/boot.bin
KERNEL_ELF = kernel/target/$(TARGET_ARCH)/debug/kernel

# 16 cylinder disk
IMAGE_SIZE = $$((512 * 63 * 16 * 16))
# RUSTFLAGS = -C link-args=--no-pie

.PHONY: FORCE run clean

image.bin: $(BOOT_BIN) $(KERNEL_ELF)
	cp $(BOOT_BIN) $@
	dd bs=512 if=$(KERNEL_ELF) seek=$(KERNEL_LBA_OFFSET) of=$@ conv=notrunc
	truncate -s $(IMAGE_SIZE) $@

$(BOOT_BIN): FORCE
	$(MAKE) -C boot KERNEL_LBA_OFFSET=$(KERNEL_LBA_OFFSET)

$(KERNEL_ELF): FORCE
	cd kernel && cargo build --target=$(TARGET_ARCH)


QEMUFLAGS = -d int -no-reboot -no-shutdown -M smm=off

run: image.bin
	qemu-system-x86_64 $(QEMUFLAGS) -drive format=raw,file=image.bin

clean:
	make -C boot clean
	cargo clean --manifest-path=kernel/Cargo.toml
	rm image.bin