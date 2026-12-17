pub mod io;

use crate::{arch, drivers::{self, ps2::keyboard::Ps2Keyboard, vga::{VgaTextMode, VgaTty}}, io::{Write as _, buffer::BufWriter, log, scancode::KeyReader}, leak_to_static, utils::{mem::FixedArc, sync::{LockGuard, SpinLazyLock, SpinLock, SpinOnceLock}}};

static STDOUT_DEVICE: SpinLazyLock<SpinLock<VgaTty>> = SpinLazyLock::new(|| {
    drivers::vga::init();
    SpinLock::new(VgaTty::new(VgaTextMode::take().expect("VGA stolen??")))
});

pub fn stdout_device() -> VgaTty {
    // leak_to_static!(LockGuard<'static, VgaTty>, STDOUT_DEVICE.lock())
    // FixedArc::from_raw()
    
    drivers::vga::init();
    VgaTty::new(VgaTextMode::take().expect("VGA stolen??"))
}

pub fn stdout_unlocked() -> *mut VgaTty {
    &raw mut drivers::vga::TTY_UNLOCKED
}

pub fn init() -> arch::current::ArchState {
    let state = arch::current::init();
    drivers::pic::init();
    unsafe { drivers::pic::PIC.lock().remap(32, 40); }

    drivers::ps2::init();

    static KEYBOARD_STATE: SpinLock<Ps2Keyboard> = SpinLock::new(Ps2Keyboard::new());
    static SCANCODE_READER: SpinLock<KeyReader> = SpinLock::new(KeyReader::new());
    static WRITER: SpinOnceLock<SpinLock<BufWriter>> = SpinOnceLock::new();
    let (writer, reader) = crate::io::buffer::new_stream();
    WRITER.set(SpinLock::new(writer)).unwrap();

    drivers::pic::get_irq_table()[0].replace(|_| {});
    drivers::pic::get_irq_table()[1].replace(|_| {
        let Some(key) = KEYBOARD_STATE.lock().read_key() else { return };

        let Some(ch) = SCANCODE_READER.lock().consume(key) else { return; };
        let mut buf = [0u8; 4];

        // SAFETY: we just init WRITER before
        unsafe { WRITER.get_unchecked() }.lock().write(ch.encode_utf8(&mut buf).as_bytes()).expect("Write failed");
    });

    extern crate alloc;
    crate::io::set_stdin(alloc::boxed::Box::new(reader));
    drivers::pic::attach_interrupts();

    unsafe { arch::current::current_cpu().enable_irq(); }
    state
}

pub fn test() {
    arch::current::test();
}