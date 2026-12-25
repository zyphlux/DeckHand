//! Read-only snapshot. No communication synchronizer or write dispatch.
use deckhand_core::{
    Error, Result,
    command::DeviceAdapter,
    model::{Command, DeviceState},
};
use deckhand_win::adapter::WindowsAdapter;
struct ReadOnly(WindowsAdapter);
impl DeviceAdapter for ReadOnly {
    fn read(&mut self) -> Result<DeviceState> {
        self.0.read()
    }
    fn execute(&mut self, _: &Command) -> Result<Option<f64>> {
        Err(Error::Invalid("只读模式"))
    }
}
fn main() -> Result<()> {
    let state = ReadOnly(WindowsAdapter::new(None)).read()?;
    println!(
        "Apps: {:?}\nMedia: {:?}\nPower: {:?}",
        state.apps, state.media, state.power
    );
    for d in state.displays {
        println!(
            "{}: HdrSupported={} Mode={}",
            d.name, d.hdr_supported, d.color.mode
        );
    }
    Ok(())
}
