use serde_json::json;
use std::io::{Read, Write};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DISCORD_APP_ID: &str = "1315284920184733746";

#[derive(Clone, Debug)]
pub struct PresencePayload { pub details: String, pub state: String, pub start_ts: u64 }

#[derive(Clone)]
pub struct DiscordRpc { tx: Sender<PresencePayload> }

impl Default for DiscordRpc {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel::<PresencePayload>();
        thread::spawn(move || {
            let mut latest: Option<PresencePayload> = None;
            loop {
                while let Ok(msg) = rx.try_recv() { latest = Some(msg); }
                if let Some(ref payload) = latest { let _ = push_ipc_activity(payload); }
                match rx.recv_timeout(Duration::from_secs(15)) {
                    Ok(msg) => latest = Some(msg),
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        });
        Self { tx }
    }
}

impl DiscordRpc {
    pub fn update(&self, mc_ver: &str, loader: &str, mod_count: usize, playing: bool) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let details = if playing { format!("Играет в Minecraft {} ({})", mc_ver, loader) } else { format!("Настраивает сборку {} ({})", mc_ver, loader) };
        let state = format!("{} модов • Madness Launcher", mod_count);
        let _ = self.tx.send(PresencePayload { details, state, start_ts: now });
    }
}

fn encode_frame(opcode: u32, payload: &serde_json::Value) -> Option<Vec<u8>> {
    let body = serde_json::to_vec(payload).ok()?;
    let mut buf = Vec::with_capacity(8 + body.len());
    buf.extend_from_slice(&opcode.to_le_bytes());
    buf.extend_from_slice(&(body.len() as u32).to_le_bytes());
    buf.extend_from_slice(&body);
    Some(buf)
}

#[cfg(unix)]
fn push_ipc_activity(p: &PresencePayload) -> std::io::Result<()> {
    use std::os::unix::net::UnixStream;
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_owned());
    let mut stream = (0..10).find_map(|i| UnixStream::connect(format!("{}/discord-ipc-{}", runtime, i)).ok());
    let Some(mut s) = stream.take() else { return Ok(()); };
    let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
    s.write_all(&encode_frame(0, &json!({ "v": 1, "client_id": DISCORD_APP_ID })).unwrap_or_default())?;
    let mut hdr = [0u8; 8];
    s.read_exact(&mut hdr)?;
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    let mut discard = vec![0u8; len.min(8192)];
    let _ = s.read_exact(&mut discard);
    let act = json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": { "details": p.details, "state": p.state, "timestamps": { "start": p.start_ts } } },
        "nonce": format!("{}", p.start_ts)
    });
    if let Some(frame) = encode_frame(1, &act) { s.write_all(&frame)?; }
    Ok(())
}

#[cfg(windows)]
fn push_ipc_activity(p: &PresencePayload) -> std::io::Result<()> {
    use std::fs::OpenOptions;
    let mut pipe = (0..10).find_map(|i| OpenOptions::new().read(true).write(true).open(format!(r"\\?\pipe\discord-ipc-{}", i)).ok());
    let Some(mut f) = pipe.take() else { return Ok(()); };
    f.write_all(&encode_frame(0, &json!({ "v": 1, "client_id": DISCORD_APP_ID })).unwrap_or_default())?;
    let mut hdr = [0u8; 8];
    f.read_exact(&mut hdr)?;
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    let mut discard = vec![0u8; len.min(8192)];
    let _ = f.read_exact(&mut discard);
    let act = json!({
        "cmd": "SET_ACTIVITY",
        "args": { "pid": std::process::id(), "activity": { "details": p.details, "state": p.state, "timestamps": { "start": p.start_ts } } },
        "nonce": format!("{}", p.start_ts)
    });
    if let Some(frame) = encode_frame(1, &act) { f.write_all(&frame)?; }
    Ok(())
}

pub fn build_rich_status(tab_name: &str, inst_name: Option<&str>, mod_count: usize, playing_track: Option<&str>) -> String {
    if let Some(tr) = playing_track {
        return format!("Слушает {} (винил)", tr);
    }
    if tab_name == "Graph" {
        return "Пытается разобраться в зависимостях".to_owned();
    }
    if let Some(name) = inst_name {
        if mod_count >= 150 {
            return format!("Играет в {} (хардкор, {} модов)", name, mod_count);
        }
        return format!("Собирает «{}» ({} модов)", name, mod_count);
    }
    "В главном меню Madness Launcher".to_owned()
}
