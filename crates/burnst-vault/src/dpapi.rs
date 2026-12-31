//! Thin wrapper around Windows DPAPI (`CryptProtectData` / `CryptUnprotectData`).
//!
//! The vault file is sealed with the user's Windows logon credentials in
//! addition to the master password. Copying the vault file to another machine
//! or another Windows account is therefore not enough to mount an offline
//! guessing attack on the master password.

/// Extra entropy mixed into DPAPI so another program cannot unwrap the blob
/// with a bare `CryptUnprotectData` call without knowing the domain string.
const ENTROPY: &[u8] = b"burn.st-vault-dpapi-v1";
const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x01;

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::ptr;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *const c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *const c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    pub fn supported() -> bool {
        true
    }

    pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.is_empty() || data.len() > u32::MAX as usize {
            return Err("taille de données invalide pour DPAPI".into());
        }
        let mut entropy = super::ENTROPY.to_vec();
        let in_blob = DataBlob { cb_data: data.len() as u32, pb_data: data.as_ptr() as *mut u8 };
        let ent_blob = DataBlob { cb_data: entropy.len() as u32, pb_data: entropy.as_mut_ptr() };
        let mut out = DataBlob { cb_data: 0, pb_data: ptr::null_mut() };
        // SAFETY: pointers reference live buffers for the duration of the call;
        // Windows allocates `out.pb_data` with LocalAlloc and we copy then free it.
        let ok = unsafe {
            CryptProtectData(
                &in_blob,
                ptr::null(),
                &ent_blob,
                ptr::null_mut(),
                ptr::null(),
                super::CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(format!("CryptProtectData a échoué ({})", std::io::Error::last_os_error()));
        }
        let result = if out.pb_data.is_null() {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(out.pb_data, out.cb_data as usize).to_vec() }
        };
        if !out.pb_data.is_null() {
            unsafe { LocalFree(out.pb_data as *mut c_void) };
        }
        Ok(result)
    }

    pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
        if data.is_empty() || data.len() > u32::MAX as usize {
            return Err("données DPAPI invalides".into());
        }
        let mut entropy = super::ENTROPY.to_vec();
        let in_blob = DataBlob { cb_data: data.len() as u32, pb_data: data.as_ptr() as *mut u8 };
        let ent_blob = DataBlob { cb_data: entropy.len() as u32, pb_data: entropy.as_mut_ptr() };
        let mut out = DataBlob { cb_data: 0, pb_data: ptr::null_mut() };
        let ok = unsafe {
            CryptUnprotectData(
                &in_blob,
                ptr::null_mut(),
                &ent_blob,
                ptr::null_mut(),
                ptr::null(),
                super::CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(format!("CryptUnprotectData a échoué ({})", std::io::Error::last_os_error()));
        }
        let result = if out.pb_data.is_null() {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(out.pb_data, out.cb_data as usize).to_vec() }
        };
        if !out.pb_data.is_null() {
            unsafe { LocalFree(out.pb_data as *mut c_void) };
        }
        Ok(result)
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn supported() -> bool {
        false
    }
    pub fn protect(_data: &[u8]) -> Result<Vec<u8>, String> {
        Err("DPAPI n'est disponible que sous Windows".into())
    }
    pub fn unprotect(_data: &[u8]) -> Result<Vec<u8>, String> {
        Err("DPAPI n'est disponible que sous Windows".into())
    }
}

pub fn supported() -> bool {
    imp::supported()
}

pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    imp::protect(data)
}

pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    imp::unprotect(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protect_roundtrip_when_available() {
        if !supported() {
            return;
        }
        let secret = b"burn.st dpapi roundtrip payload";
        let sealed = protect(secret).unwrap();
        assert_ne!(sealed, secret);
        assert_eq!(unprotect(&sealed).unwrap(), secret);
        // Flipping a byte must break the authentication.
        let mut corrupted = sealed.clone();
        let last = corrupted.len() - 1;
        corrupted[last] ^= 0x40;
        assert!(unprotect(&corrupted).is_err());
    }
}
