mod accelerometer;
mod tablet_mode_manager;
use color_eyre::eyre::Result;
use std::{thread::sleep, time::Duration};

use crate::{
    accelerometer::{AccelSensor, SensorDataBuilder, lid_opening, setup_acelerometer},
    tablet_mode_manager::{Mode, TabletModeManager},
};

fn main() -> Result<()> {
    color_eyre::install()?;
    setup_acelerometer()?;
    let tablet_manager = TabletModeManager::create()?;

    println!("Reading sensors...");
    let sleep_period = Duration::from_secs_f32(0.2);
    let tablet_angle = 270.0;
    let max_ticks = 4;

    let mut cur_ticks = 0;
    let mut cur_mode = Mode::Laptop;

    // sometimes, when the laptop is closed, the angle goes from 360 to 0
    // I'm adding 5 just to stop this from happening
    let angle_correction = 2.0;
    loop {
        let opening = lid_opening()? + angle_correction;

        let is_out_of_bounds = match cur_mode {
            Mode::Laptop => opening > tablet_angle,
            Mode::Tablet => opening < tablet_angle,
        };

        if is_out_of_bounds {
            cur_ticks += 1;
            if cur_ticks >= max_ticks {
                cur_mode = new_mode(cur_mode);
                tablet_manager.set_mode(&cur_mode)?;
                cur_ticks = 0;
            }
        } else {
            cur_ticks = 0;
        }
        sleep(sleep_period);
    }
}

fn new_mode(cur_mode: Mode) -> Mode {
    match cur_mode {
        Mode::Laptop => Mode::Tablet,
        Mode::Tablet => Mode::Laptop,
    }
}
