#![no_std]
#![no_main]
use esp_backtrace as _;
use esp_hal::{delay::Delay, rmt::Rmt, time::Rate};
use esp_hal_smartled::{buffer_size, color_order, RmtSmartLeds, Ws2812Timing};
use smart_leds::{
    hsv::{hsv2rgb, Hsv},
    SmartLedsWrite, RGB8,
};

#[esp_hal::main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    esp_println::logger::init_logger_from_env();

    let delay = Delay::new();

    let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).unwrap();

    let mut led =
        RmtSmartLeds::<{ buffer_size::<RGB8>(1) }, _, RGB8, color_order::Rgb, Ws2812Timing>::new(
            rmt.channel0,
            peripherals.GPIO8,
        ).unwrap();

    esp_println::println!("🌈 RGB 幻彩灯已就绪，准备循环...");

    let mut hue = 0;

    loop {
        let color = hsv2rgb(Hsv {
            hue,
            sat: 255,
            val: 30,
        });
        led.write([color].iter().cloned()).unwrap();

        hue = hue.wrapping_add(3);

        delay.delay_millis(20);
    }
}
