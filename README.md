# Madness Launcher `v1.0.0`

**Нативный, сверхбыстрый Minecraft-лаунчер на Rust (`eframe` / `egui`) для Linux и Windows.**  
Создан как лёгкая, отзывчивая альтернатива тяжеловесным Electron/Java-лаунчерам: мгновенный запуск (< 20 мс), дедупликация модов через **Content-Addressable Storage (CAS)** с жёсткими ссылками, глубокий **резолвер конфликтов графа зависимостей** и встроенный **Crash Analyzer**.

---

## Ключевые возможности `v1.0.0`

### Архитектура и производительность
* **Мгновенный старт и «⚡ Быстрый старт»:** асинхронный прогрев списков версий и профилей в фоновом потоке без блокировки интерфейса; запуск последней активной сборки в один клик.
* **Content-Addressable Storage (CAS) по SHA-512:** все моды и зависимости кэшируются в `cache/mods/objects/<shard>/<sha512>.jar` и подключаются в сборки через **жёсткие ссылки (`std::fs::hard_link`)** с фоллбэком на копирование для разных дисков/non-NTFS. Встроенный **сборщик мусора (GC)** по счётчику ссылок (`nlink`) и живой счётчик **«Сэкономлено места»** на главном экране.
* **Криптографическая верификация целостности:** проверка **SHA-1** для всех ассетов, библиотек и клиента Minecraft, а также **SHA-512** для всех файлов из Modrinth.
* **Портативная Java в один клик:** автоматическое скачивание и распаковка **Adoptium Temurin JDK (Java 17 / Java 21)** в директорию лаунчера.
* **Оптимизация под Linux & NVIDIA:** поддержка Wayland/X11 и автоматический режим **NVIDIA PRIME Offload** (`__NV_PRIME_RENDER_OFFLOAD=1`).

### Загрузчики, модпаки и управление зависимостями
* **Vanilla, Fabric и нативный NeoForge:** автоматическое определение версий, установка профиля и запуск `BootstrapLauncher` через `maven.neoforged.net`.
* **Глубокий Граф Зависимостей и Резолвер Конфликтов (`conflict_solver`):**
  * Инспекция `fabric.mod.json` (включая `provides` и вложенные `Jar-in-Jar` библиотеки) и официальный парсер `toml` для Forge / NeoForge (`mods.toml`, `neoforge.mods.toml`).
  * Строгая проверка диапазонов версий **SemVer** (`^`, `~`, `>=`, `<=`, `x`, `*`) и **Maven/Ivy** (`[1.20.1, 1.21)`).
  * Поиск циклических зависимостей линейным алгоритмом **Tarjan SCC** и кнопки исправления в 1 клик.
* **Рекурсивный BFS-загрузчик зависимостей:** при установке мода автоматически докачивает обязательные библиотеки (`required`) с защитой от циклов.
* **Батч-обновление модов в 1 клик:** проверка обновлений по `POST /v2/version_files/update` и массовое обновление через CAS.
* **Импорт и экспорт `.mrpack`:** полноценная поддержка формата Modrinth Pack v1 (включая упаковку `overrides/`, конфигов, локальных модов и иконки сборки).
* **Каталоги Modrinth с пагинацией и сортировкой:** поиск модов, модпаков, ресурспаков и шейдеров с фильтрацией под версию и загрузчик активной сборки.

### Аккаунты и диагностика
* **Microsoft OAuth Device Flow + `refresh_token`:** вход по одноразовому коду с сохранением `refresh_token` и молчаливым автообновлением сессии перед запуском игры, плюс полноценный **оффлайн-режим** с генерацией RFC 4122 v3 UUID.
* **Умный Crash Analyzer:** автоматический анализ `crash-reports` и живого потока `stdout`/`stderr` при падении JVM (распознаёт `OutOfMemoryError`, конфликты `Mixin`, нехватку библиотек, несовместимость Java/OpenGL) с кнопками автоисправления в один клик.

---

## Установка и сборка из исходников

### Готовые сборки
Скачайте актуальный бинарник для **Linux (`x86_64`)** или **Windows (`x86_64`)** со страницы **[GitHub Releases](https://https://github.come3chant1x/madness-launcher/releases/latest)**.

### Сборка из исходников (Rust 1.85+)

```bash
# Зависимости для Linux (Debian / Ubuntu / Arch / Fedora)
# Arch Linux: sudo pacman -S --needed base-devel openssl gtk3 libxkbcommon libxcb
# Ubuntu/Debian: sudo apt install -y build-essential libssl-dev libgtk-3-dev libxkbcommon-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev

git clone https://https://github.come3chant1x/madness-launcher.git
cd madness-launcher
cargo build --release
sudo install -Dm755 target/release/madness-launcher /usr/local/bin/madness-launcher
```

---

## Структура проекта

| Модуль | Назначение |
| :--- | :--- |
| `src/cas.rs` | Content-Addressable Storage (`SHA-512`), `hard_link`, рефкаунт GC и статистика экономии места |
| `src/conflict_solver.rs` | Инспекция JAR / Jar-in-Jar / TOML, SemVer/Maven парсер и поиск циклов Tarjan SCC |
| `src/deps_resolver.rs` | Рекурсивный BFS-резолвер обязательных зависимостей Modrinth |
| `src/mod_updater.rs` | Массовая проверка и обновление модов сборки через Modrinth Batch API |
| `src/crash_analyzer.rs` | Автоматический анализатор краш-логов JVM и стектрейсов с 1-клик фиксами |
| `src/neoforge.rs` & `src/runner.rs` | Установка и запуск Vanilla, Fabric и NeoForge с SHA-1 проверкой ассетов |
| `src/auth.rs` | Авторизация Microsoft Device Flow, молчаливое обновление `refresh_token` и оффлайн-профили |
| `src/java_installer.rs` | Загрузка и установка портативных сборок Adoptium Temurin JDK 17 / 21 |
| `src/mrpack.rs` & `src/mrpack_export.rs` | Импорт и экспорт сборок в формате Modrinth `.mrpack` |
| `src/ui.rs` & `src/ui_catalog.rs` | Графический интерфейс на `eframe`/`egui` с пагинацией и адаптивными карточками |
