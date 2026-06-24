// embedded (default): no_std, no_main
// test mode:          std,  provides main
#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
mod embedded {
    use core::ptr;

    use cortex_m_rt::entry;
    #[allow(unused_imports)]
    use panic_halt as _;

    // GPIO base addresses (mspm0g350x.h)
    const GPIOA_BASE: u32 = 0x400A_0000;
    const GPIOB_BASE: u32 = 0x400A_2000;

    // GPIO GPRCM registers (hw_gpio.h: GPRCM at offset 0x800)
    const GPIOA_PWREN: u32  = GPIOA_BASE + 0x800;  // GPRCM.PWREN
    const GPIOA_RSTCTL: u32 = GPIOA_BASE + 0x804;  // GPRCM.RSTCTL
    const GPIOB_PWREN: u32  = GPIOB_BASE + 0x800;
    const GPIOB_RSTCTL: u32 = GPIOB_BASE + 0x804;

    // GPIO data registers (hw_gpio.h struct layout)
    const GPIOB_DOUTSET31_0: u32 = GPIOB_BASE + 0x1290;  // Set bits
    const GPIOB_DOUTCLR31_0: u32 = GPIOB_BASE + 0x12A0;  // Clear bits
    const GPIOB_DOUTTGL31_0: u32 = GPIOB_BASE + 0x12B0;  // Toggle bits
    const GPIOB_DOESET31_0: u32  = GPIOB_BASE + 0x12D0;  // Output enable set

    // IOMUX base (mspm0g350x.h: IOMUX_BASE = 0x40428000)
    const IOMUX_BASE: u32 = 0x4042_8000;
    // PINCM array starts at offset 0x04, enum values from mspm0g350x.h:
    //   IOMUX_PINCM26 = (25) -> GPIOB.9 (LED)
    const IOMUX_PINCM26: u32 = IOMUX_BASE + 0x04 + (25 * 4);

    // LED is active-low on GPIOB.9 (ti_msp_dl_config.h: LED_PORT=GPIOB, LED_PIN_0_PIN=PIN_9)
    const PB9_BIT: u32 = 0x0000_0200;  // BIT9

    // GPRCM key values (hw_gpio.h)
    const PWREN_KEY_ENABLE: u32  = 0x2600_0001;  // KEY=0x26 | ENABLE=1
    const RSTCTL_KEY_ASSERT: u32 = 0xB100_0003;  // KEY=0xB1 | STKYCLR | ASSERT

    // IOMUX PINCM register values (hw_iomux.h)
    const PINCM_GPIO_OUTPUT: u32 = 0x0000_0081;  // PC=connected(0x80) | PF=GPIO(0x01)

    unsafe fn write_reg(addr: u32, val: u32) {
        ptr::write_volatile(addr as *mut u32, val);
    }

    fn delay(cycles: u32) {
        for _ in 0..cycles {
            cortex_m::asm::nop();
        }
    }

    #[entry]
    fn main() -> ! {
        unsafe {
            // 1. Reset GPIO peripherals (must do before enabling power)
            write_reg(GPIOA_RSTCTL, RSTCTL_KEY_ASSERT);
            write_reg(GPIOB_RSTCTL, RSTCTL_KEY_ASSERT);

            // 2. Enable GPIO power
            write_reg(GPIOA_PWREN, PWREN_KEY_ENABLE);
            write_reg(GPIOB_PWREN, PWREN_KEY_ENABLE);
            delay(16);

            // 3. Configure IOMUX PINCM26 for PB9 as GPIO output
            write_reg(IOMUX_PINCM26, PINCM_GPIO_OUTPUT);

            // 4. Set PB9 output low initially (LED on = active low)
            write_reg(GPIOB_DOUTCLR31_0, PB9_BIT);

            // 5. Enable PB9 as output
            write_reg(GPIOB_DOESET31_0, PB9_BIT);
        }

        loop {
            // LED on (active low: clear pin = LED on)
            unsafe { write_reg(GPIOB_DOUTCLR31_0, PB9_BIT); }
            delay(500_000);

            // LED off (active low: set pin = LED off)
            unsafe { write_reg(GPIOB_DOUTSET31_0, PB9_BIT); }
            delay(500_000);
        }
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
