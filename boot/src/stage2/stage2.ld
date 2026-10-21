ENTRY(stage2_entry)

SECTIONS {
    . = 0x7E00;

    /* at the very top due to addressing issues */
    .text16 : {
        KEEP(*(.text16.entry))
        *(.text16);
    }
    .data16 : {
        *(.data16);
    }

    .text : {
        *(.text32);
        *(.text64);
    }

    .data : {
        *(.data);
    }

    .rodata : {
        *(.rodata);
    }

    /* BSS doesn't really make sense here */
    /* .bss : {
        *(COMMON);
        *(.bss);
    } */
}

OUTPUT_FORMAT(binary)