#![no_std]
#![no_main]

use core::panic::PanicInfo;

use n1100_arch::Arch;
use n1100_drivers::buzzer::MonoBuzzer;
use n1100_drivers::flash::NorFlashMmio;
use n1100_drivers::gsm::{GsmBand, GsmModem};
use n1100_drivers::keypad::KeypadMatrix;
use n1100_drivers::mono_lcd::MonoLcdController;
use n1100_drivers::pmu::PmuDriver;
use n1100_drivers::torch::TorchDriver;
use n1100_kernel::irq::KernelEvent;
use n1100_os::N1100Os;

static mut KERNEL_OS: N1100Os = N1100Os::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = MonoLcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let mut modem = GsmModem::new();
    let pmu = PmuDriver::new();

    unsafe {
        lcd.init();
        modem.init(GsmBand::Gsm900_1800);
        let _ = modem.read_sim_hardware();
    }

    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    let _ = os.fs.load_from_flash(&flash);
    os.boot();

    unsafe {
        lcd.flush(&os.fb);
    }

    loop {
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = os.events.push(KernelEvent::Key(ke));
        }
        unsafe {
            os.battery.charging = pmu.is_charging();
        }

        let _ = os.events.push(KernelEvent::Tick(10));
        while let Some(ev) = os.events.pop() {
            os.dispatch_event(ev);
        }

        os.render();
        unsafe {
            lcd.set_backlight(os.timer.backlight_on);
            lcd.flush(&os.fb);
            TorchDriver::flush_to_hardware(&os.torch);
            MonoBuzzer::flush_to_hardware(&os.buzzer);
        }

        Arch::halt_wait_irq();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
