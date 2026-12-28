# Сторонні компоненти (Third-Party Notices)

AvgD використовує такі сторонні компоненти. Повні тексти ліцензій наведені у
відповідних пакетах та репозиторіях; нижче — скорочений перелік.

## Microsoft WebView2

- **WebView2Loader.dll / WebView2 Runtime** — © Microsoft Corporation.
  Розповсюджується згідно з умовами Microsoft Edge WebView2 Runtime
  (Evergreen) та Microsoft Software License Terms. Runtime зазвичай уже
  встановлений у Windows 10/11; якщо його немає, AvgD відкриває інтерфейс у
  браузері за замовчуванням.

## SQLite

- **SQLite** (вбудовано через `rusqlite` з `bundled`) — суспільне надбання
  (Public Domain). https://www.sqlite.org/copyright.html

## Бібліотеки Rust (основні)

Усі бібліотеки походять із crates.io та розповсюджуються на умовах MIT,
Apache-2.0, BSD-2-Clause/BSD-3-Clause, ISC, MPL-2.0 або Unicode-3.0 (залежно
від крейта). Повний перелік версій — у `Cargo.lock`.

| Крейт | Призначення | Ліцензія |
|-------|-------------|----------|
| axum, hyper, tower, tokio | локальний HTTP-сервер | MIT |
| reqwest, hyper-tls, native-tls, rustls | HTTP-клієнт | MIT / Apache-2.0 |
| wry, tao | вікно WebView2 | MIT / Apache-2.0 |
| rusqlite, libsqlite3-sys | SQLite | MIT / Apache-2.0 |
| serde, serde_json, toml | серіалізація | MIT / Apache-2.0 |
| scraper, regex, url, encoding_rs | розбір сторінок | MIT / Apache-2.0 / BSD |
| rust_xlsxwriter | експорт XLSX | MIT / Apache-2.0 |
| chrono | дати й час | MIT / Apache-2.0 |
| sha2, zip, flate2, futures-util | оновлення та архіви | MIT / Apache-2.0 |
| windows-sys | Windows API | MIT / Apache-2.0 |

## Шрифти та зображення

Застосунок не містить сторонніх шрифтів чи зображень; іконка AvgD створена
спеціально для проєкту.

## Дані

- **Реєстр НАЗК (ShortPEP, знімок 02.2025)** — публічні дані Національного
  агентства з питань запобігання корупції (data.gov.ua / НАЗК). AvgD не є
  офіційним продуктом НАЗК.
- Дані вбудованих HTTP-джерел отримуються з публічних сторінок відповідних
  органів; права на сторінки належать їхнім власникам.
