# testing-web-applications

Пример автоматизированного тестирования веб-приложения.

Проект демонстрирует связку **Rust** + экосистема **[Playhard](https://crates.io/crates/playhard)** (headless-браузер, CDP, автоматизация страниц) для сценария «открыть сайт → выбрать тип транспорта → нажать кнопку → извлечь данные из DOM».

## Назначение

1. Запускает headless Chromium через Playhard.
2. Циклически открывает страницу сайта.
3. Для каждого типа транспорта выбирает значение в `<select>`, отправляет форму и парсит результат JavaScript-инъекцией из блока `#bridgelines`.
4. Выводит собранный список мостов в консоль и повторяет цикл через заданный интервал.

Подходит как учебный шаблон E2E-тестирования внешнего веб-приложения в Rust без Selenium/Playwright на Python.

## Требования

| Компонент | Описание |
|-----------|----------|
| **Rust** | toolchain с edition 2024 (см. `rust-toolchain` при необходимости) |
| **Chromium/Chrome** | используется Playhard Launcher (путь определяется крейтом `playhard-launcher`) |

## Структура проекта

```
testing-web-applications/
├── Cargo.toml          # зависимости: playhard, tokio, env_logger, …
└── src/
    ├── main.rs         # главный цикл, таймауты, оркестрация
    ├── my_browser.rs   # обёртка над Browser/Page Playhard
    └── mor_bridge.rs   # сценарий получения данных
```

## Запуск

Перед запуском рекомендуется включить логирование:

**Windows (cmd):**

```bat
set RUST_LOG=info
cargo run --release
```

**Windows (PowerShell):**

```powershell
$env:RUST_LOG = "info"
cargo run --release
```

**Linux / macOS:**

```bash
export RUST_LOG=info
cargo run --release
```


## Конфигурация (константы в коде)

| Параметр | Файл | Значение по умолчанию | Смысл |
|----------|------|----------------------|--------|
| `TIME_OUT_BETWEEN_RUN` | `main.rs` | 180 с | Пауза между полными циклами сбора |
| `MAX_TRY_GET_PAGES` | `main.rs` | 100 | Макс. попыток на один тип моста |
| `TIME_BETWEEN_PAGES` | `main.rs` | 5 с | Пауза между повторными попытками |





