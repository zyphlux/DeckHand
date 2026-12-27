//! Release list and installer downloads over WinHTTP. WinHTTP follows the Windows
//! proxy settings (including PAC), which matters for users behind a system proxy.
use deckhand_core::update::{self, Installer, Latest};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use windows::{
    Win32::Networking::WinHttp::*,
    core::{HSTRING, PCWSTR},
};

const BODY_LIMIT: usize = 2 * 1024 * 1024;
const CHECKSUM_LIMIT: usize = 4 * 1024;
/// Downloaded installers live here, under the data folder, until the next update.
const UPDATES_DIR: &str = "updates";
/// Tauri's NSIS flags: progress-only window, update mode, then restart the app on
/// the update section so the user sees the new version.
const INSTALLER_ARGS: [&str; 6] = ["/P", "/UPDATE", "/R", "/ARGS", "--window", "update"];

/// Receives a download chunk by chunk.
type Sink<'a> = dyn FnMut(&[u8]) -> Result<(), String> + 'a;

struct Handle(*mut core::ffi::c_void);

impl Handle {
    fn new(raw: *mut core::ffi::c_void, what: &str) -> Result<Self, String> {
        if raw.is_null() {
            Err(format!("{what}：{}", windows::core::Error::from_thread()))
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

fn fail(what: &str) -> impl Fn(windows::core::Error) -> String + '_ {
    move |e| format!("{what}：{e}")
}

/// An HTTPS GET whose body has not been read yet. WinHTTP follows GitHub's
/// redirect from the release URL to its download host on its own.
struct Response {
    request: Handle,
    // Kept alive for the request; WinHTTP handles are closed child-first.
    _connect: Handle,
    _session: Handle,
}

fn get(url: &str, headers: &str) -> Result<Response, String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or_else(|| "更新链接无效".to_owned())?;
    let (host, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let path = if path.is_empty() { "/" } else { path };
    unsafe {
        let agent = HSTRING::from(concat!("DeckHand/", env!("CARGO_PKG_VERSION")));
        let session = Handle::new(
            WinHttpOpen(
                &agent,
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            ),
            "无法初始化网络",
        )?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 15_000)
            .map_err(fail("无法设置网络超时"))?;
        let connect = Handle::new(
            WinHttpConnect(
                session.0,
                &HSTRING::from(host),
                INTERNET_DEFAULT_HTTPS_PORT,
                0,
            ),
            "无法连接更新服务器",
        )?;
        let request = Handle::new(
            WinHttpOpenRequest(
                connect.0,
                &HSTRING::from("GET"),
                &HSTRING::from(path),
                PCWSTR::null(),
                PCWSTR::null(),
                std::ptr::null(),
                WINHTTP_FLAG_SECURE,
            ),
            "无法创建网络请求",
        )?;
        let headers: Vec<u16> = headers.encode_utf16().collect();
        let headers = (!headers.is_empty()).then_some(headers.as_slice());
        WinHttpSendRequest(request.0, headers, None, 0, 0, 0)
            .map_err(fail("无法连接更新服务器"))?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())
            .map_err(fail("更新服务器没有响应"))?;
        let mut status = 0u32;
        let mut len = size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut len,
            std::ptr::null_mut(),
        )
        .map_err(fail("无法读取服务器响应"))?;
        match status {
            200 => {}
            403 | 429 => return Err("检查更新过于频繁，请稍后再试".into()),
            code => return Err(format!("更新服务器返回错误：HTTP {code}")),
        }
        Ok(Response {
            request,
            _connect: connect,
            _session: session,
        })
    }
}

impl Response {
    /// Streams the body into `sink` and stops once it passes `limit` bytes.
    fn read(
        &self,
        limit: u64,
        mut sink: impl FnMut(&[u8]) -> Result<(), String>,
    ) -> Result<(), String> {
        let mut chunk = vec![0u8; 64 * 1024];
        let mut total = 0u64;
        loop {
            let mut read = 0u32;
            unsafe {
                WinHttpReadData(
                    self.request.0,
                    chunk.as_mut_ptr().cast(),
                    chunk.len() as u32,
                    &mut read,
                )
            }
            .map_err(fail("下载中断"))?;
            if read == 0 {
                return Ok(());
            }
            total += u64::from(read);
            if total > limit {
                return Err("下载内容过大".into());
            }
            sink(&chunk[..read as usize])?;
        }
    }

    fn bytes(&self, limit: usize) -> Result<Vec<u8>, String> {
        let mut body = Vec::new();
        self.read(limit as u64, |data| {
            body.extend_from_slice(data);
            Ok(())
        })?;
        Ok(body)
    }
}

/// The newest published DeckHand release on each channel.
/// Blocks for up to about 45 seconds on a bad network.
pub fn fetch_latest() -> Result<Latest, String> {
    let body = get(
        &format!("https://{}{}", update::API_HOST, update::API_PATH),
        "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
    )?
    .bytes(BODY_LIMIT)
    .map_err(|e| {
        if e == "下载内容过大" {
            "更新信息过大".to_owned()
        } else {
            e
        }
    })?;
    update::parse_releases(&body).map_err(|_| "无法解析更新信息".to_owned())
}

/// The hash the installer must have: the API digest, else the release's `.sha256` file.
fn expected_sha256(installer: &Installer) -> Result<String, String> {
    if let Some(hash) = installer.sha256.as_deref().and_then(update::parse_sha256) {
        return Ok(hash);
    }
    let url = installer
        .checksum_url
        .as_deref()
        .filter(|u| update::trusted_download_url(u))
        .ok_or_else(|| "这个版本缺少校验信息，无法自动更新".to_owned())?;
    let text = get(url, "")?.bytes(CHECKSUM_LIMIT)?;
    update::parse_checksum_file(&String::from_utf8_lossy(&text))
        .ok_or_else(|| "这个版本的校验信息无效".to_owned())
}

/// Clears earlier downloads, keeping the folder itself.
fn reset_dir(dir: &Path) -> Result<(), String> {
    match fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
            Ok(())
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(dir).map_err(|e| format!("无法创建下载目录：{e}"))
        }
        Err(e) => Err(format!("无法打开下载目录：{e}")),
    }
}

/// Writes the body to `<name>.part`, then renames it only when size and SHA-256
/// both match, so a half-written or tampered file never gets an `.exe` name.
fn save_verified(
    dir: &Path,
    installer: &Installer,
    expected: &str,
    body: impl FnOnce(&mut Sink) -> Result<(), String>,
) -> Result<PathBuf, String> {
    if !update::safe_file_name(&installer.name) {
        return Err("更新文件名无效".into());
    }
    reset_dir(dir)?;
    let target = dir.join(&installer.name);
    let part = dir.join(format!("{}.part", installer.name));
    let result = (|| {
        let mut file = fs::File::create(&part).map_err(|e| format!("无法保存安装包：{e}"))?;
        let mut hasher = Sha256::new();
        let mut written = 0u64;
        body(&mut |data| {
            hasher.update(data);
            written += data.len() as u64;
            file.write_all(data)
                .map_err(|e| format!("无法保存安装包：{e}"))
        })?;
        file.sync_all()
            .map_err(|e| format!("无法保存安装包：{e}"))?;
        drop(file);
        let actual: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        if written != installer.size || actual != expected {
            return Err("安装包校验失败，请稍后重试".to_owned());
        }
        fs::rename(&part, &target).map_err(|e| format!("无法保存安装包：{e}"))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result.map(|()| target)
}

/// Downloads and verifies a release's setup program into `<data>\updates`.
/// `progress` receives (bytes so far, total) as chunks arrive.
pub fn download_installer(
    data_dir: &Path,
    installer: &Installer,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    if !update::trusted_download_url(&installer.url)
        || !(1..=update::INSTALLER_LIMIT).contains(&installer.size)
    {
        return Err("更新链接无效".into());
    }
    let expected = expected_sha256(installer)?;
    let response = get(&installer.url, "")?;
    let total = installer.size;
    progress(0, total);
    save_verified(&data_dir.join(UPDATES_DIR), installer, &expected, |sink| {
        let mut received = 0u64;
        response.read(total, |data| {
            sink(data)?;
            received += data.len() as u64;
            progress(received, total);
            Ok(())
        })
    })
}

/// Starts a verified installer. It stops the running app and host, installs over
/// them and starts both again.
pub fn run_installer(data_dir: &Path, path: &Path) -> Result<(), String> {
    let dir = data_dir.join(UPDATES_DIR);
    let inside = path.parent() == Some(dir.as_path())
        && path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| update::safe_file_name(n) && n.ends_with(update::INSTALLER_SUFFIX));
    if !inside {
        return Err("安装包路径无效".into());
    }
    Command::new(path)
        .args(INSTALLER_ARGS)
        .current_dir(&dir)
        .spawn()
        .map(drop)
        .map_err(|e| format!("无法启动安装程序：{e}"))
}

/// Opens a release page in the default browser after checking it belongs to this repository.
pub fn open_release_page(url: &str) -> Result<(), String> {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    if !update::trusted_release_url(url) && url != update::RELEASES_PAGE {
        return Err("更新链接无效".into());
    }
    let code = unsafe {
        ShellExecuteW(
            None,
            &HSTRING::from("open"),
            &HSTRING::from(url),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    // ShellExecute reports success with a value above 32.
    if code.0 as isize > 32 {
        Ok(())
    } else {
        Err("无法打开浏览器".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installer(body: &[u8]) -> (Installer, String) {
        let hash: String = Sha256::digest(body)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let installer = Installer {
            name: "DeckHand_9.9.9_x64-setup.exe".into(),
            url: format!(
                "{}v9.9.9/DeckHand_9.9.9_x64-setup.exe",
                update::DOWNLOAD_PREFIX
            ),
            size: body.len() as u64,
            sha256: Some(hash.clone()),
            checksum_url: None,
        };
        (installer, hash)
    }

    fn feed(chunks: &'static [&'static [u8]]) -> impl FnOnce(&mut Sink) -> Result<(), String> {
        move |sink| chunks.iter().try_for_each(|c| sink(c))
    }

    #[test]
    fn keeps_only_a_verified_installer() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join(UPDATES_DIR);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("DeckHand_0.0.1_x64-setup.exe"), b"old").unwrap();

        let (good, hash) = installer(b"hello world");
        let path = save_verified(&dir, &good, &hash, feed(&[b"hello ", b"world"])).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"hello world");
        assert_eq!(
            fs::read_dir(&dir).unwrap().count(),
            1,
            "old downloads are cleared"
        );
        assert!(run_installer(temp.path(), &temp.path().join("x_x64-setup.exe")).is_err());

        // Tampered bytes or a short body leave nothing behind.
        for chunks in [
            &[b"hello there" as &[u8]] as &'static [&'static [u8]],
            &[b"hello"],
        ] {
            assert!(save_verified(&dir, &good, &hash, feed(chunks)).is_err());
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
        }
        let mut bad_name = good.clone();
        bad_name.name = "..\\evil.exe".into();
        assert!(save_verified(&dir, &bad_name, &hash, feed(&[b"hello world"])).is_err());
    }

    /// Needs the network, so it only runs on request: `cargo test -- --ignored live_release`.
    #[test]
    #[ignore]
    fn live_release_list() {
        let latest = super::fetch_latest().unwrap();
        let any = latest.any.expect("the repository has a release");
        assert!(update::trusted_release_url(&any.url));
        assert!(any.version().is_some());
        assert!(
            any.installer.is_some(),
            "the newest release has a verifiable installer"
        );
    }

    /// Downloads (but never runs) the newest installer: `cargo test -- --ignored live_release_download`.
    #[test]
    #[ignore]
    fn live_release_download() {
        let any = super::fetch_latest().unwrap().any.unwrap();
        let installer = any.installer.unwrap();
        let temp = tempfile::tempdir().unwrap();
        let mut last = (0, 0);
        let path = download_installer(temp.path(), &installer, |a, b| last = (a, b)).unwrap();
        assert_eq!(last, (installer.size, installer.size));
        assert_eq!(fs::metadata(path).unwrap().len(), installer.size);
    }
}
