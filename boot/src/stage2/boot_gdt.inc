; The kernel requires GDT aligned to 8 bytes
align 8

boot_gdt_begin:

; needed for whatever backward compatibility reason (smh)
.null:
    global SEL_NULL
    SEL_NULL equ ($ - boot_gdt_begin)
    dq 0x0000_0000_0000_0000

;   base:           address base (32 bits)
;   limit:          address limit (20 bits + granularity flag to append 0xFFF)
;   access (code):  1 | ring | 1 | 1 | conforming*      | readable | 0
;   access (data):  1 | ring | 1 | 0 | invert direction | writable | 0
;   flag:           granularity | is 32-bit | is code and 64-bit | 0
;
;     * If not conforming, ring must be exact; else, higher priv levels (less ring number) are allowed

.code32:
    global SEL_CODE32
    SEL_CODE32 equ ($ - boot_gdt_begin)
    dw 0xFFFF               ; limit0
    dw 0x0000               ; base0
    db 0x00                 ; base1
    db 0b1_00_1_1_0_1_0     ; access (code)
    db (0b1100 << 4) | 0xF  ; flag | limit1
    db 0x00                 ; base2

.code64:
    global SEL_CODE64
    SEL_CODE64 equ ($ - boot_gdt_begin)
    dw 0xFFFF               ; limit0
    dw 0x0000               ; base0
    db 0x00                 ; base1
    db 0b1_00_1_1_0_1_0     ; access (code)
    db (0b1010 << 4) | 0xF  ; flag | limit1
    db 0x00                 ; base2

.data:
    global SEL_DATA
    SEL_DATA equ ($ - boot_gdt_begin)
    dw 0xFFFF               ; limit0
    dw 0x0000               ; base0
    db 0x00                 ; base1
    db 0b1_00_1_0_0_1_0     ; access (data)
    db (0b1100 << 4) | 0xF  ; flag | limit1
    db 0x00                 ; base2

; unreal mode
.code16:
    global SEL_CODE16
    SEL_CODE16 equ ($ - boot_gdt_begin)
    dw 0xFFFF               ; limit0
    dw 0x0000               ; base0
    db 0x00                 ; base1
    db 0b1_00_1_1_0_1_0     ; access (code)
    db (0b0000 << 4) | 0x0  ; flag | limit1
    db 0x00                 ; base2

boot_gdt_end:




; these not yet

;   base:           address base (16 bytes)
;   limit:          address limit (5 bytes + granularity flag to append 0xFFF)
;   access (sys):   1 | ring | 0 | type
;   flag:           granularity | is 32-bit | is code and 64-bit | 0

; .task_state64:
; .upper:
;     reserve dd 0x0000_0000
;     base3 dd tss
; .lower:

; gdt_end:



; tss:
