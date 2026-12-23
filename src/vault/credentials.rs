use super::{NexoraDatabase, VaultCrypto};
use rand::{rngs::OsRng, seq::SliceRandom};
use serde::{Deserialize, Serialize};
use std::{error::Error, fmt};
use url::Url;
use uuid::Uuid;
use zeroize::{Zeroize, Zeroizing};

const CATEGORY: &str = "password";

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[derive(Deserialize, Serialize)]
pub struct Credential {
    pub origin: String,
    pub username: String,
    pub password: Secret,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CredentialSummary {
    pub id: String,
    pub origin: String,
    pub username: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CapturedLogin {
    pub username: String,
    pub password: Secret,
}

pub fn origin(value: &str) -> Option<String> {
    let url = Url::parse(value).ok()?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.has_host()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    Some(url.origin().ascii_serialization())
}

pub fn get(
    db: &NexoraDatabase,
    crypto: &VaultCrypto,
    id: &str,
) -> Result<Option<Credential>, Box<dyn Error>> {
    if Uuid::parse_str(id).is_err() {
        return Ok(None);
    }
    let Some(bytes) = db.get_secure_secret(CATEGORY, id, crypto)? else {
        return Ok(None);
    };
    let bytes = Zeroizing::new(bytes);
    Ok(Some(serde_json::from_slice(&bytes)?))
}

pub fn list(
    db: &NexoraDatabase,
    crypto: &VaultCrypto,
) -> Result<Vec<CredentialSummary>, Box<dyn Error>> {
    let mut entries = Vec::new();
    for id in db.secure_secret_ids(CATEGORY)? {
        if let Some(credential) = get(db, crypto, &id)? {
            entries.push(CredentialSummary {
                id,
                origin: credential.origin.clone(),
                username: credential.username.clone(),
            });
        }
    }
    entries.sort_by(|a, b| (&a.origin, &a.username).cmp(&(&b.origin, &b.username)));
    Ok(entries)
}

pub fn save(
    db: &NexoraDatabase,
    crypto: &VaultCrypto,
    id: Option<&str>,
    site: &str,
    username: &str,
    password: &Secret,
) -> Result<String, Box<dyn Error>> {
    let origin = origin(site).ok_or("Invalid website address")?;
    if username.len() > 512 || password.as_str().len() > 4096 {
        return Err("Credential exceeds the size limit".into());
    }
    let (id, password) = match id {
        Some(id) => {
            let existing = get(db, crypto, id)?.ok_or("Credential does not exist")?;
            if existing.origin != origin && password.as_str().is_empty() {
                return Err("A password is required when changing the website".into());
            }
            let password = if password.as_str().is_empty() {
                existing.password
            } else {
                password.clone()
            };
            (id.to_owned(), password)
        }
        None => (Uuid::new_v4().to_string(), password.clone()),
    };
    if password.as_str().is_empty() {
        return Err("Password is required".into());
    }
    let credential = Credential {
        origin,
        username: username.to_owned(),
        password,
    };
    let bytes = Zeroizing::new(serde_json::to_vec(&credential)?);
    db.save_secure_secret(CATEGORY, &id, &bytes, crypto)?;
    Ok(id)
}

pub fn delete(db: &NexoraDatabase, id: &str) -> Result<bool, Box<dyn Error>> {
    if Uuid::parse_str(id).is_err() {
        return Ok(false);
    }
    Ok(db.delete_secure_secret(CATEGORY, id)?)
}

pub fn generate() -> Secret {
    let alphabet = b"abcdefghijkmnopqrstuvwxyzABCDEFGHJKLMNPQRSTUVWXYZ23456789!@#$%&*+-=?";
    let mut rng = OsRng;
    let password = (0..24)
        .filter_map(|_| alphabet.choose(&mut rng).copied())
        .map(char::from)
        .collect();
    Secret(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(value: &str) -> Secret {
        Secret(value.to_owned())
    }

    #[test]
    fn credentials_are_encrypted_scoped_and_editable() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let crypto = VaultCrypto::from_key(&[7; 32]).unwrap();
        let wrong = VaultCrypto::from_key(&[8; 32]).unwrap();
        let first = db.get_active_profile().unwrap().unwrap().id;
        let other = db.add_profile("Other", "", "", "blue").unwrap();
        let id = save(
            &db,
            &crypto,
            None,
            "https://example.org/path",
            "user",
            &secret("secret"),
        )
        .unwrap();
        assert!(get(&db, &wrong, &id).is_err());
        assert_eq!(list(&db, &crypto).unwrap()[0].origin, "https://example.org");
        assert!(save(
            &db,
            &crypto,
            Some(&id),
            "https://other.example",
            "user",
            &secret(""),
        )
        .is_err());
        save(
            &db,
            &crypto,
            Some(&id),
            "https://example.org",
            "updated",
            &secret(""),
        )
        .unwrap();
        assert_eq!(
            get(&db, &crypto, &id).unwrap().unwrap().password.as_str(),
            "secret"
        );
        db.switch_profile(&other.id).unwrap();
        assert!(list(&db, &crypto).unwrap().is_empty());
        db.switch_profile(&first).unwrap();
        assert!(delete(&db, &id).unwrap());
        assert!(list(&db, &crypto).unwrap().is_empty());
    }

    #[test]
    fn rejects_invalid_addresses_and_generates_private_passwords() {
        let db = NexoraDatabase::init_in_memory().unwrap();
        let crypto = VaultCrypto::from_key(&[1; 32]).unwrap();
        assert!(save(
            &db,
            &crypto,
            None,
            "javascript:alert(1)",
            "user",
            &secret("secret")
        )
        .is_err());
        assert!(save(
            &db,
            &crypto,
            None,
            "https://user@example.org",
            "user",
            &secret("secret")
        )
        .is_err());
        let generated = generate();
        assert_eq!(generated.as_str().len(), 24);
        assert_eq!(format!("{generated:?}"), "[redacted]");
    }
}
