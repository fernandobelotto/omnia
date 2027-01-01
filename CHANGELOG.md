# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the versions follow [semantic versioning](https://semver.org).

## [1.6.0] - 2027-01-01

### Added

- **Open on GitHub**, next to **Copy path**, in projects whose folder is connected to GitHub. The repository name in the details opens it too.

### Fixed

- Repositories on other sites are no longer labeled as GitHub in the details.

## [1.5.0] - 2027-01-01

Version 1.4.0 was not published; its changes are here.

### Added

- Favorites: click the star of a project, in the list or in its own panel, and find them all in **Favorites**, in the menu. They are kept in `favorites.json`.
- Projects whose folder is gone can now be taken off the list from the app: one at a time, or all at once in **Folder not found**. No file is deleted, and their entries are kept in `removed.json`.

### Changed

- **Copy path** is now a button next to **Open folder**, instead of being inside the menu with the three dots.

### Fixed

- A long root folder path no longer breaks the header of the list.
- Long names in the menu no longer spill out of it when the window is narrow.

## [1.3.0] - 2026-12-31

Version 1.2.0 was not published; its changes are here.

### Added

- Move projects to the Windows Recycle Bin: all the marked ones at once in **To remove**, or one at a time from its own panel. Omnia shows what will be moved, warns about work that exists only on this PC, and asks first.
- It refuses projects that are running, folders with another project inside, and folders that Windows would delete for good instead of recycling.
- Projects moved to the Recycle Bin leave the list. Their entries are kept in `removed.json`, in case you restore the folder.
- The version is now always visible: next to the name at the top of the window, on the taskbar and in the tray.

### Fixed

- Marking several projects at the same moment could lose one of the marks.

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
