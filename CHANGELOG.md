# Changelog

## Unreleased

- programs: the script registers App Installer for the account before looking for winget; without
  that, winget was never found at the first logon and no program was installed
- log: at the first logon, features, optional components and apps are read again, and what Windows
  undid at the restart is logged as failed

## 0.1.0 (2026-12-14)

First version.

- `Draft`, `Config::try_from`, `generate`
- installation: language, keyboard, time zone, computer name, edition or key, local accounts, disk,
  Windows 11 requirements, first-run screens
- catalogue of 206 settings
- winget programs and scripts
- labels and messages in English and French
- pure ASCII output
