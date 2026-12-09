use crate::api::{base_dir, client, fetch_versions};
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Default)]
pub struct LocalServerState {
    pub running: bool,
    pub busy: bool,
    pub port: u16,
    pub online_mode: bool,
    pub motd: String,
    pub status: String,
    pub logs: Vec<String>,
    child: Option<Child>,
}

impl LocalServerState {
    pub fn new() -> Self {
        Self { port: 25565, online_mode: false, motd: "Madness Local Server".to_owned(), status: "Остановлен".to_owned(), ..Default::default() }
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        self.running = false;
        self.status = "Сервер остановлен".to_owned();
    }
}

pub fn spawn_start_server(state: Arc<Mutex<LocalServerState>>, mc_ver: String, ram_gb: u32, proxy_url: String) {
    let (port, online_mode, motd) = {
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        if st.running || st.busy { return; }
        st.busy = true;
        st.logs.clear();
        st.status = format!("Подготовка server.jar для MC {}...", mc_ver);
        (st.port, st.online_mode, st.motd.clone())
    };

    thread::spawn(move || {
        let res = prepare_and_spawn(&state, &mc_ver, ram_gb, port, online_mode, &motd, &proxy_url);
        if let Ok(mut st) = state.lock() {
            st.busy = false;
            if let Err(e) = res {
                st.running = false;
                st.status = format!("Ошибка сервера: {}", e);
            }
        }
    });
}

fn prepare_and_spawn(state: &Arc<Mutex<LocalServerState>>, mc_ver: &str, ram_gb: u32, port: u16, online_mode: bool, motd: &str, proxy: &str) -> Result<(), String> {
    let srv_dir = base_dir().join("local_server").join(mc_ver);
    fs::create_dir_all(&srv_dir).map_err(|e| e.to_string())?;
    let jar_path = srv_dir.join("server.jar");

    if !jar_path.is_file() {
        let list = fetch_versions(proxy)?;
        let entry = list.into_iter().find(|v| v.id == mc_ver).ok_or("Версия не найдена у Mojang")?;
        let http = client(proxy)?;
        let meta: Value = http.get(&entry.url).send().map_err(|e| e.to_string())?.json().map_err(|e| e.to_string())?;
        let srv_url = meta["downloads"]["server"]["url"].as_str().ok_or("У этой версии нет server.jar")?;
        let bytes = http.get(srv_url).send().map_err(|e| e.to_string())?.bytes().map_err(|e| e.to_string())?;
        fs::write(&jar_path, &bytes).map_err(|e| e.to_string())?;
    }

    fs::write(srv_dir.join("eula.txt"), "eula=true\n").map_err(|e| e.to_string())?;
    let props = format!("server-port={}\nonline-mode={}\nmotd={}\nmax-players=10\n", port, online_mode, motd);
    fs::write(srv_dir.join("server.properties"), props).map_err(|e| e.to_string())?;

    let mut child = Command::new("java")
        .current_dir(&srv_dir)
        .arg(format!("-Xmx{}G", ram_gb.min(8)))
        .arg("-jar")
        .arg("server.jar")
        .arg("nogui")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Не удалось запустить Java: {}", e))?;

    if let Some(out) = child.stdout.take() {
        let st_log = Arc::clone(state);
        thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Ok(mut st) = st_log.lock() {
                    if st.logs.len() > 200 { st.logs.remove(0); }
                    st.logs.push(line);
                }
            }
        });
    }

    if let Ok(mut st) = state.lock() {
        st.running = true;
        st.status = format!("Сервер MC {} запущен на 127.0.0.1:{}", mc_ver, port);
        st.child = Some(child);
    }
    Ok(())
}
