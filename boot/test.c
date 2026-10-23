int _start() {
    volatile short* vga = (short*) 0xffffffff800b8000;

    vga[400] = 'A' | ((0b00001111) << 8);

    __asm__("hlt");
    return 0;
}