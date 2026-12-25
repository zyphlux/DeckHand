use super::{Error, Result, Role};
use windows::Win32::{
    Media::Audio::ERole,
    System::Com::{CLSCTX_ALL, CoCreateInstance},
};
use windows_core::{GUID, HRESULT, HSTRING, IUnknown, IUnknown_Vtbl, PCWSTR, interface};

const POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

// Undocumented Windows compatibility interface. The ten placeholders reserve
// vtable slots only. Their signatures are incomplete and must never be called.
#[interface("F8679F50-850A-41CF-9C72-430F290290C8")]
unsafe trait IPolicyConfig: IUnknown {
    fn reserved1(&self) -> HRESULT;
    fn reserved2(&self) -> HRESULT;
    fn reserved3(&self) -> HRESULT;
    fn reserved4(&self) -> HRESULT;
    fn reserved5(&self) -> HRESULT;
    fn reserved6(&self) -> HRESULT;
    fn reserved7(&self) -> HRESULT;
    fn reserved8(&self) -> HRESULT;
    fn reserved9(&self) -> HRESULT;
    fn reserved10(&self) -> HRESULT;
    fn set_default_endpoint(&self, id: PCWSTR, role: ERole) -> HRESULT;
}

pub(super) fn set(id: &str, roles: &[Role]) -> Result<()> {
    if id.is_empty() || id.contains('\0') {
        return Err(Error::Offline);
    }
    let id = HSTRING::from(id);
    unsafe {
        let policy: IPolicyConfig = CoCreateInstance(&POLICY_CONFIG, None, CLSCTX_ALL)?;
        for role in roles {
            policy
                .set_default_endpoint(PCWSTR(id.as_ptr()), role.native())
                .ok()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_core::Interface;

    #[test]
    fn policy_abi() {
        assert_eq!(
            IPolicyConfig::IID,
            GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8)
        );
        assert_eq!(
            POLICY_CONFIG,
            windows_core::GUID::from_u128(0x870af99c171d4f9eaf0de63df40c2bc9)
        );
        assert_eq!(
            std::mem::offset_of!(IPolicyConfig_Vtbl, set_default_endpoint),
            13 * size_of::<usize>()
        );
    }
}
