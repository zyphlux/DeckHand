//! Fetches the release list over WinHTTP. WinHTTP follows the Windows proxy
//! settings (including PAC), which matters for users behind a system proxy.
use deckhand_core::update::{self, Release};
use windows::{
    Win32::Networking::WinHttp::*,
    core::{HSTRING, PCWSTR},
};

const BODY_LIMIT: usize = 2 * 1024 * 1024;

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

fn get(host: &str, path: &str, headers: &str) -> Result<Vec<u8>, String> {
    fn fail(what: &str) -> impl Fn(windows::core::Error) -> String + '_ {
        move |e| format!("{what}：{e}")
    }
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
        WinHttpSendRequest(request.0, Some(&headers), None, 0, 0, 0)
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
        let mut body = Vec::new();
        let mut chunk = vec![0u8; 16 * 1024];
        loop {
            let mut read = 0u32;
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut read,
            )
            .map_err(fail("读取更新信息失败"))?;
            if read == 0 {
                return Ok(body);
            }
            body.extend_from_slice(&chunk[..read as usize]);
            if body.len() > BODY_LIMIT {
                return Err("更新信息过大".into());
            }
        }
    }
}

/// The newest published DeckHand release, or None when the repository has none.
/// Blocks for up to about 45 seconds on a bad network.
pub fn fetch_latest() -> Result<Option<Release>, String> {
    let body = get(
        update::API_HOST,
        update::API_PATH,
        "Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
    )?;
    update::parse_releases(&body).map_err(|_| "无法解析更新信息".to_owned())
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
    /// Needs the network, so it only runs on request: `cargo test -- --ignored live_release`.
    #[test]
    #[ignore]
    fn live_release_list() {
        let latest = super::fetch_latest()
            .unwrap()
            .expect("the repository has a release");
        assert!(deckhand_core::update::trusted_release_url(&latest.url));
        assert!(latest.version().is_some());
    }
}
