use esp_idf_hal::gpio::{Output, PinDriver};
use esp_idf_hal::peripherals::Peripherals;

struct SevenSegment<'a> {
    seg_a: PinDriver<'a, Output>,
    seg_b: PinDriver<'a, Output>,
    seg_c: PinDriver<'a, Output>,
    seg_d: PinDriver<'a, Output>,
    seg_e: PinDriver<'a, Output>,
    seg_f: PinDriver<'a, Output>,
    seg_g: PinDriver<'a, Output>,
    seg_dp: PinDriver<'a, Output>,
}

impl<'a> SevenSegment<'a> {
    fn new(
        seg_a: PinDriver<'a, Output>,
        seg_b: PinDriver<'a, Output>,
        seg_c: PinDriver<'a, Output>,
        seg_d: PinDriver<'a, Output>,
        seg_e: PinDriver<'a, Output>,
        seg_f: PinDriver<'a, Output>,
        seg_g: PinDriver<'a, Output>,
        seg_dp: PinDriver<'a, Output>,
    ) -> Self {
        SevenSegment {
            seg_a,
            seg_b,
            seg_c,
            seg_d,
            seg_e,
            seg_f,
            seg_g,
            seg_dp,
        }
    }

    fn trigger_on(&mut self, mask: u8) -> anyhow::Result<()> {
        if (mask & 128) >> 7 != 0 {
            self.seg_dp.set_high()?;
        }

        if (mask & 64) >> 6 != 0 {
            self.seg_a.set_high()?;
        }

        if (mask & 32) >> 5 != 0 {
            self.seg_b.set_high()?;
        }

        if (mask & 16) >> 4 != 0 {
            self.seg_c.set_high()?;
        }

        if (mask & 8) >> 3 != 0 {
            self.seg_d.set_high()?;
        }

        if (mask & 4) >> 2 != 0 {
            self.seg_e.set_high()?;
        }

        if (mask & 2) >> 1 != 0 {
            self.seg_f.set_high()?;
        }

        if (mask & 1) != 0 {
            self.seg_g.set_high()?;
        }

        Ok(())
    }
    fn trigger_off(&mut self, mask: u8) -> anyhow::Result<()> {
        self.seg_dp.set_low()?;
        self.seg_a.set_low()?;
        self.seg_b.set_low()?;
        self.seg_c.set_low()?;
        self.seg_d.set_low()?;
        self.seg_e.set_low()?;
        self.seg_f.set_low()?;
        self.seg_g.set_low()?;

        Ok(())
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();

    let seg_a: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio4)?;
    let seg_b: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio5)?;
    let seg_c: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio13)?;
    let seg_d: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio14)?;
    let seg_e: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio15)?;
    let seg_f: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio16)?;
    let seg_g: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio17)?;
    let seg_dp: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio18)?;

    let mut sev_seg = SevenSegment::new(seg_a, seg_b, seg_c, seg_d, seg_e, seg_f, seg_g, seg_dp);

    let mut digits_pin = vec![
        PinDriver::output(peripherals.pins.gpio19)?,
        PinDriver::output(peripherals.pins.gpio21)?,
        PinDriver::output(peripherals.pins.gpio22)?,
    ];

    let mut counter: u16 = 8;

    loop {
        let masks = get_number_masks(counter);

        let full_durations: u64 = 1000;
        let sleep_duration: u64 = 1;

        let reps: u64 = full_durations / sleep_duration / 3;

        for _ in 1..reps {
            for (index, digit) in digits_pin.iter_mut().enumerate() {
                digit.set_low()?;
                sev_seg.trigger_off(masks[index])?;
            }

            for (index, digit) in digits_pin.iter_mut().enumerate() {
                sev_seg.trigger_on(masks[index])?;

                digit.set_high()?;
                std::thread::sleep(std::time::Duration::from_millis(sleep_duration));
                digit.set_low()?;
                sev_seg.trigger_off(masks[index])?;
            }
        }

        if counter == 999 {
            counter = 0;
        } else {
            counter += 1;
        }
    }
}

fn get_number_masks(number: u16) -> [u8; 3] {
    let number = number.min(999);

    [
        get_digit_mask((number / 100) % 10, false),
        get_digit_mask((number / 10) % 10, false),
        get_digit_mask(number % 10, false),
    ]
}

/**
 * MASKS :
 * - 0 = 01111110 = 0x7E
 * - 1 = 00110000 = 0x30
 * - 2 = 01101101 = 0x6D
 * - 3 = 01111001 = 0x79
 * - 4 = 00110011 = 0x33
 * - 5 = 01011011 = 0x5B
 * - 6 = 01011111 = 0x5F
 * - 7 = 01110000 = 0x70
 * - 8 = 01111111 = 0x7F
 * - 9 = 01111011 = 0x7B
 */
fn get_digit_mask(digit: u16, is_decimal: bool) -> u8 {
    const MASKS: [u8; 10] = [0x7E, 0x30, 0x6D, 0x79, 0x33, 0x5B, 0x5F, 0x70, 0x7F, 0x7B];

    let mut mask = if digit > 9 {
        MASKS[0]
    } else {
        MASKS[digit as usize]
    };

    if is_decimal {
        mask |= 128;
    }

    mask
}
