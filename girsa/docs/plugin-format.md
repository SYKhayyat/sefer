# The `.girsa-plugin` format

A plugin is a ZIP with `manifest.json` at its root and the files the manifest
names beside it. This is Girsa's own format; Otzaria's plugin SDK was read as
prior art and nothing was copied from it.

## Manifest

```json
{
  "schemaVersion": 1,
  "id": "org.example.words",
  "name": "Daf words",
  "version": "1.0.0",
  "minAppVersion": "0.1.0",
  "description": "Counts the words on a page.",
  "author": "Example",
  "permissions": {
    "commands": ["search"],
    "storage": true,
    "network": ["example.org", "*.example.edu"]
  },
  "contributes": {
    "toolTab": { "title": "Words", "entry": "index.js" },
    "commands": [
      {
        "name": "words.count",
        "title": "Count words",
        "description": "Counts the words on the open page.",
        "handler": "count"
      }
    ]
  }
}
```

Every field is checked. Unknown fields are refused rather than ignored, so a
misspelt permission cannot silently grant less than the author thought.

- `id`: 3–64 chars of lowercase letters, digits, `.`, `-`, `_`; starts and ends
  alphanumeric; no `..`.
- `version` and `minAppVersion`: semantic versions. A plugin whose
  `minAppVersion` is newer than the running Girsa is refused at install.
- `permissions.commands`: the bridge command names the plugin may call.
  Anything not listed is denied.
- `permissions.storage`: permits the plugin's private key-value store under
  `personal/plugins/kv/`.
- `permissions.network`: host names only (`example.org` or `*.example.org`),
  never URLs. Empty means the plugin runs fully offline.
- `contributes.toolTab.entry`: a relative path inside the package; a plugin
  that names one must ship it.
- `contributes.commands`: names and titles the plugin registers on the bridge.

## Package limits

At most 128 files, 4 MiB per file, 16 MiB in total, and a 256 KiB manifest. No
absolute paths, no `..`, no backslashes, no drive letters, no symbolic links and
no duplicate entries are accepted; the check runs on the bytes before anything
is written to disk.

## Validate

```
cargo run -p girsa-plugin --bin girsa-plugin-validate -- my-plugin.girsa-plugin
```

The GitHub Action in `.github/workflows/validate-plugin.yml` runs the same
check.

## Store catalogue

The store is plain JSON (`plugins-store.json` in the repository), fetched only
when the reader presses the store button:

```json
{
  "schemaVersion": 1,
  "plugins": [
    {
      "id": "org.example.words",
      "name": "Daf words",
      "description": "Counts the words on a page.",
      "releases": [
        {
          "version": "1.0.0",
          "minAppVersion": "0.1.0",
          "url": "https://example.org/words-1.0.0.girsa-plugin",
          "downloads": 12,
          "rating": { "average": 4.5, "count": 2 }
        }
      ]
    }
  ]
}
```

Release URLs must be `https://`. The newest release whose `minAppVersion` is
not newer than the running application is the one the panel shows.

## Installed plugins

Everything lives under `personal/plugins/`:

- `<id>/` — the extracted package (`manifest.json` and its files).
- `state.json` — the on/off switch per plugin.
- `kv/<id>.json` — private key-value storage for a plugin with `storage: true`.
- `events.jsonl` — `install`, `enable`, `disable` and `remove` lifecycle events.
