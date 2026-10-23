%define UNREAL_BUF_ES 0x5000
%define UNREAL_BUF_BX 0x0000

%define NUMBER_OF_HEADS 16
%define SECTORS_PER_TRACK 63

section .data16
extern SEL_CODE16, SEL_CODE32

str_unreal db 0xA, 0xD, 0xA, 0xD, "Hey we're back to 16 bits!", 0xA, 0xD, 0x0
str_fail_size_too_large db "Requrested LBA offset too large! Halting.", 0xA, 0xD, 0x0
str_fail_bios_ah_nonzero db "Frick!!! BIOS call failed! Halting.", 0xA, 0xD, 0x0

str_hit db "Boundary hit!", 0xA, 0xD, 0x0


section .text32
bits 32

extern print32
global load_disk

; void load_disk(u8* dest, u32 src_lba, u32 cnt)
load_disk:
    push ebp
    mov ebp, esp

    ; save seg
    ; segment registers are aligned to 32 bits when pushed, even though they are 16 bits
    push ds 
    push es
    push fs
    push gs

    ; transition to 16-bit protmode
    jmp SEL_CODE16:unreal_load

.end:
    ; recover seg
    pop gs
    pop fs
    pop es
    pop ds

    pop ebp
    ret

section .text16
bits 16

extern print16, itoa16


global unreal_load
unreal_load:
    ; enter unreal mode
    mov eax, cr0
    and al, ~1
    mov cr0, eax

    jmp 0:.unreal

.unreal:
    ; now address acts as 16*seg + (32-bit addr)
    mov ax, 0
    mov ds, ax
    mov es, ax
    mov fs, ax
    mov gs, ax
    mov ss, ax

    mov si, str_unreal
    call print16

    push ebx
    push esi
    push edi

    mov ebx, [ebp+8]    ; destination
    mov esi, [ebp+12]   ; LBA source
    mov edi, [ebp+16]   ; LBA cnt

    ; last two arguments don't change
    push dword NUMBER_OF_HEADS
    push dword SECTORS_PER_TRACK
    
.loop_load:
    ; load at most 127 sectors at a time
    cmp edi, 127

    jle .max_lte
.max_gt:
    mov eax, 127
    jmp .max_endif
.max_lte:
    mov eax, edi
.max_endif:

    push ebx
    mov ebx, SECTORS_PER_TRACK * NUMBER_OF_HEADS

    ; ecx = final LBA
    lea ecx, [esi + eax]
    dec ecx     ; end-exclusive to inclusive

    ; first LBA's cylinder to stack
    mov eax, esi
    xor edx, edx
    div ebx
    push eax

    ; last LBA's cylinder to edx
    mov eax, ecx
    xor edx, edx
    div ebx
    mov edx, eax

    ; pop stack and compare eax == edx
    pop eax
    cmp eax, edx

    je .border_endif
.border_hit:
    ; cylinder boundary hit
    ; set ecx = (eax+1) * (SECTORS_PER_TRACK * NUMBER_OF_HEADS) - 1


    add eax, 1
    mul ebx
    lea ecx, [eax-1]
    

%define MOONG_TAENG_I
%ifdef MOONG_TAENG_I
    ; debug
    push edx
    push eax
    push edi

    mov edi, 0x3000

    mov eax, esi
    call itoa16
    mov edx, edi

    add edi, eax
    mov byte [edi], 0x20
    inc edi
    
    lea eax, [ecx]
    call itoa16
    mov word [edi+eax], 0x0D0A
    mov edi, edx
    
    push si
    mov si, di
    call print16
    pop si

    pop edi
    pop eax
    pop edx
%endif
    
.border_endif:

    pop ebx

    lea eax, [ecx+1]
    sub eax, esi

    ; void call_bios(u8* dest, u32 lba, u32 cnt, u32 sectors_per_track, u32 number_of_heads)
    push eax
    push esi
    push ebx
    
    add esi, eax    ; update LBA offset
    sub edi, eax    ; update left sectors

    shl eax, 9      ; sector count to bytes
    add ebx, eax    ; update dest
    
    call call_bios
    add esp, 12

    ; push esi
    ; mov esi, str_loading
    ; call print16
    ; pop esi

    ; if more to load, keep going
    test edi, edi
    jnz .loop_load

; LOOP END

    add esp, 8  ; fixed arguments

    pop edi
    pop esi
    pop ebx

    ; exit unreal mode
    mov eax, cr0
    or al, 1
    mov cr0, eax

    jmp SEL_CODE32:load_disk.end

; void call_bios(u8* dest, u32 lba, u32 cnt, u32 sectors_per_track, u32 number_of_heads)
; pointer size 32
call_bios:
    mov eax, [esp+6]
    xor edx, edx

    div dword [esp+14]
    mov cl, dl

    add cl, 1               ; sector = remainder + 1
    
    ; careful!!!
    ; only supports cylinder <= 255
    xor edx, edx
    div dword [esp+18]
    cmp eax, 256 ; if it doesn't fit in a single byte, halt
    jl .size_ok

    mov si, str_fail_size_too_large
    jmp .halt_error

.size_ok:
    mov dh, dl              ; cylinder
    mov ch, al              ; head

    mov al, [esp+10]        ; sector count
    mov ah, 02h             ; command       Disk Load
    mov dl, 0x80            ; drive number  0x80 for the C drive
    
    push bx ; callee preserved
    push es ; definitely not a good idea to overwrite

    push ax ; contains al and ah
    mov ax, UNREAL_BUF_ES
    mov es, ax              ; destination   [es:  ] (imm cannot be moved to es)
    pop ax

    mov bx, UNREAL_BUF_BX   ; destination   [  :bx]

    int 13h                 ; Go!
    test ah, ah
    jz .bios_ok

    mov si, str_fail_bios_ah_nonzero
    jmp .halt_error

.bios_ok:
    pop es
    pop bx

    ; callee preserved
    push esi
    push edi

    mov esi, (UNREAL_BUF_ES << 4) + UNREAL_BUF_BX
    mov edi, [esp+10]

    ; sectors to bytes
    mov ecx, [esp+18]
    shl ecx, 9
    
    ; loop while edi < ecx
    add ecx, edi

.loop_transfer:
    ; note: cannot use lodsd/stosd because of 16-bit code messing with 16-bit addresses >:(
    mov eax, [esi]
    mov [edi], eax
    add esi, 4
    add edi, 4
    
    cmp edi, ecx
    jl .loop_transfer


    pop edi
    pop esi

    ret

.halt_error:
    call print16
    jmp $
