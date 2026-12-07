# ⚡ Madness Launcher (`ml`)

[Русский](#-описание-проекта) | [English](#-project-overview)

---

## 🇷🇺 Описание проекта

**Madness Launcher** — лёгкий нативный лаунчер Minecraft и менеджер сборок, написанный на **Rust** (`eframe` / `egui`). Спроектирован для высокой производительности и минимального потребления оперативной памяти на Linux (Arch Linux, Wayland/XWayland, NVIDIA Optimus).

### ✨ Основные возможности
- **Двойная авторизация**:
  - Официальный вход через **Microsoft OAuth2 (Device Code Flow)** с автоматическим сохранением лицензионной сессии и загрузкой скина игрока.
  - **Оффлайн-режим** с генерацией канонического **UUID v3** (`MD5("OfflinePlayer:<nick>")`) и быстрым переключением профилей в один клик.
- **Изолированные сборки (Инстансы)**:
  - У каждой сборки собственные директории `mods/`, `resourcepacks/`, `shaderpacks/`, `config/` и `saves/` при общих `assets/` и `libraries/`.
  - Редактор инстанса: индивидуальное выделение ОЗУ, кастомные флаги JVM, переименование, смена версии ядра и загрузчика.
- **Интеграция с Modrinth API**:
  - Поиск и установка **модов**, **модпаков (`.mrpack`)**, **ресурспаков** и **шейдеров** с кэшированием иконок в памяти и на диске.
  - Выбор конкретной версии файла перед скачиванием и смена версий установленных модов с проверкой целостности **SHA-512 / SHA-1** и атомарной заменой файлов.
  - Управление модами сборки (`Вкл / Выкл / Удалить`).
- **Умный запуск JVM**:
  - Автоматический подбор версии Java (**Java 21** для Minecraft ≤ 1.21.x, **Java 27** для Minecraft 26.x+), дедупликация библиотек в classpath и переменные окружения NVIDIA PRIME Render Offload.

### 📸 Скриншоты
> *Добавьте скриншоты в папку `docs/` и обновите ссылки ниже перед публикацией:*
> - `docs/play.png` — Менеджер сборок и профилей
> - `docs/catalog.png` — Каталог модов, шейдеров и ресурспаков Modrinth

### 🛠 Сборка и установка
```bash
git clone https://github.com
cd madness-launcher
cargo build --release

# Установка в систему (опционально)
sudo install -Dm755 target/release/madness-launcher /usr/local/bin/madness-launcher
sudo ln -sf /usr/local/bin/madness-launcher /usr/local/bin/ml
```

---

## 🇺🇸 Project Overview

**Madness Launcher** is a lightweight, native Minecraft launcher and instance manager built in **Rust** (`eframe` / `egui`), optimized for low memory footprint and speed on Linux.

### ✨ Key Features
- **Dual Authentication**:
  - Official **Microsoft OAuth2 (Device Code Flow)** login with persistent session storage and skin preview.
  - **Offline mode** with canonical **UUID v3** (`MD5("OfflinePlayer:<nick>")`) generation and instant profile switching.
- **Isolated Instances**:
  - Per-instance `mods/`, `resourcepacks/`, `shaderpacks/`, `config/`, and `saves/` sharing common `assets/` and `libraries/`.
  - Instance editor with custom RAM allocation, JVM arguments, and loader version switching.
- **Modrinth API Integration**:
  - Search and install **mods**, **modpacks (`.mrpack`)**, **resource packs**, and **shaders** with async icon caching.
  - Version picker with **SHA-512 / SHA-1** checksum verification and atomic file replacement.
  - Built-in mod manager (`Enable / Disable / Delete`).

### 🛠 Build from Source
```bash
git clone https://github.com
cd madness-launcher
cargo build --release
```

## 📄 License
Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for more information.
