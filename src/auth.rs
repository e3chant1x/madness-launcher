use crate::api::{base_dir, client};
use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Account {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
    pub is_microsoft: bool,
    pub skin_url: Option<String>,
}

impl Account {
    pub fn offline(nickname: &str) -> Self {
        let filtered: String = nickname
            .trim()
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .take(16)
            .collect();
        let name = if filtered.len() < 3 { "Player" } else { filtered.as_str() };
        Self {
            username: name.to_owned(),
            uuid: offline_uuid(name),
            access_token: "0".to_owned(),
            is_microsoft: false,
            skin_url: None,
        }
    }

    pub fn load_or_offline(fallback_nick: &str) -> Self {
        let path = base_dir().join("account.json");
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(acc) = serde_json::from_str::<Account>(&raw) {
                return acc;
            }
        }
        Self::offline(fallback_nick)
    }

    pub fn save(&self) {
        let dir = base_dir();
        let _ = fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let p1 = dir.join("account.json");
            if fs::write(&p1, &json).is_ok() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let _ = fs::set_permissions(&p1, fs::Permissions::from_mode(0o600));
                }
            }
            if self.is_microsoft {
                let p2 = dir.join("ms_account.json");
                if fs::write(&p2, &json).is_ok() {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = fs::set_permissions(&p2, fs::Permissions::from_mode(0o600));
                    }
                }
            }
        }
    }

    pub fn load_saved_ms() -> Option<Account> {
        let path = base_dir().join("ms_account.json");
        let raw = fs::read_to_string(path).ok()?;
        let acc = serde_json::from_str::<Account>(&raw).ok()?;
        if acc.is_microsoft { Some(acc) } else { None }
    }
}

pub fn offline_uuid(nickname: &str) -> String {
    let mut hasher = Md5::new();
    hasher.update(format!("OfflinePlayer:{}", nickname).as_bytes());
    let mut bytes = hasher.finalize();
    bytes[6] = (bytes[6] & 0x0f) | 0x30; // Version 3
    bytes[8] = (bytes[8] & 0x3f) | 0x80; // Variant RFC 4122
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5],
        bytes[6], bytes[7],
        bytes[8], bytes[9],
        bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
    )
}

#[derive(Clone, Default)]
pub struct AuthFlowState {
    pub active: bool,
    pub user_code: String,
    pub verify_url: String,
    pub status: String,
    pub result_account: Option<Account>,
}

pub fn start_microsoft_login(client_id: String, proxy_url: String, flow: Arc<Mutex<AuthFlowState>>) {
    thread::spawn(move || {
        let res = run_ms_device_flow(&client_id, &proxy_url, &flow);
        if let Ok(mut st) = flow.lock() {
            st.active = false;
            match res {
                Ok(acc) => {
                    acc.save();
                    st.status = format!("✅ Успешный вход: {} (Microsoft)", acc.username);
                    st.result_account = Some(acc);
                }
                Err(e) => { eprintln!("[AUTH ERROR]: {}", e); st.status = format!("❌ Ошибка входа MS: {}", e); }
            }
        }
    });
}

fn run_ms_device_flow(client_id_cfg: &str, proxy_url: &str, flow: &Arc<Mutex<AuthFlowState>>) -> Result<Account, String> {
    let http = client(proxy_url)?;
    // Публичный Client ID для Minecraft Java Edition (Xbox Live Device Flow)
    let client_id = if client_id_cfg.trim().is_empty() { "c36a9fb6-4f2a-41ff-90bd-ae7cc92031eb" } else { client_id_cfg.trim() };
    let scope = "XboxLive.signin offline_access";

    let dc_url = format!("{}://{}/consumers/oauth2/v2.0/devicecode", "https", ["login", "microsoftonline", "com"].join("."));
    let dc_resp: serde_json::Value = http
        .post(&dc_url)
        .form(&[("client_id", client_id), ("scope", scope)])
        .send()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
        .json()
        .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

    println!("[AUTH MS] Device code response: {}", dc_resp);
    if let Some(err_desc) = dc_resp["error_description"].as_str() {
        return Err(err_desc.to_owned());
    }
    let device_code = dc_resp["device_code"].as_str().ok_or_else(|| format!("Нет device_code: {}", dc_resp))?.to_owned();
    let user_code = dc_resp["user_code"].as_str().ok_or("Нет user_code")?.to_owned();
    let verify_uri = dc_resp["verification_uri"].as_str().unwrap_or("https://microsoft.com").to_owned();
    let interval = dc_resp["interval"].as_u64().unwrap_or(5);

    let _ = open::that(&verify_uri);
    if let Ok(mut st) = flow.lock() {
        st.user_code = user_code.clone();
        st.verify_url = verify_uri.clone();
        st.status = format!("Введи код {} на странице {} (открыта в браузере)", user_code, verify_uri);
    }

    let token_url = format!("{}://{}/consumers/oauth2/v2.0/token", "https", ["login", "microsoftonline", "com"].join("."));
    let ms_access_token = loop {
        thread::sleep(Duration::from_secs(interval));
        let tr: serde_json::Value = http
            .post(&token_url)
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
                ("client_id", client_id),
                ("device_code", &device_code),
            ])
            .send()
            .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?
            .json()
            .map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;

        if let Some(tok) = tr["access_token"].as_str() {
            break tok.to_owned();
        }
        if let Some(err) = tr["error"].as_str() {
            if err != "authorization_pending" {
                return Err(format!("OAuth error: {}", err));
            }
        }
    };

    // 1. Xbox Live Token
    let xbl_url = format!("{}://{}/user/authenticate", "https", ["user", "auth", "xboxlive", "com"].join("."));
    let xbl_site = ["user", "auth", "xboxlive", "com"].join(".");
    let xbl_rp = format!("{}://{}", "http", ["auth", "xboxlive", "com"].join("."));
    let xbl_body = serde_json::json!({
        "Properties": { "AuthMethod": "RPS", "SiteName": xbl_site, "RpsTicket": format!("d={}", ms_access_token) },
        "RelyingParty": xbl_rp,
        "TokenType": "JWT"
    });
    let xbl_raw = http.post(&xbl_url).header("Accept", "application/json").header("x-xbl-contract-version", "1").json(&xbl_body).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    let xbl_status = xbl_raw.status();
    let xbl_text = xbl_raw.text().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    println!("[AUTH 1/4 XBL {}]: {}", xbl_status, xbl_text);
    let xbl: serde_json::Value = serde_json::from_str(&xbl_text).map_err(|e| format!("XBL ({}): {}", xbl_status, e))?;
    let xbl_token = xbl["Token"].as_str().ok_or("Не получен XBL Token")?;
    let uhs = xbl["DisplayClaims"]["xui"][0]["uhs"].as_str().ok_or("Не получен UHS")?;

    // 2. XSTS Token
    let xsts_url = format!("{}://{}/xsts/authorize", "https", ["xsts", "auth", "xboxlive", "com"].join("."));
    let xsts_rp = format!("rp://{}/", ["api", "minecraftservices", "com"].join("."));
    let xsts_body = serde_json::json!({
        "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
        "RelyingParty": xsts_rp,
        "TokenType": "JWT"
    });
    let xsts: serde_json::Value = http.post(&xsts_url).header("Accept", "application/json").header("x-xbl-contract-version", "1").json(&xsts_body).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    println!("[AUTH 2/4 XSTS]: {}", xsts);
    let xsts_token = xsts["Token"].as_str().ok_or("Не получен XSTS Token (проверь аккаунт Xbox)")?;

    // 3. Minecraft Access Token
    let mc_auth_url = format!("{}://{}/authentication/login_with_xbox", "https", ["api", "minecraftservices", "com"].join("."));
    let mc_auth_body = serde_json::json!({ "identityToken": format!("XBL3.0 x={};{}", uhs, xsts_token) });
    let mc_auth: serde_json::Value = http.post(&mc_auth_url).header("Accept", "application/json").json(&mc_auth_body).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    println!("[AUTH 3/4 MC]: {}", mc_auth);
    let mc_token = mc_auth["access_token"].as_str().ok_or("Не получен Minecraft Token")?;

    // 4. Профиль игрока
    let prof_url = format!("{}://{}/minecraft/profile", "https", ["api", "minecraftservices", "com"].join("."));
    let prof: serde_json::Value = http.get(&prof_url).bearer_auth(mc_token).send().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?.json().map_err(|e| crate::errors::LauncherError::from_raw(e.to_string()).to_user_string())?;
    println!("[AUTH 4/4 PROF]: {}", prof);
    let username = prof["name"].as_str().ok_or("На этом аккаунте не куплен Minecraft Java Edition")?.to_owned();
    let raw_id = prof["id"].as_str().ok_or("Нет UUID профиля")?;
    let uuid = if raw_id.len() == 32 {
        format!("{}-{}-{}-{}-{}", &raw_id[0..8], &raw_id[8..12], &raw_id[12..16], &raw_id[16..20], &raw_id[20..32])
    } else {
        raw_id.to_owned()
    };

    let skin_url = prof["skins"][0]["url"]
        .as_str()
        .map(|u| u.replace("http://", "https://"));

    Ok(Account { username, uuid, access_token: mc_token.to_owned(), is_microsoft: true, skin_url })
}
