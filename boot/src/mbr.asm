%ifndef STAGE2_SECTORS
    %error "Stage 2 size not provided!"
%endif

%define STAGE2_ADDR 0x7E00

bits 16
org 0x7c00 ; where this file is placed at

start:
    jmp 0:.segfix           ; in case the code segment isn't 0 for some reason
.segfix:
    ; interrupts die!!
    cli

    ; stack init
    mov ax, 0
    mov ss, ax
    mov sp, start
    mov bp, start

    mov si, hello
    call print

    ; load stage2
    mov ax, 0
    mov es, ax              ; destination   [es:  ] (imm cannot be moved to es)
    mov bx, STAGE2_ADDR     ; destination   [  :bx]
    mov al, STAGE2_SECTORS  ; sector count  1..=127 (commandline flag)
    mov ch, 0               ; cylinder      0..=1023
    mov dh, 0               ; head          0..=15
    mov cl, 2               ; sector        1..=63
    mov dl, 0x80            ; drive number  0x80 for the C drive
    mov ah, 02h             ; command       Disk Load
    int 13h
    
    ; jumpy
    jmp STAGE2_ADDR


; void print(char* si): Print a null-terminated string at si
print:
    push ax
    push bx
    push bp
    
    mov ah, 0Eh

.loop:
    lodsb
    test al, al
    jz .loop_end

    int 10h
    jmp .loop

.loop_end:
    pop bp
    pop bx
    pop ax
    ret

hello db "Booted from MBR", 0xA, 0xD, 0

times 440 - ($-$$) db 0
times 510 - ($-$$) db 0
dw 0xAA55
