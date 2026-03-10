use embedded_hal::digital::OutputPin;
use gpio_cdev::{Chip, LineRequestFlags};
use linux_embedded_hal::CdevPin;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // BCM numbering: LED on GPIO17, pushbutton input on GPIO25.
    let led_pin: u32 = 17;
    let button_pin: u32 = 25;

    let mut chip = Chip::new("/dev/gpiochip0")?;
    let led_handle = chip
        .get_line(led_pin)?
        .request(LineRequestFlags::OUTPUT, 0, "rust-led")?;
    let mut led = CdevPin::new(led_handle)?;

    let button = chip
        .get_line(button_pin)?
        .request(LineRequestFlags::INPUT, 0, "rust-button")?;

    println!(
        "Reading button on GPIO{button_pin}; driving LED on GPIO{led_pin}. Press Ctrl+C to stop."
    );

    let mut last_pressed = false;

    loop {
        // For a pull-up wiring, pressed reads as 1 (high).
        let pressed = button.get_value()? != 0;

        if pressed {
            led.set_high()?;
        } else {
            led.set_low()?;
        }

        if pressed != last_pressed {
            println!("button: {}", if pressed { "pressed" } else { "released" });
            last_pressed = pressed;
        }

        // Simple software debounce/poll period.
        thread::sleep(Duration::from_millis(20));
    }
}
