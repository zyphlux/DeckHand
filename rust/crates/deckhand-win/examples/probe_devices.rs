use deckhand_win::{bluetooth, display, metrics::PerformanceSampler};
use std::{thread, time::Duration};

fn main() {
    match display::read() {
        Ok(items) => {
            println!("Displays: {}", items.len());
            for d in items {
                println!(
                    "{} | brightness={} current={} min={} max={} | mode={} HDR supported={:?} SDR nits={:?} | errors={:?} {:?}",
                    d.name,
                    d.brightness_supported,
                    d.current,
                    d.minimum,
                    d.maximum,
                    d.color.mode,
                    d.color.hdr_supported,
                    d.color.sdr_white_nits,
                    d.error,
                    d.color.error
                );
            }
        }
        Err(e) => println!("Displays: {e}"),
    }
    match bluetooth::read() {
        Ok(items) => {
            println!("Bluetooth: {}", items.len());
            for d in items {
                println!("{}", d.name);
            }
        }
        Err(e) => println!("Bluetooth: {e}"),
    }
    let mut sampler = PerformanceSampler::default();
    println!("{:?}", sampler.sample());
    thread::sleep(Duration::from_secs(1));
    println!("{:?}", sampler.sample());
}
