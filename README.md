# ⚡ Madness Launcher (`ml`)

![Rust](https://shields.io)
![Platform](https://shields.io)
![License](https://shields.io)

[Русский](#-описание-проекта) | [English](#-project-overview)

---

## 🇷🇺 Описание проекта

**Madness Launcher** — сверхлёгкий нативный лаунчер Minecraft и менеджер сборок на **Rust** (`eframe` / `egui`). Спроектирован для мгновенного отклика, минимального расхода ОЗУ (< 100 МБ) и удобной работы на Linux (Arch Linux, Wayland/XWayland, NVIDIA PRIME / AMD / Intel).

### ✨ Основные возможности
- **Живые логи игры (`📜 Логи`)**: перехват `stdout` и `stderr` процесса JVM в реальном времени с кольцевым буфером на 5000 строк, цветовой подсветкой (`Info` / `Warn` / `Error`), поиском, автоскроллом и записью в `logs/latest.log`.
- **Двойная авторизация**:
  - Официальный вход через **Microsoft OAuth2 (Device Code Flow)** с защищённым хранением сессии (`0600`) и превью скина.
  - **Оффлайн-режим** с валидацией никнейма (`[a-zA-Z0-9_]{3,16}`) и генерацией канонического **UUID v3**.
- **Изолированные сборки и каталоги Modrinth**:
  - Асинхронный поиск и установка **модов**, **модпаков (`.mrpack`)**, **ресурспаков** и **шейдеров** без зависания интерфейса.
  - Защита от Path Traversal в `.mrpack` и проверка целостности файлов по **SHA-512 / SHA-1**.
  - Индикация уже установленных модов (`✅ Установлен`), выбор конкретных версий и управление модами сборки (`Вкл / Выкл / Удалить`).
- **Умный запуск JVM**:
  - Автовыбор **Java 21** (MC ≤ 1.21.x) или **Java 27** (MC 26.x+), распаковка нативных `.so` библиотек для старых версий Minecraft (1.12–1.18) и опциональный режим **NVIDIA PRIME Render Offload**.

### ⚡ Почему не Prism Launcher?
- **Потребление памяти и старт**: один статически слинкованный бинарник на Rust без тяжёлого рантайма Qt/C++ — лаунчер открывается мгновенно и занимает меньше **100 МБ ОЗУ** даже с открытыми логами и каталогом.
- **Ничего лишнего**: встроенный каталог Modrinth, живая консоль крашей и редактор JVM-флагов доступны сразу из коробки без настройки десятков подменю.

### 🛠 Сборка и установка
```bash
git clone https://github.com
cd madness-launcher
cargo build --release

# Установка в систему
sudo install -Dm755 target/release/madness-launcher /usr/local/bin/madness-launcher
sudo ln -sf /usr/local/bin/madness-launcher /usr/local/bin/ml
```

---

## 🇺🇸 Project Overview

**Madness Launcher** is an ultra-lightweight, native Minecraft launcher and instance manager written in **Rust** (`eframe` / `egui`), engineered for low memory footprint (< 100 MB RAM) and speed on Linux.

### ✨ Key Features
- **Live Game Console (`📜 Logs`)**: real-time `stdout`/`stderr` capture with a 5,000-line ring buffer, `Info`/`Warn`/`Error` filtering, search, auto-scroll, and `logs/latest.log` output.
- **Dual Authentication**: Microsoft OAuth2 (Device Code Flow) with `0600` token storage and Offline mode with canonical UUID v3.
- **Async Modrinth Integration**: non-blocking search and installation for mods, `.mrpack` modpacks (with Path Traversal protection), resource packs, and shaders with SHA-512/SHA-1 verification.

### 🛠 Build from Source
```bash
git clone https://github.com
cd madness-launcher
cargo build --release
```

## 📄 License
Distributed under the **MIT License**. See [`LICENSE`](LICENSE).
