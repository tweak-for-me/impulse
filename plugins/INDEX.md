# Publish a repository of plugins

A repository is one file, `index.json`, that lists plugins and where their packages are. People add it in **Settings > Plugins > Repositories** as `owner/name`, as a GitHub link, or as the https address of the file. Impulse then shows its plugins beside the official ones, checks them for updates once a day, and downloads a package only when someone installs it.

A single plugin needs no index: put its `manifest.json` at the root of a GitHub repository and share `owner/name`. Its version is the one in that manifest, and its package is `<id>.zip` of the latest release, else the source of the default branch.

## Where the file is

For `owner/name` Impulse reads `index.json`, then `manifest.json`, at the root of the default branch. Elsewhere, serve the file over https from a public host. Answer with an `ETag`: a daily check that finds nothing new then costs nothing. After a `429` with `Retry-After` Impulse leaves the server alone until then.

Every address in the file may be relative to the file itself, and all of them must be https.

## The whole of it

```json
{
  "index": 1,
  "name": "Bonfire Club",
  "icon": "icon.png",
  "plugins": [
    {
      "id": "session-timer",
      "name": "Session timer",
      "author": "ashgrove",
      "author_url": "https://github.com/ashgrove",
      "description": "How long you have played, and a word when it is late",
      "icon": "session-timer/icon.png",
      "license": "MIT",
      "source": "https://github.com/bonfire-club/plugins/tree/main/session-timer",
      "support": ["https://ko-fi.com/ashgrove"],
      "readme": "session-timer/README.md",
      "changelog": "session-timer/CHANGELOG.md",
      "screenshots": ["session-timer/shots/1.webp", "session-timer/shots/2.webp"],
      "looks": [
        {
          "id": "late",
          "title": "Late hours",
          "description": "Warmer after midnight",
          "picture": "session-timer/late.webp",
          "patch": { "accent": "#E8A04C" }
        }
      ],
      "releases": [
        {
          "version": "1.2.0",
          "date": "2026-12-28",
          "package": "https://github.com/bonfire-club/plugins/releases/download/session-timer-1.2.0/session-timer.zip",
          "size": 41984,
          "sha256": "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae",
          "impulse": "0.19.0",
          "systems": ["windows", "linux"],
          "adds": [
            { "id": "timer", "slot": "status", "title": "Session timer", "description": "One short line while a game runs" },
            { "id": "late", "slot": "look", "title": "Late hours" }
          ],
          "access": { "hosts": [], "links": [], "permissions": ["read.run", "storage"] }
        },
        {
          "version": "1.1.0",
          "date": "2026-12-20",
          "package": "https://github.com/bonfire-club/plugins/releases/download/session-timer-1.1.0/session-timer.zip",
          "size": 40211,
          "sha256": "fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9",
          "adds": [{ "id": "timer", "slot": "status", "title": "Session timer" }],
          "access": { "permissions": ["read.run"] },
          "withdrawn": { "reason": "It lost the saved time after midnight", "date": "2026-12-30" }
        }
      ]
    }
  ]
}
```

## The repository

| Field | |
| --- | --- |
| `index` | The format: `1`. |
| `name` | What it calls itself, up to 64 characters. People also see its address. |
| `icon` | A square picture. Optional. |
| `moved` | The address of its new home. Impulse offers to follow it there. Optional. |
| `plugins` | The list, up to 10 000. An empty one is `[]`. |

## A plugin

`id`, `name` and `releases` are required. `id` is the one in its manifest: two repositories that list the same `id` offer the same plugin, and the user chooses which to follow.

`author`, `author_url`, `description`, `icon`, `license`, `source` and `support` say the same as in the [manifest](README.md#say-what-it-is). `readme` and `changelog` are addresses of Markdown files, up to 256 KB each. A changelog has a heading with each version (`## 1.2.0`, `## [1.2.0] - 2026-12-28`), the newest first: Impulse shows a user the part between their version and the new one. Up to 12 `screenshots`.

`looks` shows its themes before anything is installed: the same `id`, `title`, `description` and `patch` as in the manifest, and the address of a `picture` (16:10). Without a picture Impulse draws a small one from the patch.

Impulse works out what kind of plugin it is (themes, interface, maps, tables, automation, pins, tools) from what the newest release adds.

## A release

| Field | |
| --- | --- |
| `version` | As `1.2.3`. The newest is the one with the greatest number. |
| `date` | As `2026-12-28`. Optional. |
| `package` | The address of the .zip. |
| `size`, `sha256` | Of the .zip, in bytes and hex. A download that differs is refused. |
| `impulse` | The oldest Impulse it works with. Someone with an older one is offered the newest release that still works. Optional. |
| `systems` | `windows`, `linux` (Impulse under Wine or Proton). Left out, everywhere. |
| `adds` | Its parts, as in the manifest: `id`, `slot`, `title`, `description`. A theme has the slot `look`, a pin style `pin-style`, a map source `maps`. Use `tables` for a finder and `table-pack` for bundled tables searched by Impulse. With an explicit `"hosts": []`, `tables` also describes a pack. |
| `access` | `hosts`, `links` and `permissions`, as in the manifest. |
| `withdrawn` | `reason` in one line, and `date`. Nobody is offered it any more, and Impulse turns it off where it is installed. |

`adds` and `access` are what the page shows. What the user approves is read from the package itself, so a difference between the two only makes them trust you less.

Keep old releases in the list, up to 100: they are how someone goes back. Never change a package under the same version. Publish a new version.

## What is refused

An entry that breaks a rule is left out, and the rest of the file is still read. In **Repositories** your row then says how many were skipped and why, with the line of the file. A text with a line break, a hidden character or one that turns the direction of writing counts as broken, and so does an address that is not https. The file itself may be up to 16 MB.
