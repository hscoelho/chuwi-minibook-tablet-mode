mod accelerometer;
mod tablet_mode_manager;
use color_eyre::eyre::Result;
use log::{error, info, trace};
use std::{thread::sleep, time::Duration};

use crate::{
    accelerometer::{lid_opening, setup_acelerometer},
    tablet_mode_manager::{Mode, TabletModeManager},
};

fn main() -> Result<()> {
    env_logger::init();
    color_eyre::install()?;
    setup_acelerometer()?;
    let tablet_manager = TabletModeManager::create()?;

    // Tablet mode: min_angle to 360 and 0 to max_angle
    // I'm going to consider "small angles" (0 to max_angle) as tablet mode, because the sensors are
    // inconsistent and wrap back from 360 to 0-3 when the lid is completely opened (standard
    // tablet mode position).
    // It's okay to consider these angles as tablet mode because "true" small angles means the
    // lid is closed therefore laptop should be either in sleep or other monitor&kb are being used
    let tablet_min_angle = 200.0;
    let tablet_max_angle = 5.0;

    let sleep_period = Duration::from_millis(100);
    let max_ticks = 10;

    let mut cur_ticks = 0;
    let mut cur_mode = Mode::Laptop;

    info!("Application started. Reading sensors...");
    loop {
        let opening = lid_opening()?;
        trace!("Lid opening: {}", opening);

        let cur_state = if tablet_min_angle < opening || opening < tablet_max_angle {
            Mode::Tablet
        } else {
            Mode::Laptop
        };
        let is_out_of_bounds = cur_mode != cur_state;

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
