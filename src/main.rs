use embedded_hal::digital::OutputPin;
use gpio_cdev::{Chip, EventRequestFlags, LineRequestFlags};
use linux_embedded_hal::CdevPin;
use std::thread;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // BCM numbering: LED on GPIO17, pushbutton input on GPIO25.
    let led_pin: u32 = 17;
    let button_pin: u32 = 25;
    let button_active_high = true;

    let mut chip = Chip::new("/dev/gpiochip0")?;
    let led_handle = chip
        .get_line(led_pin)?
        .request(LineRequestFlags::OUTPUT, 0, "rust-led")?;
    let mut led = CdevPin::new(led_handle)?;

    let mut button_events = chip
        .get_line(button_pin)?
        .events(
            LineRequestFlags::INPUT,
            EventRequestFlags::BOTH_EDGES,
            "rust-button",
        )?;

    println!(
        "Waiting for button edge events on GPIO{button_pin}; driving LED on GPIO{led_pin}. Press Ctrl+C to stop."
    );

    let debounce = Duration::from_millis(30);
    let mut last_state_change = Instant::now() - debounce;

    // Keep LED in sync with the current button level before waiting for edges.
    let mut pressed = (button_events.get_value()? != 0) == button_active_high;
    if pressed {
        led.set_high()?;
    } else {
        led.set_low()?;
    }

    loop {
        // Block until any edge, then sample after debounce to determine stable state.
        let _event = button_events.get_event()?;

        if last_state_change.elapsed() < debounce {
            continue;
        }

        thread::sleep(debounce);
        let sampled_pressed = (button_events.get_value()? != 0) == button_active_high;

        if sampled_pressed == pressed {
            continue;
        }

        pressed = sampled_pressed;
        last_state_change = Instant::now();

        if pressed {
            led.set_high()?;
            println!("button: pressed");
        } else {
            led.set_low()?;
            println!("button: released");
        }
    }
}
