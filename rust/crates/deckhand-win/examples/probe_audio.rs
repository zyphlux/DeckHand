//! Read-only smoke test. No device setter is passed to the engine.
use deckhand_win::{
    audio::{self, Flow, Role},
    comms_sync::CommunicationSync,
};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = audio::read(Flow::Output);
    let input = audio::read(Flow::Input);
    let mut skip = false;
    for (flow, label, snapshot) in [
        (Flow::Output, "输出", &output),
        (Flow::Input, "输入", &input),
    ] {
        let comms = audio::default_id(flow, Role::Communications);
        let console = audio::default_id(flow, Role::Console);
        println!(
            "{label} 音量={:.2}% 静音={}",
            snapshot.volume * 100.,
            snapshot.muted
        );
        if let Some(error) = &snapshot.error {
            println!("{error}");
            skip = true;
        }
        for device in &snapshot.devices {
            let id = Some(&device.id);
            println!(
                "  {}{}{}{}",
                device.name,
                if device.is_default { " [默认]" } else { "" },
                if console.as_ref() == id {
                    " [控制台]"
                } else {
                    ""
                },
                if comms.as_ref() == id {
                    " [通信]"
                } else {
                    ""
                }
            );
        }
        // A fresh settings directory enables output only.
        if flow == Flow::Output
            && audio::default_id(flow, Role::Multimedia).is_some_and(|id| Some(id) != comms)
        {
            println!("输出同步需要写入设备");
            skip = true;
        }
    }
    if skip {
        println!("已跳过同步引擎，设备写入=false");
        return Ok(());
    }
    let dir = env::temp_dir().join(format!("deckhand-probe-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&dir)?;
    let state = CommunicationSync::read_only(&dir).map(|sync| sync.snapshot(&output, Some(&input)));
    fs::remove_dir(&dir)?;
    println!("设备写入=false（只读模式）");
    let state = state?;
    println!(
        "同步 输出={} 输入={} 外部服务={}",
        state.output, state.input, state.external_service
    );
    if let Some(error) = state.error {
        return Err(error.into());
    }
    Ok(())
}
