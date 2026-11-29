#![no_std]
#![no_main]

use embedded_hal::blocking::delay::DelayMs;
use embedded_hal::digital::v2::OutputPin;
use panic_halt as _;
use riscv_rt::entry;

use gd32vf103xx_hal::{
    delay::McycleDelay,
    pac,
    prelude::*,
    spi::{Mode, Phase, Polarity, Spi},
};

use display_interface_spi::SPIInterfaceNoCS;
use st7789::{Orientation, ST7789};

use embedded_graphics::{
    mono_font::{ascii::FONT_9X18_BOLD, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyle, Rectangle},
    text::Text,
};

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let mut rcu = dp.RCU.configure().sysclk(108.mhz()).freeze();
    let mut delay = McycleDelay::new(&rcu.clocks);

    let mut afio = dp.AFIO.constrain(&mut rcu);
    let gpioa = dp.GPIOA.split(&mut rcu);
    let gpiob = dp.GPIOB.split(&mut rcu);
    let gpioc = dp.GPIOC.split(&mut rcu);

    // Punainen LED (PC13)
    let mut led_r = gpioc.pc13.into_push_pull_output();
    led_r.set_low().unwrap();

    // Taustavalo (PB10)
    let mut bl = gpiob.pb10.into_push_pull_output();
    bl.set_high().unwrap();

    // Näytön ohjauspinnit
    let dc = gpiob.pb0.into_push_pull_output();
    let rst = gpiob.pb1.into_push_pull_output();
    let mut cs = gpiob.pb2.into_push_pull_output();
    cs.set_low().unwrap();

    // SPI0-väylä (8 MHz varma alustusnopeus)
    let sck = gpioa.pa5.into_alternate_push_pull();
    let miso = gpioa.pa6.into_floating_input();
    let mosi = gpioa.pa7.into_alternate_push_pull();

    // let spi = Spi::spi0(
    //     dp.SPI0,
    //     (sck, miso, mosi),
    //     &mut afio,
    //     Mode {
    //         polarity: Polarity::IdleLow,
    //         phase: Phase::CaptureOnFirstTransition,
    //     },
    //     8.mhz(),
    //     &mut rcu,
    // );

    let spi = Spi::spi0(
        dp.SPI0,
        (sck, miso, mosi),
        &mut afio,
        Mode {
            polarity: Polarity::IdleHigh,
            phase: Phase::CaptureOnSecondTransition,
        },
        8.mhz(),
        &mut rcu,
    );

    // ST7789-näyttö (käytetään 240x320 muistiavaruutta, jotta kuva osuu varmasti ruudulle)
    let di = SPIInterfaceNoCS::new(spi, dc);
    let mut display = ST7789::new(di, rst, 240, 320);

    display.init(&mut delay).unwrap();
    display.set_orientation(Orientation::Landscape).unwrap();

    // Täytetään koko muisti siniseksi
    display.clear(Rgb565::BLUE).unwrap();

    // Piirretään keltainen kehys ja teksti näkyvälle alueelle
    Rectangle::new(Point::new(42, 55), Size::new(236, 131))
        .into_styled(PrimitiveStyle::with_stroke(Rgb565::YELLOW, 2))
        .draw(&mut display)
        .unwrap();

    let text_style = MonoTextStyle::new(&FONT_9X18_BOLD, Rgb565::WHITE);
    Text::new("Rust + RISC-V!", Point::new(90, 125), text_style)
        .draw(&mut display)
        .unwrap();

    // Punainen LED vilkkuu merkkinä onnistuneesta suorituksesta
    loop {
        led_r.set_low().unwrap();
        delay.delay_ms(500);
        led_r.set_high().unwrap();
        delay.delay_ms(500);
    }
}
