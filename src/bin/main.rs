#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::Level;
use esp_hal::gpio::Output;
use esp_hal::gpio::OutputConfig;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};

use esp_hal::gpio::DriveMode;
use esp_hal::ledc::channel;
use esp_hal::ledc::timer;
use esp_hal::ledc::LSGlobalClkSource;
use esp_hal::ledc::LowSpeed;
use esp_hal::time::Rate;
use esp_hal::ledc::Ledc;
use esp_hal::ledc::timer::TimerIFace;
use esp_hal::ledc::channel::ChannelIFace;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);



    

    let mut en_l = Output::new(peripherals.GPIO6, Level::High, OutputConfig::default());
    let mut en_r = Output::new(peripherals.GPIO7, Level::High, OutputConfig::default());
    en_l.set_high();
    en_r.set_high();

    let mut led = Output::new(peripherals.GPIO2, Level::High, OutputConfig::default());

    let mut ledc = Ledc::new(peripherals.LEDC);
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);

    let mut lstimer0 = ledc.timer::<LowSpeed>(timer::Number::Timer0);
    let _ = lstimer0.configure(timer::config::Config {
        duty: timer::config::Duty::Duty5Bit,
        clock_source: timer::LSClockSource::APBClk,
        frequency: Rate::from_khz(24),
    });

    let mut channel0 = ledc.channel(channel::Number::Channel0, led);
    let _ = channel0.configure(channel::config::Config {
        timer: &lstimer0,
        duty_pct: 10,
        drive_mode: DriveMode::PushPull,
    });



    let mut lstimer1 = ledc.timer::<LowSpeed>(timer::Number::Timer1);
    let _ = lstimer1.configure(timer::config::Config {
        duty: timer::config::Duty::Duty8Bit,
        clock_source: timer::LSClockSource::APBClk,
        frequency: Rate::from_khz(24),
    });


    let mut motor_l = Output::new(peripherals.GPIO4, Level::High, OutputConfig::default());
    

    let mut channel1 = ledc.channel(channel::Number::Channel1, motor_l);
    let _ = channel1.configure(channel::config::Config {
        timer: &lstimer1,
        duty_pct: 0,
        drive_mode: DriveMode::PushPull,
    });


    let mut motor_r = Output::new(peripherals.GPIO5, Level::High, OutputConfig::default());

    let mut channel2 = ledc.channel(channel::Number::Channel2, motor_r);
    let _ = channel2.configure(channel::config::Config {
        timer: &lstimer1,
        duty_pct: 0,
        drive_mode: DriveMode::PushPull,
    });


    fn delay_ms(ms: u64) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(ms) {}
    }

    loop {
        // Set up a breathing LED: fade from off to on over a second, then
        // from on back off over the next second.  Then loop.
        
        // start_duty_pct: u8,
        // end_duty_pct: u8,
        // duration_ms: u16,

        // channel1.set_duty(10).unwrap();

        // let _ = channel0.start_duty_fade(0, 100, 1000);
        // while channel0.is_duty_fade_running() {}

        channel1.set_duty(10).unwrap();
        // channel1.set_duty(0).unwrap();
        // channel2.set_duty(100).unwrap();
        delay_ms(2000);

        // channel1.start_duty_fade(100, 0, 2000).unwrap();
        // while channel1.is_duty_fade_running() {}

        channel1.set_duty(100).unwrap();
        // channel2.set_duty(0).unwrap();
        delay_ms(2000);

        // let _ = channel0.start_duty_fade(100, 0, 1000);
        // while channel0.is_duty_fade_running() {}
    }

    // loop {
    //     let delay_start = Instant::now();

    //     led.toggle();

    //     while delay_start.elapsed() < Duration::from_millis(500) {}
    // }
}
