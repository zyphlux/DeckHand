use deckhand_core::{
    command, frame,
    model::{Command, Reply, StateEnvelope},
};
use std::{env, io, os::windows::process::CommandExt, path::PathBuf, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{ClientOptions, NamedPipeClient},
    time::{sleep, timeout},
};

const REQUEST: Duration = Duration::from_secs(35);

fn path() -> io::Result<String> {
    let suffix = env::var("DECKHAND_TEST_INSTANCE").unwrap_or_default();
    Ok(format!(r"\\.\pipe\{}", deckhand_host::pipe_name(&suffix)?))
}

async fn read(pipe: &mut NamedPipeClient, id: &str) -> deckhand_core::Result<Reply> {
    let len = pipe.read_u32_le().await? as usize;
    if !(1..=frame::MAXIMUM_BYTES).contains(&len) {
        return Err(deckhand_core::Error::Invalid("消息长度无效"));
    }
    let mut bytes = vec![0; len + 4];
    bytes[..4].copy_from_slice(&(len as u32).to_le_bytes());
    pipe.read_exact(&mut bytes[4..]).await?;
    let reply: Reply = frame::read(&bytes[..])?;
    if reply.id != id {
        return Err(deckhand_core::Error::Invalid("主机响应标识不匹配"));
    }
    Ok(reply)
}

async fn exchange(c: &Command) -> deckhand_core::Result<(NamedPipeClient, Reply)> {
    let mut bytes = Vec::new();
    frame::write(&mut bytes, c)?;
    let path = path()?;
    // Wait only for a free server slot. Never replay a frame after connecting.
    let mut pipe = timeout(Duration::from_secs(2), async {
        loop {
            match ClientOptions::new().open(&path) {
                Err(e) if e.raw_os_error() == Some(231) => sleep(Duration::from_millis(25)).await, // ERROR_PIPE_BUSY
                result => return result,
            }
        }
    })
    .await
    .map_err(|_| deckhand_core::Error::Invalid("连接主机超时"))??;
    pipe.write_all(&bytes).await?;
    let reply = read(&mut pipe, &c.id).await?;
    Ok((pipe, reply))
}

async fn request(c: &Command) -> Result<(NamedPipeClient, Reply), String> {
    timeout(REQUEST, exchange(c))
        .await
        .map_err(|_| "主机请求超时，结果未确认")?
        .map_err(|e| format!("主机通信失败：{e}"))
}

pub async fn call(c: Command) -> Result<Reply, String> {
    command::validate(&c).map_err(|(_, message)| message)?;
    Ok(request(&c).await?.1)
}

pub(super) async fn ping() -> bool {
    let c = Command::new("host.ping");
    matches!(timeout(Duration::from_millis(500), exchange(&c)).await, Ok(Ok((_,r))) if r.success)
}

#[cfg(test)]
pub(super) async fn stop_fixture() {
    assert!(request(&Command::new("host.stop")).await.unwrap().1.success);
}

fn spawn_host() -> io::Result<()> {
    let exe = match env::var_os("DECKHAND_HOST_EXE") {
        Some(path) => PathBuf::from(path),
        None => env::current_exe()?.with_file_name("deckhand-host.exe"),
    };
    let mut process = std::process::Command::new(exe);
    if let Some(dir) = env::var_os("DECKHAND_DATA_DIR") {
        process.env("DECKHAND_TEST_DATA_DIR", dir);
    }
    process.arg("--host").creation_flags(0x08000000).spawn()?;
    Ok(())
}

pub async fn ensure() -> io::Result<()> {
    if ping().await {
        return Ok(());
    }
    spawn_host()?;
    timeout(Duration::from_secs(3), async {
        while !ping().await {
            sleep(Duration::from_millis(75)).await;
        }
    })
    .await
    .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "主机启动超时"))
}

pub async fn subscribe(emit: impl Fn(StateEnvelope)) {
    let initial = Duration::from_millis(250);
    let mut delay = initial;
    loop {
        let c = Command::new("state.subscribe");
        if let Ok((mut pipe, mut reply)) = request(&c).await {
            while reply.success {
                let Some(state) = reply.state else { break };
                emit(state);
                delay = initial;
                // Idle streams have no deadline. The host only sends changes.
                let Ok(next) = read(&mut pipe, &c.id).await else {
                    break;
                };
                reply = next;
            }
        }
        sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(8));
    }
}
