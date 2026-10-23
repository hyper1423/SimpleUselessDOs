section .text16
bits 16
global print16, itoa16

; void print16(char* si): Print a null-terminated string si
print16:
    push ax
    push bx
    push bp
    
    mov ah, 0Eh

.loop:
    lodsb
    test al, al
    je .loop_end
    int 10h
    jmp .loop

.loop_end:
    pop bp
    pop bx
    pop ax
    ret

; void itoa16(char* edi, int eax): Convert eax to string and save at edi
itoa16:
    test eax, eax
    jnz .nz

    ; early return when zero
    mov byte [edi], '0'
    mov byte [edi+1], 0
    
    mov eax, 1
    ret

.nz:
    push ecx
    push edx
    push edi

    ; base-10
    mov ecx, 10

.loop_div:
    ; div by 10
    xor edx, edx
    div ecx

    ; add '0' to the remainder to convert to ASCII, and store
    add dl, '0'
    mov [edi], dl
    inc edi

    ; break if eax == 0
    test eax, eax
    jnz .loop_div


    ; null terminator at one-past-the-last
    mov byte [edi], 0
    mov ecx, [esp]

    mov eax, edi
    sub eax, ecx
    push eax ; return value: length

    dec edi ; make inclusive

.loop_rev:
    ; ecx starts at the beginning, edi starts at the end (inclusive)
    ; two pointers my beloved

    ; juggling
    mov al, [ecx]
    mov dl, [edi]
    mov [ecx], dl
    mov [edi], al

    ; break if ecx and edi met
    inc ecx
    dec edi
    cmp ecx, edi
    jl .loop_rev

    pop eax

    ; cleanup and return
    pop edi
    pop edx
    pop ecx
    ret

section .text32
bits 32
global print32

%define VGA_ADDR 0xB8000
%define I_LIKE_THIS_COLOR 0x1F

; void print32(u32 var0, u8* var1): Print a null-terminated string var1 at VGA offset var0
print32:
    push ebp
    mov ebp, esp
    
    push esi
    push edi

    mov edi, [ebp+8]
    lea edi, [2*edi + VGA_ADDR]
    mov esi, [ebp+12]

    mov ah, I_LIKE_THIS_COLOR
.loop:
    lodsb
    test al, al
    jz .loop_end

    stosw
    jmp .loop

.loop_end:

    pop edi
    pop esi

    pop ebp
    ret

section .text64
bits 64
global print64, itoa64

; u64 print64(u64 rdi, u8* rsi): Print a null-terminated string rsi at VGA offset rdi
; returns how many chars were written (excluding \0)
print64:
    mov rcx, rsi
    lea rdi, [2*edi + VGA_ADDR]

    mov ah, I_LIKE_THIS_COLOR
.loop:
    lodsb
    test al, al
    jz .loop_end

    stosw
    jmp .loop

.loop_end:
    lea rax, [rsi-1]
    sub rax, rcx
    ret


; void itoa64(char* rdi, u64 rsi): Convert esi to string and save at edi
itoa64:
    test rsi, rsi
    jnz .nz

    ; early return when zero
    mov byte [rdi], '0'
    mov byte [rdi+1], 0
    
    mov rax, 1
    ret

.nz:
    ; init loop counters
    mov rcx, rdi
    mov rax, rsi

    ; base-10
    mov r8, 10

.loop_div:
    ; div by 10
    xor rdx, rdx
    div r8

    ; add '0' to the remainder to convert to ASCII, and store
    add dl, '0'
    mov [rcx], dl
    inc rcx

    ; break if rax == 0
    test rax, rax
    jnz .loop_div

    ; calculate return value
    mov rax, rcx
    sub rax, rdi

    ; null terminator at one-past-the-last
    mov byte [rcx], 0
    dec rcx ; make inclusive
    mov rdx, rdi

.loop_rev:
    ; rdx starts at the beginning, rcx starts at the end (inclusive)
    ; two pointers my beloved

    ; juggling
    mov r8b, [rcx]
    mov r9b, [rdx]
    mov [rcx], r9b
    mov [rdx], r8b

    ; break if rdx and rcx met
    inc rdx
    dec rcx
    cmp rdx, rcx
    jl .loop_rev

    ; return
    ret