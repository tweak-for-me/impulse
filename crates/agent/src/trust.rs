//! Authenticode: an image reaches a game process only signed by a publisher its caller expects.

use std::{os::windows::ffi::OsStrExt, path::Path, ptr};

use anyhow::{Result, bail};
use windows_sys::Win32::{
    Foundation::HANDLE,
    Security::{
        Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW},
        WinTrust::{
            WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL,
            WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvSignerFromChain,
            WTHelperProvDataFromStateData, WinVerifyTrust,
        },
    },
};

/// Fails unless `path` has a valid embedded signature whose signer's display name is one of `publishers`.
/// Revocation is not checked: it needs the network, and a trainer must start offline.
pub fn check(path: &Path, publishers: &[&str]) -> Result<()> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut file =
        WINTRUST_FILE_INFO { cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32, pcwszFilePath: wide.as_ptr(), ..Default::default() };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
        ..Default::default()
    };
    let verify = |data: &mut WINTRUST_DATA| {
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        // SAFETY: `data` is complete, and `file` and `wide`, which it points to, outlive the call.
        unsafe { WinVerifyTrust(ptr::null_mut(), &mut action, (&raw mut *data).cast()) }
    };
    let status = verify(&mut data);
    // SAFETY: the state the verification just left open.
    let signer = unsafe { signer(data.hWVTStateData) };
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    verify(&mut data);
    match (status, signer) {
        (0, Some(name)) if publishers.contains(&name.as_str()) => Ok(()),
        (0, name) => {
            let signer = name.as_deref().unwrap_or("an unknown publisher");
            bail!("{} is signed by {signer}, not by {}", path.display(), publishers.join(" or "))
        }
        (code, _) => bail!("{} has no valid signature ({code:#x})", path.display()),
    }
}

/// The leaf certificate's display name, from a verification's open `state`.
unsafe fn signer(state: HANDLE) -> Option<String> {
    // SAFETY: the caller's state is open.
    let data = unsafe { WTHelperProvDataFromStateData(state) };
    if data.is_null() {
        return None;
    }
    // SAFETY: the open state's own data.
    let signer = unsafe { WTHelperGetProvSignerFromChain(data, 0, 0, 0).as_ref() }.filter(|signer| signer.csCertChain > 0)?;
    // SAFETY: a chain that is not empty starts with the leaf certificate.
    let cert = unsafe { (*signer.pasCertChain).pCert };
    let mut name = [0u16; 256];
    // SAFETY: a certificate of the open state, and a buffer of the length given.
    let len = unsafe { CertGetNameStringW(cert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, ptr::null(), name.as_mut_ptr(), name.len() as u32) };
    (len > 1).then(|| String::from_utf16_lossy(&name[..len as usize - 1]))
}
