BINS = src/mbr.bin src/stage2/stage2.bin
ASMFLAGS = -i./src/
QEMUFLAGS = -d int -no-reboot -M smm=off

KERNEL_LBA_OFFSET = 2048

image.bin: $(BINS)
	dd bs=512 if=src/mbr.bin of=$@
	dd bs=512 if=src/stage2/stage2.bin seek=1 of=$@
	dd bs=512 if=deadbeef seek=2048 of=$@




# src/

src/mbr.bin: src/mbr.asm src/stage2/stage2.bin
	nasm $(ASMFLAGS) -f bin $< -dSTAGE2_SECTORS=$$(python3 calc_stage2_size.py src/stage2/stage2.bin) -o $@



# src/stage2/
STAGE2_OBJS = src/stage2/entry.o src/stage2/load_disk.o src/stage2/print.o src/stage2/load_elf.o
STAGE2_LD_SCRIPT = src/stage2/stage2.ld

src/stage2/entry.o: src/stage2/entry.asm
	nasm $(ASMFLAGS) -f elf64 $< -dKERNEL_LBA_OFFSET=$(KERNEL_LBA_OFFSET) -o $@

src/stage2/stage2.bin: $(STAGE2_OBJS)
	ld -T $(STAGE2_LD_SCRIPT) -Map=link.map $^ -o $@
src/stage2/stage2.bin: .EXTRA_PREREQS = $(STAGE2_LD_SCRIPT)



%.o: %.asm
	nasm $(ASMFLAGS) -f elf64 $< -o $@

run: image.bin
	qemu-system-x86_64 $(QEMUFLAGS) -drive format=raw,file=image.bin

clean:
	rm -f *.bin $(BINS)
	rm -f $(STAGE2_OBJS)
