use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone)]
pub struct RunningClient {
    pub pid: u32,
    pub instance_id: String,
    pub instance_name: String,
    pub profile_nick: String,
    pub started_at: Instant,
    pub afk_stop: Arc<AtomicBool>,
}

pub type SharedClients = Arc<Mutex<Vec<RunningClient>>>;

pub fn new_shared_clients() -> SharedClients {
    Arc::new(Mutex::new(Vec::new()))
}

pub fn cleanup_dead(clients: &SharedClients) {
    if let Ok(mut list) = clients.lock() {
        list.retain(|c| {
            let alive = crate::afk_timer::is_pid_alive(c.pid);
            if !alive {
                c.afk_stop.store(true, Ordering::Relaxed);
            }
            alive
        });
    }
}

pub fn register_client(clients: &SharedClients, client: RunningClient) {
    cleanup_dead(clients);
    if let Ok(mut list) = clients.lock() {
        list.push(client);
    }
}

pub fn unregister_pid(clients: &SharedClients, pid: u32) {
    if let Ok(mut list) = clients.lock() {
        for c in list.iter().filter(|c| c.pid == pid) {
            c.afk_stop.store(true, Ordering::Relaxed);
        }
        list.retain(|c| c.pid != pid);
    }
}
