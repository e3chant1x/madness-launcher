use std::fmt;

#[derive(Debug, Clone)]
pub enum LauncherError {
    Network(String),
    ProxyInvalid(String),
    HashMismatch,
    JavaNotFound,
    NoSuchVersion,
    AuthFailed(String),
    PathTraversal,
    DiskFull,
    PermissionDenied,
    ModVersionNotFound,
    Io(String),
    Other(String),
}

impl LauncherError {
    pub fn human_message(&self) -> &'static str {
        match self {
            LauncherError::Network(_) => "Нет интернета или сервер не отвечает. Проверь подключение и прокси.",
            LauncherError::ProxyInvalid(_) => "Неверный формат прокси. Проверь адрес в настройках.",
            LauncherError::HashMismatch => "Файл скачался битым. Попробуй скачать ещё раз.",
            LauncherError::JavaNotFound => "Не найдена Java. Установи Java 21 или укажи путь в настройках.",
            LauncherError::NoSuchVersion => "Такой версии нет у Mojang. Выбери другую.",
            LauncherError::AuthFailed(_) => "Не удалось войти. Проверь, куплен ли Minecraft на этом аккаунте.",
            LauncherError::PathTraversal => "Ошибка безопасности архива. Файл повреждён.",
            LauncherError::DiskFull => "На диске нет места. Освободи немного памяти.",
            LauncherError::PermissionDenied => "Нет прав на запись файла. Проверь права папки.",
            LauncherError::ModVersionNotFound => "Подходящая версия файла не найдена под твою сборку.",
            LauncherError::Io(_) => "Ошибка чтения или записи файла на диске.",
            LauncherError::Other(_) => "Не удалось выполнить операцию. Подробности во вкладке «Логи».",
        }
    }

    pub fn technical_details(&self) -> Option<&str> {
        match self {
            LauncherError::Network(s)
            | LauncherError::ProxyInvalid(s)
            | LauncherError::AuthFailed(s)
            | LauncherError::Io(s)
            | LauncherError::Other(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn from_raw(raw: impl AsRef<str>) -> Self {
        let low = raw.as_ref().to_ascii_lowercase();
        if low.contains("path traversal") || low.contains("выходит за пределы") || low.contains("небезопасный путь") {
            LauncherError::PathTraversal
        } else if low.contains("хэш") || low.contains("hash") || low.contains("sha1") || low.contains("sha512") || low.contains("битым") {
            LauncherError::HashMismatch
        } else if low.contains("java") || low.contains("jvm") {
            LauncherError::JavaNotFound
        } else if low.contains("не найдена у mojang") || low.contains("no such version") {
            LauncherError::NoSuchVersion
        } else if low.contains("прокси") || low.contains("proxy") {
            LauncherError::ProxyInvalid(low)
        } else if low.contains("no space left") || low.contains("disk full") || low.contains("места") {
            LauncherError::DiskFull
        } else if low.contains("permission denied") || low.contains("отказано в доступе") {
            LauncherError::PermissionDenied
        } else if low.contains("подходящ") && low.contains("верс") {
            LauncherError::ModVersionNotFound
        } else if low.contains("xbox") || (low.contains("minecraft") && low.contains("профиль")) || low.contains("oauth") || low.contains("device_code") {
            LauncherError::AuthFailed(low)
        } else if low.contains("dns") || low.contains("connect") || low.contains("timed out") || low.contains("connection") || low.contains("reqwest") || low.contains("http") || low.contains("error sending request") {
            LauncherError::Network(low)
        } else if low.contains("no such file") || low.contains("is a directory") || low.contains("os error") {
            LauncherError::Io(low)
        } else {
            LauncherError::Other(low)
        }
    }

    pub fn to_user_string(&self) -> String {
        if let Some(detail) = self.technical_details() {
            eprintln!("[LAUNCHER ERR] {}: {}", self.human_message(), detail);
        }
        self.human_message().to_owned()
    }
}

impl fmt::Display for LauncherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.human_message())
    }
}

pub fn humanize_error_text(raw: &str) -> String {
    let clean = raw.trim().trim_start_matches('!').trim_start_matches("Ошибка:").trim();
    LauncherError::from_raw(clean).to_user_string()
}
