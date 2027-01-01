<p align="center"><img src="icons/icon.png" width="96" alt=""></p>
<h1 align="center">Omnia</h1>
<p align="center">All your projects in one place. Find, start and stop any of them, and see how much space each one takes.</p>
<p align="center"><a href="https://github.com/fernandobelotto/omnia/releases/latest/download/Omnia-Setup.exe"><b>Download for Windows</b></a> · <a href="https://omnia-projetos.vercel.app">Website</a> · <a href="CHANGELOG.md">Changelog</a></p>

![Omnia's project list, with the size, date and backup state of each one](docs/screenshots/list.webp)

*Omnia* is Latin for "all things".

## What it does

- **Starts and stops projects** in one click, with a built-in terminal and a button to open them in the browser.
- **Shows the disk space** of each project, separating your own files from dependencies and generated ones.
- **Sorts by date, name or size**, in both directions, with search and categories.
- **Keeps your favorites at hand**: star a project and find it in Favorites.
- **Points out what has no backup**: projects without Git, only on this PC or with commits that were not pushed.
- **Moves projects to the Recycle Bin**, after showing exactly what will go and what exists only on this PC.
- **Reads the list from a single file.** Save `projects.json` and the screen changes right away. Edit it by hand or ask an AI agent to.
- **Speaks English and Portuguese.** English is the default; change it in Settings.
- **Is light.** Made in Rust with Tauri. When you close the window, a single process of about 16 MB stays in the tray.

Omnia never looks for projects on its own, moves a folder to the Recycle Bin only when you confirm it, and has no account and no telemetry. If you list GitHub projects, it uses your own GitHub CLI to fetch their data.

## Screenshots

| An open project, running | Disk space |
|---|---|
| ![An open project with the built-in terminal](docs/screenshots/project.webp) | ![The space screen with disks, categories and projects](docs/screenshots/space.webp) |

It follows the light or dark theme of Windows:

![The project list in the light theme](docs/screenshots/light.webp)

<sub>The projects in the images are fictional.</sub>

## Install

1. Download [`Omnia-Setup.exe`](https://github.com/fernandobelotto/omnia/releases/latest/download/Omnia-Setup.exe) and open it. It needs 64-bit Windows 10 or 11.
2. The installer is not digitally signed yet, so Windows may show a warning. Click **More info** and then **Run anyway**. To check the file first, compare it with the `SHA256SUMS.txt` of the same version.
3. Open Omnia and click **Open projects.json**.

## Add a project to the list

```json
{
  "root": "C:/Projects",
  "projects": {
    "Apps/my-app": {
      "name": "My App",
      "type": "Web app",
      "description": "What it does, in a sentence.",
      "category": "Apps",
      "folder": "my-app",
      "actions": [{ "name": "Start", "command": "npm run dev" }]
    }
  }
}
```

All the fields are in [docs/HOW-TO-EDIT.md](docs/HOW-TO-EDIT.md). Lists made with version 1.0, which used Portuguese field names, still work.

> The commands in `actions` run on your PC with your permissions. Only use a `projects.json` that you trust.

## Build

You need [Rust](https://rustup.rs) and the Visual Studio C++ tools.

```powershell
cargo test --release
cargo build --release
```

The program ends up in `target\release\omnia.exe`. To make the installer: `npx @tauri-apps/cli@2 build`.

| Folder | What is in it |
|---|---|
| `src` | The Rust engine: list, folder reading, processes, tray |
| `ui` | The interface, in plain HTML, CSS and JavaScript |
| `site` | The website, in English and Portuguese |

Texts live next to the code that shows them, always as a pair: `tr!("English", "Português")` in Rust and `tr('English','Português')` in JavaScript.

## Versions

The project follows [semantic versioning](https://semver.org). To publish a version: change `version` in `Cargo.toml`, describe it in `CHANGELOG.md` and push a `vX.Y.Z` tag. GitHub tests, builds and publishes the installer.

The interface font is [Inter](https://rsms.me/inter/), under the license in `ui/inter-LICENSE.txt`.
