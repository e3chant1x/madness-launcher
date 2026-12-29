use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone)]
pub struct OfflineProfile {
    pub id: String,
    pub nick: String,
    pub password_enc: String,
    #[serde(default)]
    pub favorite_server: Option<String>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub created_at: String,
}

impl fmt::Debug for OfflineProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OfflineProfile")
            .field("id", &self.id)
            .field("nick", &self.nick)
            .field("password_enc", &"***")
            .field("favorite_server", &self.favorite_server)
            .field("note", &self.note)
            .field("created_at", &self.created_at)
            .finish()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ProfileStore {
    pub profiles: Vec<OfflineProfile>,
}

fn keystream(len: usize) -> Vec<u8> {
    let seed = format!(
        "madness-vault:{}:{}",
        std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "local".into()),
        std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| "root".into())
    );
    let mut out = Vec::with_capacity(len);
    let mut counter = 0u32;
    while out.len() < len {
        let mut h = Sha256::new();
        h.update(seed.as_bytes());
        h.update(counter.to_le_bytes());
        out.extend_from_slice(&h.finalize());
        counter += 1;
    }
    out.truncate(len);
    out
}

pub fn encode_secret(plain: &str) -> String {
    if plain.is_empty() { return String::new(); }
    let bytes = plain.as_bytes();
    let ks = keystream(bytes.len());
    bytes.iter().zip(ks.iter()).map(|(b, k)| format!("{:02x}", b ^ k)).collect()
}

pub fn decode_secret(enc: &str) -> String {
    if enc.len() < 2 || enc.len() % 2 != 0 { return String::new(); }
    let cipher: Vec<u8> = (0..enc.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&enc[i..i + 2], 16).ok())
        .collect();
    let ks = keystream(cipher.len());
    let plain: Vec<u8> = cipher.iter().zip(ks.iter()).map(|(b, k)| b ^ k).collect();
    String::from_utf8(plain).unwrap_or_default()
}

pub fn profiles_path() -> PathBuf {
    crate::config::config_path().with_file_name("profiles.json")
}

fn format_date_now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = secs / 86400;
    let rem = secs % 86400;
    let h = rem / 3600;
    let m = (rem % 3600) / 60;
    format!("day-{} {:02}:{:02} UTC", days, h, m)
}

impl ProfileStore {
    pub fn load() -> Self {
        let p = profiles_path();
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(st) = serde_json::from_str::<ProfileStore>(&raw) {
                return st;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let p = profiles_path();
        if let Some(par) = p.parent() {
            fs::create_dir_all(par).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = p.with_extension("json.tmp");
        fs::write(&tmp, &json).map_err(|e| e.to_string())?;
        fs::rename(&tmp, &p).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&p, fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn add_or_update(&mut self, id: Option<&str>, nick: &str, plain_pass: &str, fav_srv: &str, note: &str) -> String {
        let clean_nick: String = nick.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(16).collect();
        let final_nick = if clean_nick.len() < 3 { "Player".to_owned() } else { clean_nick };
        let srv = fav_srv.trim();
        let fav = if srv.is_empty() { None } else { Some(srv.to_owned()) };

        if let Some(existing_id) = id {
            if let Some(prof) = self.profiles.iter_mut().find(|p| p.id == existing_id) {
                prof.nick = final_nick;
                if !plain_pass.is_empty() {
                    prof.password_enc = encode_secret(plain_pass);
                }
                prof.favorite_server = fav;
                prof.note = note.trim().to_owned();
                return existing_id.to_owned();
            }
        }
        let new_id = format!("prof_{}", SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
        self.profiles.push(OfflineProfile {
            id: new_id.clone(),
            nick: final_nick,
            password_enc: encode_secret(plain_pass),
            favorite_server: fav,
            note: note.trim().to_owned(),
            created_at: format_date_now(),
        });
        new_id
    }

    pub fn remove(&mut self, id: &str) {
        self.profiles.retain(|p| p.id != id);
    }

    pub fn get(&self, id: &str) -> Option<&OfflineProfile> {
        self.profiles.iter().find(|p| p.id == id)
    }
}
