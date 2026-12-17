section .data
str_load_elf_halt db "Invalid ELF! Halting. Stage: "
str_load_elf_halt_stage dq 0x0000000000000000

section .text64
bits 64

extern print64, itoa64

%include "src/stage2/elf_header.inc"

global load_elf
; u8* load_elf(u8* rdi): load ELF at rdi and return the entry point at rax
load_elf:
    push rbx
    mov rbx, rdi

    mov r11, 0  ; current load stage for debugging

    ; ELF magic
    mov eax, [rbx + e_ident + EI_MAG]
    cmp eax, 0x464c457f
    jne .halt
    inc r11

    ; 1 = 32-bit, 2 = 64-bit 
    mov al, [rbx + e_ident + EI_CLASS]
    cmp al, 2
    jne .halt
    inc r11

    ; 1 = little endian, 2 = big endian
    mov al, [rbx + e_ident + EI_DATA]
    cmp al, 1
    jne .halt
    inc r11

    ; ELF version, always 1
    mov al, [rbx + e_ident + EI_VERSION]
    cmp al, 1
    jne .halt
    inc r11

    ; ELF type, either ET_EXEC=2 or ET_DYN=3 (pie)
    mov al, [rbx + e_type]
    sub al, 2
    cmp al, 1
    ja .halt
    inc r11

    ; push entry point as later return value
    mov rax, [rbx + e_entry]
    push rax
    
    ; program headers
    movzx r8, word [rbx + e_phentsize]
    movzx r9, word [rbx + e_phnum]

    ; move to PH table
    add rdi, [rbx + e_phoff]

    mov r11, 100

; while (r9 > 0)
; rdi is the current program header
.loop_ph:
    ; switch depending on type
    mov eax, [rdi + p_type]

    ; PT_NULL
    cmp eax, 0
    je .loop_ph.continue

    ; PT_LOAD
    cmp eax, 1
    je .loop_ph.load

    ; PT_NOTE
    cmp eax, 4
    je .loop_ph.continue

    ; PT_PHDR
    cmp eax, 6
    je .loop_ph.continue

    ; compiler specific
    cmp eax, 8
    jge .loop_ph.continue

    ; anything else is unsupported
    add r11d, eax
    jmp .halt

.loop_ph.load:
    ; flags albbano

    mov rsi, rbx
    add rsi, [rdi + p_offset]
    mov rdx, [rdi + p_vaddr]

    mov rcx, [rdi + p_filesz]

; for (rcx; rcx > 8; rcx -= 8)
    cmp rcx, 8
    jg .loop_ph.load.transfer.end ; if <8 bytes to load, skip the bulk load
.loop_ph.load.transfer:
    ; [rsi] -> [rdx]
    mov rax, [rsi]
    mov [rdx], rax

    ; increment
    add rsi, 8
    add rdx, 8

    sub rcx, 8
    cmp rcx, 8
    jge .loop_ph.load.transfer
.loop_ph.load.transfer.end:
    
; for (rcx; rcx > 0; rcx--)
    test rcx, rcx
    jz .loop_ph.load.transfer2.end ; if no bytes to load, skip
.loop_ph.load.transfer2:
    mov al, [rsi]
    mov [rdx], al

    inc rsi
    inc rdx

    dec rcx
    jnz .loop_ph.load.transfer2
.loop_ph.load.transfer2.end:

    ; zero fill the remaining (p_memsz - p_filesz) bytes
    mov rcx, [rdi + p_memsz]
    sub rcx, [rdi + p_filesz]
    ; hlt

    mov al, 0
    push rdi
    mov rdi, rdx
    rep stosb
    pop rdi

.loop_ph.continue:
    inc r11
    add rdi, r8
    dec r9
    jnz .loop_ph
    



    ; return entry point
    pop rax

    pop rbx
    ret

.halt:
    mov rdi, str_load_elf_halt_stage
    mov rsi, r11
    call itoa64

    mov rdi, 160
    mov rsi, str_load_elf_halt
    call print64

    hlt
