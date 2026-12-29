use crate::logs::SharedLogs;
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfkAction {
    MouseMove,
    KeyTap,
    Both,
}

impl AfkAction {
    pub const ALL: [Self; 3] = [Self::MouseMove, Self::KeyTap, Self::Both];
    pub fn label(self) -> &'static str {
        match self {
            Self::MouseMove => "Движение мыши",
            Self::KeyTap => "Нажатие клавиши",
            Self::Both => "Мышь + клавиша",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct AfkConfig {
    pub enabled: bool,
    pub interval_sec: u64,
    pub verify_timeout_sec: u64,
    pub action: AfkAction,
    pub randomize: bool,
}

impl Default for AfkConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            interval_sec: 10,
            verify_timeout_sec: 3,
            action: AfkAction::Both,
            randomize: true,
        }
    }
}

pub fn is_pid_alive(pid: u32) -> bool {
    if pid == 0 { return false; }
    #[cfg(unix)]
    {
        std::path::Path::new(&format!("/proc/{}", pid)).exists()
    }
    #[cfg(windows)]
    {
        Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(false)
    }
}

pub fn is_pid_focused(pid: u32) -> bool {
    if pid == 0 { return false; }
    #[cfg(unix)]
    {
        if let Ok(out) = Command::new("xdotool").args(["getactivewindow", "getwindowpid"]).output() {
            if out.status.success() {
                if let Ok(active_pid) = String::from_utf8_lossy(&out.stdout).trim().parse::<u32>() {
                    return active_pid == pid;
                }
            }
        }
        if let Ok(out) = Command::new("xprop").args(["-root", "_NET_ACTIVE_WINDOW"]).output() {
            let s = String::from_utf8_lossy(&out.stdout);
            if let Some(win_id) = s.split_whitespace().last().filter(|w| w.starts_with("0x") && *w != "0x0") {
                if let Ok(wp) = Command::new("xprop").args(["-id", win_id, "_NET_WM_PID"]).output() {
                    let ws = String::from_utf8_lossy(&wp.stdout);
                    if let Some(p_str) = ws.split('=').nth(1) {
                        if let Ok(active_pid) = p_str.trim().parse::<u32>() {
                            return active_pid == pid;
                        }
                    }
                }
            }
        }
        false
    }
    #[cfg(windows)]
    {
        let ps = "$sig='[DllImport(\"user32.dll\")]public static extern IntPtr GetForegroundWindow();[DllImport(\"user32.dll\")]public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p);';$t=Add-Type -MemberDefinition $sig -Name W -Namespace N -PassThru;$p=0;$null=$t::GetWindowThreadProcessId($t::GetForegroundWindow(),[ref]$p);$p";
        Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", ps])
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u32>().ok())
            .map(|active_pid| active_pid == pid)
            .unwrap_or(false)
    }
}

fn send_input_action(action: AfkAction, step_idx: u64) {
    let dir = if step_idx % 2 == 0 { 1 } else { -1 };
    #[cfg(unix)]
    {
        if matches!(action, AfkAction::MouseMove | AfkAction::Both) {
            let _ = Command::new("xdotool").args(["mousemove_relative", "--", &(2 * dir).to_string(), "0"]).status();
            let _ = Command::new("xdotool").args(["mousemove_relative", "--", &(-2 * dir).to_string(), "0"]).status();
        }
        if matches!(action, AfkAction::KeyTap | AfkAction::Both) {
            let _ = Command::new("xdotool").args(["key", "Shift_L"]).status();
        }
    }
    #[cfg(windows)]
    {
        let ps = match action {
            AfkAction::MouseMove => format!("Add-Type -AssemblyName System.Windows.Forms;$p=[System.Windows.Forms.Cursor]::Position;[System.Windows.Forms.Cursor]::Position=New-Object System.Drawing.Point(($p.X+{}),$p.Y);Start-Sleep -Milliseconds 30;[System.Windows.Forms.Cursor]::Position=$p", 2 * dir),
            AfkAction::KeyTap => "Add-Type -AssemblyName System.Windows.Forms;[System.Windows.Forms.SendKeys]::SendWait('+')".to_owned(),
            AfkAction::Both => format!("Add-Type -AssemblyName System.Windows.Forms;$p=[System.Windows.Forms.Cursor]::Position;[System.Windows.Forms.Cursor]::Position=New-Object System.Drawing.Point(($p.X+{}),$p.Y);[System.Windows.Forms.Cursor]::Position=$p;[System.Windows.Forms.SendKeys]::SendWait('+')", 2 * dir),
        };
        let _ = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &ps]).status();
    }
}

fn pseudo_jitter(seed: u64, max_jitter: u64) -> u64 {
    if max_jitter == 0 { return 0; }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos() as u64).unwrap_or(0);
    (now ^ seed.wrapping_mul(6364136223846793005)) % (max_jitter + 1)
}

pub fn spawn_for_pid(pid: u32, cfg: AfkConfig, stop_flag: Arc<AtomicBool>, logs: SharedLogs) {
    if !cfg.enabled || pid == 0 { return; }
    thread::spawn(move || {
        let mut tick = 0u64;
        let base_interval = cfg.interval_sec.max(3);
        let verify_wait = cfg.verify_timeout_sec.clamp(1, 15);

        while !stop_flag.load(Ordering::Relaxed) && is_pid_alive(pid) {
            let jitter = if cfg.randomize { pseudo_jitter(tick, (base_interval / 4).max(1)) } else { 0 };
            let total_sleep = base_interval + jitter;
            for _ in 0..(total_sleep * 5) {
                if stop_flag.load(Ordering::Relaxed) || !is_pid_alive(pid) { return; }
                thread::sleep(Duration::from_millis(200));
            }
            if stop_flag.load(Ordering::Relaxed) || !is_pid_alive(pid) { break; }

            if !is_pid_focused(pid) {
                if let Ok(mut lg) = logs.lock() {
                    lg.push_line("[AFK] Тик пропущен (окно игры не в фокусе)".to_owned(), false);
                }
                tick += 1;
                continue;
            }

            send_input_action(cfg.action, tick);
            if let Ok(mut lg) = logs.lock() {
                lg.push_line("[AFK] Тик отправлен".to_owned(), false);
            }

            thread::sleep(Duration::from_secs(verify_wait));
            if !stop_flag.load(Ordering::Relaxed) && is_pid_alive(pid) && !is_pid_focused(pid) {
                if let Ok(mut lg) = logs.lock() {
                    lg.push_line("[AFK] Повторная проверка: окно потеряло фокус, ожидание".to_owned(), false);
                }
            }
            tick += 1;
        }
    });
}
