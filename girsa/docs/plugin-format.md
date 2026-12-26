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
        "handler": "count",
        "module": "count.wasm"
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
  A runnable command also names a `module` (a relative path to a WebAssembly
  module in the package) and a `handler` (the exported `() -> i32` function).
  A command without both is listed but cannot be run.

## Command modules (WebAssembly)

A plugin command handler runs in a WebAssembly sandbox with no ambient
capabilities: no filesystem, no sockets, no environment, no processes. The
module exports `memory` and the handler function from the manifest, which
takes no arguments and returns an `i32` (0 is success). Host functions are
imported from the module name `girsa`:

| import | signature | behaviour |
| --- | --- | --- |
| `emit` / `log` | `(i32 ptr, i32 len) -> i32` | append UTF-8 text to the command output (capped) |
| `storage_get` | `(i32 key_ptr, i32 key_len) -> i32` | read one private key; requires `permissions.storage` |
| `storage_set` | `(i32 key_ptr, i32 key_len, i32 val_ptr, i32 val_len) -> i32` | write one private key; requires `permissions.storage` |
| `storage_remove` | `(i32 key_ptr, i32 key_len) -> i32` | remove one private key; requires `permissions.storage` |
| `call` | `(i32 name_ptr, i32 name_len, i32 args_ptr, i32 args_len) -> i32` | call a bridge command; requires the name in `permissions.commands` and a shell bridge |
| `fetch` | `(i32 url_ptr, i32 url_len) -> i32` | https GET; the host must match `permissions.network`, redirects are not followed, body is capped |
| `result_len` | `() -> i32` | length of the last host-call result |
| `result_copy` | `(i32 ptr, i32 max) -> i32` | copy the last result into the module's memory |

Host calls return 0 on success and a negative status on refusal or error. A
command gets 20,000,000 fuel units, 8 MiB of linear memory and 64 KiB of
output; exceeding them stops the command with an error. Any import other than
the ones above fails instantiation.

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
          "sha256": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
          "downloads": 12,
          "rating": { "average": 4.5, "count": 2 }
        }
      ]
    }
  ]
}
```

Release URLs must be `https://`. `sha256` is the hex SHA-256 of the exact
`.girsa-plugin` bytes and is required before the store will install a release:
a download whose checksum, package, manifest id, version or compatibility
does not match the catalogue is refused before anything is written. The
newest release whose `minAppVersion` is not newer than the running application
is the one the panel shows.

## Installed plugins

Everything lives under `personal/plugins/`:

- `<id>/` — the extracted package (`manifest.json` and its files).
- `state.json` — the on/off switch per plugin.
- `kv/<id>.json` — private key-value storage for a plugin with `storage: true`.
- `events.jsonl` — `install`, `enable`, `disable` and `remove` lifecycle events.
