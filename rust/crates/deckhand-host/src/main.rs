#![windows_subsystem = "windows"]

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut simulate = false;
    for arg in std::env::args_os().skip(1) {
        if arg == "--simulate" {
            simulate = true;
        } else if arg != "--host" {
            return Err("启动参数无效".into());
        }
    }
    deckhand_host::run(simulate)
}
