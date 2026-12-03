# SimpleUselessDOs
언젠가 다만들겠죠 아마?

## TODO list

### Bootloader
- [x] Booting
- [x] Load kernel from disk
- [x] Parse ELF and jump

### Kernel
- [x] VGA setup
  - [x] Formatting & scrolling
  - [x] `stdout` and logging
- [ ] Per-CPU storage
  - [x] IDTR, GDTR
  - [ ] Actual GS storage
- [ ] Interrupts
  - [x] IDT rework
  - [x] PS/2 keyboard
- [ ] `stdin`
- [ ] GDT rework
- [ ] Memory allocator
- [ ] Shell
- [ ] Task scheduling
- [ ] Maybe ARM support later

