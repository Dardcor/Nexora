use super::{NexoraDatabase, VaultCrypto};
use base64::{engine::general_purpose::STANDARD, Engine};
use rand::{rngs::SysRng, TryRng};
use std::{error::Error, ptr, slice};
use windows::{
    core::w,
    Win32::{
        Foundation::{LocalFree, HLOCAL},
        Security::Cryptography::{
            CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        },
    },
};
use zeroize::Zeroizing;

const KEY_SETTING: &str = "vault_key_dpapi_v1";

fn protect(data: &[u8], encrypt: bool) -> windows::core::Result<Zeroizing<Vec<u8>>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if encrypt {
            CryptProtectData(
                &input,
                w!("Nexora vault"),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )?;
        } else {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )?;
        }
        if output.pbData.is_null() || output.cbData == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let result =
            Zeroizing::new(slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec());
        ptr::write_bytes(output.pbData, 0, output.cbData as usize);
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        Ok(result)
    }
}

pub fn open_vault(db: &NexoraDatabase) -> Result<VaultCrypto, Box<dyn Error>> {
    let encoded = match db.get_optional_setting(KEY_SETTING)? {
        Some(key) => key,
        None => {
            if db.has_secure_secrets()? {
                return Err("Vault contains records without a protected key".into());
            }
            let mut key = Zeroizing::new([0u8; 32]);
            SysRng.try_fill_bytes(key.as_mut())?;
            let protected = protect(key.as_ref(), true)?;
            db.get_or_insert_setting(KEY_SETTING, &STANDARD.encode(protected.as_slice()))?
        }
    };
    let protected = STANDARD.decode(encoded)?;
    let key = protect(&protected, false)?;
    if key.len() != 32 {
        return Err("Invalid vault key length".into());
    }
    Ok(VaultCrypto::from_key(&key)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_key_reopens_the_same_profile_vault() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let vault = open_vault(&db).unwrap();
        db.save_secure_secret("password", "record", b"secret", &vault)
            .unwrap();
        let protected = db.get_optional_setting(KEY_SETTING).unwrap().unwrap();
        assert!(!protected.contains("secret"));
        let reopened = open_vault(&db).unwrap();
        assert_eq!(
            db.get_secure_secret("password", "record", &reopened)
                .unwrap()
                .unwrap(),
            b"secret"
        );
        let plaintext = Zeroizing::new(b"test".to_vec());
        let protected = protect(&plaintext, true).unwrap();
        assert_eq!(protect(&protected, false).unwrap().as_slice(), b"test");
    }

    #[test]
    fn corrupted_keys_are_never_replaced() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        db.set_setting(KEY_SETTING, "invalid").unwrap();
        assert!(open_vault(&db).is_err());
        assert_eq!(db.get_setting(KEY_SETTING, ""), "invalid");
    }
}
