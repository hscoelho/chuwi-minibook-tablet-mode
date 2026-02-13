use color_eyre::eyre::Result;
use log::{debug, trace};
use std::{
    f64::consts::PI,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

pub fn setup_acelerometer() -> Result<()> {
    let screen_accelerometer_path = Path::new("/sys/bus/iio/devices/iio:device1");
    if !screen_accelerometer_path.exists() {
        let new_ic2_device = "/sys/bus/i2c/devices/i2c-0/new_device";
        let screen_accel_info = "mxc4005 0x15\n";
        // Open the file for writing
        let mut file = OpenOptions::new().write(true).open(new_ic2_device)?;

        // Write the data to trigger the kernel driver
        file.write_all(screen_accel_info.as_bytes())?;
    }
    Ok(())
}

pub fn lid_opening() -> Result<f64> {
    // closed: 0 degrees
    // tablet mode: 360 degrees
    let kb_angle = calc_angle(AccelSensor::Keyboard)?;
    let screen_angle = calc_angle(AccelSensor::Screen)?;

    let mut lid_opening_angle = screen_angle - kb_angle;

    // not sure why, but it goes from positive to negative with the lid in the same angle
    if lid_opening_angle < 0.0 {
        lid_opening_angle += 360.0;
    }

    Ok(lid_opening_angle)
}

fn calc_angle(sensor: AccelSensor) -> Result<f64> {
    let accel_data = SensorDataBuilder::new(sensor).x().z().build()?;
    let x = accel_data.x_raw as f64;
    let z = accel_data.z_raw as f64;
    Ok(x.atan2(z).to_degrees())
}

pub enum AccelSensor {
    Keyboard,
    Screen,
}

#[derive(Debug)]
pub struct SensorData {
    pub x_raw: i64,
    pub y_raw: i64,
    pub z_raw: i64,
    pub scale: f64,
}

pub struct SensorDataBuilder {
    sensor_id: i32,
    get_x: bool,
    get_y: bool,
    get_z: bool,
    get_scale: bool,
}

impl SensorDataBuilder {
    pub fn new(sensor: AccelSensor) -> Self {
        let sensor_id = match sensor {
            AccelSensor::Keyboard => 1,
            AccelSensor::Screen => 0,
        };
        Self {
            sensor_id,
            get_x: false,
            get_y: false,
            get_z: false,
            get_scale: false,
        }
    }

    pub fn x(mut self) -> Self {
        self.get_x = true;
        self
    }

    pub fn y(mut self) -> Self {
        self.get_y = true;
        self
    }

    pub fn z(mut self) -> Self {
        self.get_z = true;
        self
    }

    pub fn scale(mut self) -> Self {
        self.get_scale = true;
        self
    }

    pub fn build(&self) -> Result<SensorData> {
        let x_raw = if self.get_x { self.read_axis("x")? } else { 0 };
        let y_raw = if self.get_y { self.read_axis("y")? } else { 0 };
        let z_raw = if self.get_z { self.read_axis("z")? } else { 0 };
        let scale = if self.get_scale {
            self.read_scale()?
        } else {
            0.0
        };
        Ok(SensorData {
            x_raw,
            y_raw,
            z_raw,
            scale,
        })
    }

    fn read_axis(&self, axis: &str) -> Result<i64> {
        let id = self.sensor_id;
        let sensor_path = format!("/sys/bus/iio/devices/iio:device{id}/in_accel_{axis}_raw");
        let raw: i64 = fs::read_to_string(sensor_path)?.trim().parse()?;
        Ok(raw)
    }

    fn read_scale(&self) -> Result<f64> {
        let id = self.sensor_id;
        let sensor_path = format!("/sys/bus/iio/devices/iio:device{id}/in_accel_scale");
        let scale: f64 = fs::read_to_string(sensor_path)?.trim().parse()?;
        Ok(scale)
    }
}
