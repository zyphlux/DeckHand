//! The native host and its per-user, per-session endpoint.
mod pipe;
mod push;
mod runtime;
mod tray;
mod tray_menu;
mod update;
pub use runtime::run;

use std::{
    io,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Security::{Authorization::ConvertSidToStringSidW, Cryptography::*, *},
    System::{RemoteDesktop::ProcessIdToSessionId, Threading::*},
};

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// Only for newly acquired kernel handles closed by CloseHandle.
unsafe fn owned(raw: HANDLE) -> io::Result<OwnedHandle> {
    if raw.is_null() || raw == INVALID_HANDLE_VALUE {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
    }
}

fn current_sid() -> io::Result<String> {
    unsafe {
        let mut token = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let token = owned(token)?;
        let mut bytes = 0;
        GetTokenInformation(token.as_raw_handle(), TokenUser, null_mut(), 0, &mut bytes);
        if bytes < size_of::<TOKEN_USER>() as u32 {
            return Err(io::Error::last_os_error());
        }
        // TokenUser stores a pointer followed by the SID in the same aligned buffer.
        let mut buffer = vec![0usize; (bytes as usize).div_ceil(size_of::<usize>())];
        let user = buffer.as_mut_ptr().cast::<TOKEN_USER>();
        if GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            user.cast(),
            bytes,
            &mut bytes,
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let mut text = null_mut();
        if ConvertSidToStringSidW((*user).User.Sid, &mut text) == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut len = 0;
        while *text.add(len) != 0 {
            len += 1;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, len));
        LocalFree(text.cast());
        Ok(sid)
    }
}
fn name_for(sid: &str, session: u32, suffix: &str) -> io::Result<String> {
    let mut hash = [0u8; 32];
    if unsafe {
        BCryptHash(
            BCRYPT_SHA256_ALG_HANDLE,
            null(),
            0,
            sid.as_ptr(),
            sid.len() as u32,
            hash.as_mut_ptr(),
            32,
        )
    } < 0
    {
        return Err(io::Error::other("无法计算管道名称"));
    }
    let prefix = hash[..8]
        .iter()
        .map(|v| format!("{v:02X}"))
        .collect::<String>();
    Ok(format!("DeckHand.M3.{prefix}.{session}{suffix}"))
}
fn endpoint(sid: &str, suffix: &str) -> io::Result<String> {
    let mut session = 0;
    if unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) } == 0 {
        return Err(io::Error::last_os_error());
    }
    name_for(sid, session, suffix)
}
pub fn pipe_name(suffix: &str) -> io::Result<String> {
    endpoint(&current_sid()?, suffix)
}

#[test]
fn known_sid() {
    let expected = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command",
            "[BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes('S-1-5-18')),0,8).Replace('-','')"])
        .output().unwrap();
    assert!(expected.status.success());
    let hash = std::str::from_utf8(&expected.stdout).unwrap().trim();
    assert_eq!(
        name_for("S-1-5-18", 42, ".test").unwrap(),
        format!("DeckHand.M3.{hash}.42.test")
    );
}
