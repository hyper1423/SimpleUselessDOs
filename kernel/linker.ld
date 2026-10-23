ENTRY(_start)

SECTIONS {
    . = 0xFFFFFFFF81000000;

    .text : {
        *(.text);
    }

    .data : {
        *(.data);
    }

    .rodata : {
        *(.rodata);
    }

    .bss : {
        *(COMMON);
        *(.bss);
    }
}

OUTPUT_FORMAT(elf64-x86-64)