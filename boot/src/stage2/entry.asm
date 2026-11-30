%ifndef KERNEL_LBA_OFFSET
    %error "Kernel offset not provided!"
%endif

section .data16
%include "src/stage2/boot_gdt.inc"

str_entry db "Stage2 Loaded", 0x0

section .text16.entry
bits 16

global stage2_entry
stage2_entry:
    cli

    mov si, str_entry
    call print16

    movzx esp, sp ; kill the higher half

    ; struct GdtStruct { u16 size; u32 location; };
    sub sp, 6

    ; load pointers to the GDT struct
    mov ax, boot_gdt_end - boot_gdt_begin
    mov [esp], ax
    mov eax, boot_gdt_begin
    mov [esp+2], eax

    ; load gdt
    lgdt [esp]
    add sp, 6

    ; enable protmode
    mov eax, cr0
    or al, 1
    mov cr0, eax

    ; activate by farjump
    jmp SEL_CODE32:prot_entry



section .text16
bits 16

extern enter_prot, print16




section .data

%include "src/stage2/page_table.inc"

dq 0x12345678

; we don't need a large stack for bootloading
global stack
stack_bottom:
    times 1024 db 0
stack:

str_prot_entry db "Entered protected mode!", 0x0



section .text32
bits 32

extern print32, load_disk

prot_entry:
    mov ax, SEL_DATA
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax

    mov esp, stack
    mov ebp, stack

    push dword 1024
    push dword KERNEL_LBA_OFFSET
    push dword 0x200000
    call load_disk
    add esp, 12

    push str_prot_entry
    push 0
    call print32
    add esp, 8

    ; fill page table entries
    ; & set page map level 4 pointer
    call prep_paging
    mov cr3, eax

    ; enable PAE
    mov edx, cr4
    or edx, (1 << 5)
    mov cr4, edx

    ; set Long Mode Enable flag
    mov ecx, 0xC000_0080 ; it's an 8 not 0!!!
    rdmsr
    or eax, (1 << 8)
    wrmsr

    ; enable paging
    mov eax, cr0
    or eax, (1 << 31)
    mov cr0, eax

    mov ax, SEL_DATA
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax

    jmp SEL_CODE64:long_entry


PG_ADDR_MASK equ 0x000f_ffff_ffff_f000
PG_PRESENT equ 1 << 0
PG_READ_WRITE equ 1 << 1
PG_PAGE_SIZE equ 1 << 7

; u8* prep_paging()
prep_paging:
    ; PML4 points to PDPT
    mov eax, pml3
    or eax, PG_READ_WRITE | PG_PRESENT
    mov [pml4], eax
    
    ; PDPT points to PDT
    mov eax, pml2
    or eax, PG_READ_WRITE | PG_PRESENT
    mov [pml3], eax

    ; PDT should point to PT
    ; but just use a 2 MiB page and stop here
    mov eax, PG_PAGE_SIZE | PG_READ_WRITE | PG_PRESENT
    mov [pml2], eax

    ; map 2 gigs in higher half!
    mov eax, pml3_high
    or eax, PG_READ_WRITE | PG_PRESENT
    mov [pml4 + 8*511], eax

    mov eax, PG_PAGE_SIZE | PG_READ_WRITE | PG_PRESENT
    mov [pml3_high + 8*510], eax
    add eax, 1 << 30
    mov [pml3_high + 8*511], eax

    ; return pml4
    mov eax, pml4

    ret


section .data
str_long_entry db "I'm Long! Loading ELF...", 0
str_returned db "Noo you're not supposed to return!", 0

section .text64
bits 64

extern load_elf, print64

long_entry:
    mov rdi, 80
    mov rsi, str_long_entry
    call print64
    
    mov rdi, 0xffff_ffff_8020_0000
    mov rax, [rdi]
    
    call load_elf

    ; move stack
    mov rsp, 0xffff_ffff_8020_0000
    mov rbp, rsp

    ; here we go, leap of faith
    ; let's meet on the other side
    call rax

    mov rdi, 160
    mov rsi, str_returned
    call print64

    hlt