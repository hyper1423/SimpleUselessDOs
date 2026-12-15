TARGET_ARCH = x86_64-unknown-none

KERNEL_LBA_OFFSET = 2048

BOOT_BIN = boot/boot.bin
KERNEL_ELF = kernel/target/$(TARGET_ARCH)/debug/sudo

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
QEMU_ACCEL = -accel kvm		# ㅡㅡㅡㅡㅡ『퀘무 악셀』
QEMU_ACCEL = 

run: image.bin
	qemu-system-x86_64 $(QEMUFLAGS) -drive format=raw,file=image.bin $(QEMU_ACCEL)

debug: image.bin
	nohup qemu-system-x86_64 -s -S $(QEMUFLAGS) -drive format=raw,file=image.bin > qemu.log &
	gdb $(KERNEL_ELF) --tui -q -ex="target remote localhost:1234" -ex="winheight src 4" -ex="b main.rs:33"

clean:
	make -C boot clean
	cd kernel && cargo clean
	rm image.bin