# ᚦ DecoSentryPro v4.0

<p align="center">
  <img src="https://img.shields.io/badge/PS_5.1-LEGACY-blue?style=for-the-badge&logo=powershell" alt="PS 5.1">
  <img src="https://img.shields.io/badge/IDE-PowerShell_ISE-red?style=for-the-badge&logo=powershell" alt="ISE">
  <img src="https://img.shields.io/badge/UI-WPF_/_XAML-orange?style=for-the-badge&logo=windows" alt="UI">
  [![1C:Enterprise 8.3](https://img.shields.io/badge/1С:Предприятие-8.3_BSL-FFCC00?style=plastic&labelColor=E30613&logoColor=white)](https://github.com/MChuvilevM/1C-chestny-znak-warehouse)
  <img src="https://img.shields.io/badge/License-MIT-yellow?style=for-the-badge" alt="License">
</p>

---

## ᚠ Описание / Description

**[RU]** **DecoSentryPro** — инструмент автоматизации инфраструктуры для мониторинга Mesh-сетей TP-Link Deco (10+ узлов). Локальное решение на базе **PowerShell 5.1**, заменяющее облачные аналоги и поддерживающее интеграцию с **«1С:Предприятие 8.3»**

**[EN]** **DecoSentryPro** is an infrastructure automation tool for monitoring TP-Link Deco mesh networks (10+ nodes) A standalone solution built on **PowerShell 5.1** to replace cloud-based monitoring, featuring **1C:Enterprise 8.3** data exchange support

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

*   **Logic:** PowerShell 5.1 (Advanced Scripting)
*   **Enterprise Integration:** 1C:Enterprise 8.3 (BSL / JSON Exchange)
*   **IDE:** PowerShell ISE
*   **Frontend:** XAML / Windows Presentation Foundation (WPF)
*   **Data:** JSON (Config & 1C Exchange), CSV (Reporting)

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

*   `main.ps1` — Core application logic / Основная логика
*   `config.json` — Network topology / Топология сети
*   `integrations/1c/DecoSentryImport.bsl` — 1C:Enterprise 8.3 import module / Модуль загрузки для 1С
*   `assets/` — Media resources / Медиа ресурсы
*   `DecoSentryPro_v4.exe` — Standalone binary / Скомпилированный файл

---

## ᚢ Автор / Author
**MChuvilevM** — Системный администратор | Разработчик 1С *(System Administrator | 1C:Enterprise Developer)*
