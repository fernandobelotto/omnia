# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the versions follow [semantic versioning](https://semver.org).

## [1.1.0] - 2026-12-31

### Added

- The app is now in English, with a switch to Portuguese in Settings. It covers the window, the tray and the messages.
- The installer is in English or Portuguese, following the language of Windows.

### Changed

- The list is now `projects.json`, with English field names (`name`, `folder`, `actions`). Lists from version 1.0 (`projetos.json`) keep working without any change.
- The portable version is now called `Omnia-portable.zip`.

## [1.0.0] - 2026-12-31

First public version.

### Added

- Project list read from a single file, which updates the screen as soon as it is saved.
- Start and stop buttons, with a built-in terminal and a shortcut to open in the browser.
- Space screen, with the total per disk, category and project, separating dependencies and generated files.
- Backup state of each project: no Git, only on this PC, not pushed or on GitHub.
- Sorting by date, name or size, in both directions.
- Search, categories, light and dark themes, and a tray icon.
