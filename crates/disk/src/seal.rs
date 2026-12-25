//! Files only this Windows user can open: DPAPI, for a stored sign-in or token.

use std::{fs, path::Path, ptr, slice};

use anyhow::{Context, Result};
use serde::{Serialize, de::DeserializeOwned};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData},
};

/// Writes `value` as JSON encrypted for this Windows user, through `replace`.
pub fn write_sealed<T: Serialize>(file: &Path, value: &T) -> Result<()> {
    let sealed = protect(&serde_json::to_vec(value)?).context("Windows did not encrypt it")?;
    crate::replace(file, &sealed)
}

/// What `write_sealed` wrote; None when it is missing, damaged or another Windows user's.
pub fn read_sealed<T: DeserializeOwned>(file: &Path) -> Option<T> {
    serde_json::from_slice(&unprotect(&fs::read(file).ok()?)?).ok()
}

/// `data` encrypted for this Windows user (DPAPI, no extra entropy).
pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
    dpapi(data, true)
}

/// What `protect`, or any app of this Windows user's with no extra entropy, encrypted; None when it cannot be opened.
pub fn unprotect(data: &[u8]) -> Option<Vec<u8>> {
    dpapi(data, false)
}

fn dpapi(data: &[u8], seal: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB { cbData: u32::try_from(data.len()).ok()?, pbData: data.as_ptr().cast_mut() };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
    let flags = CRYPTPROTECT_UI_FORBIDDEN;
    // SAFETY: `input` outlives the call; on success DPAPI allocates `out`, freed with LocalFree below.
    let ok = unsafe {
        if seal {
            CryptProtectData(&input, ptr::null(), ptr::null(), ptr::null(), ptr::null(), flags, &mut out)
        } else {
            CryptUnprotectData(&input, ptr::null_mut(), ptr::null(), ptr::null(), ptr::null(), flags, &mut out)
        }
    };
    if ok == 0 {
        return None;
    }
    // SAFETY: on success `out` points to `cbData` bytes owned by us.
    let bytes = unsafe { slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    // SAFETY: `pbData` was allocated by DPAPI for us, and `bytes` is a copy, so nothing reads it after this.
    unsafe { LocalFree(out.pbData.cast()) };
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_file_does_not_show_its_text_and_opens_again() {
        let temp = tempfile::tempdir().unwrap();
        let file = &temp.path().join("sealed.dat");
        write_sealed(file, &"secret-token").unwrap();
        assert!(!fs::read(file).unwrap().windows(6).any(|window| window == b"secret"));
        assert_eq!(read_sealed::<String>(file).as_deref(), Some("secret-token"));
        fs::write(file, b"not sealed").unwrap();
        assert!(read_sealed::<String>(file).is_none());
        fs::remove_file(file).unwrap();
        assert!(read_sealed::<String>(file).is_none());
    }
}
