# Omnia: how to edit your list

The list comes from **`projects.json`**. Save the file and the screen changes right away.
Omnia never looks for projects on its own: only what is in the file shows up.

To open the file, click **Settings** (bottom left) and then **Open**.
It lives in `%APPDATA%\Omnia`.

## Editing the list

Each project is a block inside `"projects"`. The key (`"Apps/my-app"`) is its identity: don't change it once created.

```json
"Apps/my-app": {
  "name": "My App",
  "type": "Web app",
  "description": "What it does, in a sentence or two.",
  "category": "Apps",
  "folder": "C:/Projects/my-app",
  "actions": [{ "name": "Start", "command": "npm run dev" }]
}
```

| Field | What it is for |
|---|---|
| `name`, `category` | Required. A new category shows up in the menu by itself. |
| `folder` **or** `github` | One of the two. `folder`: where it is on the PC, with `/`. `github`: `"owner/repository"`, for what only exists on GitHub. |
| `type`, `description`, `note` | Text. `note` appears under the buttons. |
| `icon`, `images`, `video` | Paths starting from the project folder. `images` is a list. |
| `copies` | List of other places that hold a copy of it. |
| `suggestedName` | A suggestion for when you give the folder a new name. |
| `actions` | Buttons. Each has a `name` and **one** of these: `command` (terminal), `page` (opens an HTML file on a local address) or `program` (an .exe). Optional: `in` (subfolder), `requires` (a file that must exist), `hint`. |
| `hasMyChanges` | `true` for a third-party project that has your own work in it. |
| `skipSize` | `true` to not measure the size (huge folders). |
| `backup` | Sets the status by hand: `{ "state": "none", "label": "No Git", "text": "..." }`. States: `none`, `pending`, `ok`, `thirdparty`. |
| `editedAt`, `sizeMB` | Only for folders the app does not read (the ones in WSL). |

Optional, next to `"projects"`: `"root": "C:/Projects"`. With it, `"folder": "my-app"` means `C:/Projects/my-app`.

Categories appear in the menu in the same order as in the file. `Third-party` is the only one with a rule of its own: what is in it does not count as "no backup", because you can download it again.

The sizes in the list and on the **Space** screen are measured by the app: the first time it opens, every 6 hours and with the refresh button. If a project is inside another one, the Space screen counts each file only once.

If the file has an error, the app shows the line of the error and keeps the last good version.

## Lists from Omnia 1.0

Version 1.0 used Portuguese names (`projetos.json`, `nome`, `pasta`, `acoes`). They still work, so you don't need to change anything.

## Other files

- `names.json`: new names you chose. `remove.json`: projects marked for removal. Marking and naming only store the choice; no folder changes.
- `favorites.json`: the projects you starred.
- `removed.json`: the entries of the projects you moved to the Recycle Bin or took off the list. If you restore a folder, copy its entry back to the list.
- `config.json`: app settings. `cache.json`, `github.json`, `media\`, `webview\`: made by the app; you can delete them while it is closed.

## Optional programs

- **Git**: shows whether each project has a backup and what still needs to be pushed.
- **GitHub CLI** (`gh`, signed in): shows the data of projects that only exist on GitHub.
- **ffmpeg**: shrinks images and takes a picture from videos. Without it, the app uses the original images.
