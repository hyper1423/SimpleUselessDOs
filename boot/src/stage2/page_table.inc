align 4096
pml4:
    times 512 dq 0x0000_0000_0000_0000

align 4096
pml3:
    times 512 dq 0x0000_0000_0000_0000

align 4096
pml2:
    times 512 dq 0x0000_0000_0000_0000

align 4096
pml3_high:
    times 512 dq 0x0000_0000_0000_0000
