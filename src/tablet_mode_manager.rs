use color_eyre::eyre::Result;
use input_linux::{
    EventKind, EventTime, InputEvent, InputId, SwitchKind, SynchronizeKind, UInputHandle,
    sys::BUS_VIRTUAL,
};
use log::debug;
use std::{
    fs::{File, OpenOptions},
    os::unix::fs::OpenOptionsExt,
    thread,
    time::Duration,
};

#[derive(Debug, PartialEq)]
pub enum Mode {
    Laptop,
    Tablet,
}

pub struct TabletModeManager {
    device: UInputHandle<File>,
}

impl TabletModeManager {
    pub fn create() -> Result<Self> {
        // TODO: Might be a good idea to check if a device with the same doesn't already exist
        let file = OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open("/dev/uinput")?;

        let device = UInputHandle::new(file);
        device.set_evbit(EventKind::Synchronize)?;
        device.set_evbit(EventKind::Switch)?;
        device.set_swbit(SwitchKind::TabletMode)?;
        let id = InputId {
            bustype: BUS_VIRTUAL,
            vendor: 0x1234,
            product: 0x5678,
            version: 1,
        };
        device.create(&id, "MiniBookSupport Virtual Switch".as_bytes(), 0, &[])?;
        // TODO: Test if this is really necessary...
        thread::sleep(Duration::from_millis(200));
        Ok(Self { device })
    }

    pub fn set_mode(&self, mode: &Mode) -> Result<()> {
        let value = match mode {
            Mode::Laptop => 0,
            Mode::Tablet => 1,
        };
        debug!(
            "Setting mode {}",
            if value == 1 { "tablet " } else { "laptop" }
        );

        let sw_ev = InputEvent {
            time: EventTime::default(),
            kind: EventKind::Switch,
            code: SwitchKind::TabletMode.code(),
            value,
        };
        let syn_ev = InputEvent {
            time: EventTime::default(),
            kind: EventKind::Synchronize,
            code: SynchronizeKind::Report.code(),
            value: 0,
        };
        self.device.write(&[sw_ev.into(), syn_ev.into()])?;
        Ok(())
    }
}
