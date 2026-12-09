use std::time::{SystemTime, UNIX_EPOCH};

pub struct LaunchScheduler {
    pub enabled: bool,
    pub target_hour: u32,
    pub target_min: u32,
    pub last_fired_day: u64,
}

impl Default for LaunchScheduler {
    fn default() -> Self {
        Self {
            enabled: false,
            target_hour: 18,
            target_min: 0,
            last_fired_day: u64::MAX,
        }
    }
}

impl LaunchScheduler {
    /// Возвращает (текущий_день, текущий_час, текущая_минута, текущая_секунда) по локальному времени (UTC+6)
    pub fn local_hms() -> (u64, u32, u32, u32) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
            + 6 * 3600;
        let day = (secs.div_euclid(86400)) as u64;
        let rem = secs.rem_euclid(86400) as u32;
        (day, rem / 3600, (rem % 3600) / 60, rem % 60)
    }

    pub fn countdown_text(&self) -> String {
        let (_, h, m, s) = Self::local_hms();
        let now_sec = h * 3600 + m * 60 + s;
        let tgt_sec = (self.target_hour % 24) * 3600 + (self.target_min % 60) * 60;
        let diff = if tgt_sec >= now_sec {
            tgt_sec - now_sec
        } else {
            86400 - now_sec + tgt_sec
        };
        format!("{:02}:{:02}:{:02}", diff / 3600, (diff % 3600) / 60, diff % 60)
    }

    /// Проверяет, не наступило ли время запуска. Возвращает true ровно один раз при срабатывании.
    pub fn poll_should_launch(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        let (day, h, m, _) = Self::local_hms();
        if h == (self.target_hour % 24) && m == (self.target_min % 60) && self.last_fired_day != day {
            self.last_fired_day = day;
            self.enabled = false;
            return true;
        }
        false
    }
}
