# ᚦ DecoSentryPro v4.0

<p align="center">
  <img src="https://img.shields.io/badge/UI-WPF_/_XAML-orange?style=for-the-badge&logo=windows" alt="UI">
  <img width="48" height="34" alt="1c_small" src="https://github.com/user-attachments/assets/ec4acbca-f121-4b9f-8b68-b77ea74a241a" />
  <img src="https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge" alt="License">
</p>

[![OpenYellow](https://openyellow.openintegrations.dev/data/badges/1217252435.png)](https://openyellow.org/grid?filter=top&repo=1217252435)

---

## ᚠ Описание / Description

**[RU]** **DecoSentryPro** — локальный инструмент мониторинга Mesh-сетей TP-Link Deco (10+ узлов). Нативное приложение на **Rust и egui** с интеграцией в **«1С:Предприятие 8.3»** через JSON. В репозитории также сохранена PowerShell/WPF-реализация.

**[EN]** **DecoSentryPro** is a local monitoring tool for TP-Link Deco mesh networks (10+ nodes). It includes a native **Rust/egui** application with **1C:Enterprise 8.3** JSON integration, while retaining the earlier PowerShell/WPF implementation.

> [!IMPORTANT]
> **[RU]** Разработано в рамках системы автоматизации для **ЦССВ №11**.
> **[EN]** Developed as part of the infrastructure automation system for **CSSV #11**

---

## ᚱ Демонстрация / Demo
<p align="center">
  <img src="assets/demo.gif" alt="DecoSentryPro UI Neon Demo" width="800">
  <br>
  <i>Интерфейс "Neon" WPF в действии / "Neon" WPF interface in action</i>
</p>

---

## ᚼ Ключевые возможности / Key Features

*   **ᛋ Real-time Monitoring:** 
    *   (RU) Проверка доступности узлов через .NET с подсчетом процента аптайма
    *   (EN) Node availability checks via .NET with real-time uptime tracking
*   **ᛗ IaC Approach:** 
    *   (RU) Конфигурация всей сети через один `config.json`
    *   (EN) Configuration-driven architecture via `config.json`
*   **ᚲ Custom UI:** 
    *   (RU) Современный "Neon" дашборд (WPF/XAML), написанный в PowerShell ISE
    *   (EN) Modern "Neon" WPF dashboard developed in PowerShell ISE
*   **ᛒ Data Export & 1C Sync:** 
    *   (RU) Автоматическая генерация CSV-отчетов для АХЧ и JSON-файла обмена (`DECO_1C_EXCHANGE.json`) для 1С
    *   (EN) Automated CSV reporting and JSON exchange file generation (`DECO_1C_EXCHANGE.json`) for 1C:Enterprise

---

## ᛏ Технический стек / Technical Stack

*   **Core application:** Rust (edition 2021)
*   **Desktop UI:** egui / eframe
*   **Async runtime:** Tokio
*   **Serialization & export:** Serde, JSON, CSV
*   **Enterprise Integration:** 1C:Enterprise 8.3 (BSL / JSON Exchange)
*   **Legacy implementation:** PowerShell 5.1 / WPF
*   **CI:** GitHub Actions (Rust build and BSL static analysis)

---

## ᛄ Интеграция с 1С:Предприятие 8.3 / 1C:Enterprise Integration

**[RU]** **DecoSentryPro** формирует структурированный файл обмена **`DECO_1C_EXCHANGE.json`** (UTF-8 без BOM) для загрузки статистики доступности узлов в конфигурации на базе **«1С:Предприятие 8.3»**:
*   **Автоматическая выгрузка:** файл обновляется на Рабочем столе каждые 30 секунд в режиме «Мониторинг сети»
*   **Ручная выгрузка:** создаётся вместе с CSV-отчётом при нажатии кнопки «Выгрузить для АХЧ»
*   **Модуль загрузки (BSL):** готовый код для парсинга файла и записи в регистр сведений `СостояниеУзловDeco` доступен в [`integrations/1c/DecoSentryImport.bsl`](integrations/1c/DecoSentryImport.bsl)

**[EN]** **DecoSentryPro** exports a structured **`DECO_1C_EXCHANGE.json`** file (UTF-8 without BOM) for importing mesh node availability metrics into **1C:Enterprise 8.3** configurations:
*   **Automatic Sync:** updated on the Desktop every 30 seconds while Network Monitoring mode is active.
*   **Manual Export:** generated alongside the CSV report when clicking the export button
*   **1C Import Module (BSL):** ready-to-use BSL code for parsing the JSON file and writing to the `СостояниеУзловDeco` information register is located at [`integrations/1c/DecoSentryImport.bsl`](integrations/1c/DecoSentryImport.bsl)

<details>
<summary><b>Пример структуры / JSON Exchange Format (DECO_1C_EXCHANGE.json)</b></summary>

```json
{
  "ExportDate": "2026-04-13T13:15:00",
  "HostName": "ADMIN-PC",
  "Version": "4.0.0",
  "Nodes": [
    {
      "MAC": "f0-a7-31-b8-f1-78",
      "Name": "Каб. 21",
      "IP": "192.168.31.103",
      "Status": "Online",
      "UptimePercent": 100,
      "TotalChecks": 45
    }
  ]
}
```
</details>

---

## ᚦ Структура проекта / Project Structure

*   `src/` — Rust application, network discovery, ping and export modules
*   `config/config.example.json` — Example node configuration
*   `src/main.ps1` — Legacy PowerShell/WPF implementation
*   `integrations/1c/DecoSentryImport.bsl` — 1C:Enterprise 8.3 import module / Модуль загрузки для 1С
*   `assets/` — Media resources / Медиа ресурсы
*   `DecoSentryPro_v4.exe` — Standalone binary / Скомпилированный файл

---

## ᚢ Автор / Author
**MChuvilevM** — Системный администратор | Разработчик 1С *(System Administrator | 1C:Enterprise Developer)*
