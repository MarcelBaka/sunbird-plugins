# sunbird-plugins

Prebuilt [Sunbird](https://github.com/sunbird-tools/sunbird) plugins.

| File | Version | Description |
|---|---|---|
| [`read-all.wasm`](read-all.wasm) | 1.3.2 | Adds a "Read All" button under Home in the server list that marks every server as read, including channels never opened (desktop only) |
| [`message-logger.wasm`](message-logger.wasm) | 0.4.17 | Keeps deleted messages and edit history. Deleted messages get a red "Deleted · time" line but no red background |
| [`fakenitro.wasm`](fakenitro.wasm) | 0.7.8 | Unlocks Nitro stream quality, themes and app icons, sends custom emojis and stickers as links, and renders fake emojis, stickers and GIFs as real ones |
| [`platform-indicators.wasm`](platform-indicators.wasm) | 1.0.2 | Shows which devices people are online from: desktop, mobile, web or console |
| [`view-icons-plus.wasm`](view-icons-plus.wasm) | 1.0.2 | Adds "View Avatar" and "View Banner" to a person's context menu and "View Icon" and "View Banner" to a server's, like Vencord's ViewIcons (desktop only) |

## Requirements

`fakenitro` and `platform-indicators` are the official builds and need Sunbird `2026.12.06.2239` or later. The others are built for Sunbird `2026.12.12.2131` (commit [`2282a20f`](https://github.com/sunbird-tools/sunbird/commit/2282a20fdf4fae8c2e643df545e6d4b140d5b497)) or later.

## Install

In Discord with Sunbird: Settings → Sunbird → Plugins → **Install from file**, then pick the `.wasm` file.

## view-icons-plus

Written by MarcelBaka for this repo, in [`view-icons-plus/`](view-icons-plus). It works like Vencord's ViewIcons.
Desktop only.

Right click a person or a server and pick a row:

| Where | Rows |
|---|---|
| A person (member list, message author, DM, voice channel) | View Avatar, View Banner |
| A server in the server list | View Icon, View Banner |

The picture opens at full size in a Sunbird page, with **Open in browser** and **Copy link** buttons.
Animated avatars, icons and banners open as GIF. A person without an avatar gets Discord's default one;
"No banner set" means there is none.

| Setting | Default | What it does |
|---|---|---|
| Image format | PNG | Format for still images: PNG, WebP or JPG |
| Image size | 1024 | 256, 512, 1024, 2048 or 4096 |

It finds avatars, server icons and server banners in Discord's local cache (the `gateway` grant). A person's banner is
rarely cached, so it asks `/users/{id}/profile`, then `/users/{id}`, through Discord's own session (the `discord_read`
grant). If that fails, the toast says why.

SHA-256: `8e17f3cf67d096703ae40b941f146ee6c2c6a29c021f9d1ae4e166c1488a64b6`

## read-all

`read-all` is written by acasamit and toxin.zero as part of Sunbird. This build, 1.3.2 in [`read-all/`](read-all), is based on
1.2.0 from [sunbird-tools/sunbird@2282a20f](https://github.com/sunbird-tools/sunbird/tree/2282a20fdf4fae8c2e643df545e6d4b140d5b497/plugins/read-all)
and fixes servers that 1.2.0 leaves unread:

- It acks every unread channel itself with `/read-states/ack-bulk`, 100 at a time, like Vencord's
  ReadAllNotificationsButton, instead of relying only on the server menu's Mark As Read. That still runs afterwards
  so the server list updates at once.
- It finds channels never opened, which have no read state: they count as unread when their last message is newer
  than the day you joined the server.
- It acks up to the newer of the channel's and the read state's last message, since the cached channel can lag
  behind and acking it would leave newer messages unread.
- It waits out rate limits, and splits a batch Discord refuses until only the channels it refuses are left out.
  The toast says how many were refused and why.

SHA-256: `4c77574c5a0475b666615a2585b7bc85aca1d6c66a3ba22e109b51f8f444e6f1`

## message-logger

Keeps messages after they are deleted and shows earlier versions of edited messages.

- **Deleted messages** stay in the chat with a red "Deleted · time" line under them.
- **Edited messages** show their earlier versions under the current text.
- **Removed attachments**: attachments an edit took off a message stay in place.
- **Message menu**: "Remove Deleted Message" hides one kept message; "Clear Message Logs" clears them all.

Settings:

| Setting | Default | What it does |
|---|---|---|
| Keep deleted messages | on | Keep deleted messages |
| Keep edit history | on | Show earlier versions under edited messages |
| Keep removed attachments | on | Leave attachments an edit took off in place |
| Ignore bots | on | Skip messages sent by bots |
| Ignore my messages | off | Skip edits and deletes of your own messages |
| Ignored users / channels / servers | empty | IDs separated by commas or spaces |
| Keep history across restarts | off | Save the history on this device |
| Days to keep saved history | 30 | 0 keeps it until newer history pushes it out |

Written by amaanq in [sunbird-tools/plugins](https://github.com/sunbird-tools/plugins/tree/2932af1/message-logger) (0.4.16).
This build, 0.4.17 in [`message-logger/`](message-logger), changes one thing: a deleted message no longer sets a tint.
On some Discord builds Sunbird draws that tint as a solid red background over the whole message instead of a faint wash.

SHA-256: `96e94ec77e564e901a7c3666005c7ed3daec84f99758774189837cffc69a0ef7`

## fakenitro

Written by mantikafasi in [sunbird-tools/plugins](https://github.com/sunbird-tools/plugins/tree/2932af1/fakenitro).
This file is the unmodified 0.7.8 from the official registry (`https://plugins.sunbird.tools/fakenitro/0.7.8/plugin.wasm`).

- Unlocks Nitro stream quality and Nitro themes and app icons on your side.
- Sends custom and animated emojis and stickers you can't use as links, with the link hidden behind the emoji's name.
- Shows emoji, sticker and GIF links others sent this way as the real thing.

Settings include emoji and sticker size, the link text, which fakes to render, and whether to always send emojis as links.
Using it goes against Discord's Terms of Service.

SHA-256: `317fff8758eec87b03caa5b874892158c9fbf1fd54f8b87dad647024793907ec`

## platform-indicators

Written by yuax in [sunbird-tools/plugins](https://github.com/sunbird-tools/plugins/tree/2932af1/platform-indicators).
This file is the unmodified 1.0.2 from the official registry (`https://plugins.sunbird.tools/platform-indicators/1.0.2/plugin.wasm`).

Shows small icons for the devices someone is online from: desktop, mobile, web or console.

| Setting | Default |
|---|---|
| Show in the member list | on |
| Show in message headers | on |
| Profile badges | on |
| Ignore bots | on |
| Show my own | on |

SHA-256: `3e483ce6fdda6abfdc1b4fbecd321e8017787b31da5768d486732e47a16d4df0`

## Building

`read-all`, `message-logger` and `view-icons-plus` are built here from their folders. You need the toolchain in
`rust-toolchain.toml`, binaryen's `wasm-opt`, and `plugin-pack` from the Sunbird commit pinned in `Cargo.toml`:

```sh
cargo install --locked --git https://github.com/sunbird-tools/sunbird --rev 2282a20fdf4fae8c2e643df545e6d4b140d5b497 plugin-pack
plugin-pack read-all/ message-logger/ view-icons-plus/ --out dist
```

On Windows with the GNU toolchain, set `CARGO_TARGET_DIR` to a plain path first, or the MinGW linker fails on `\\?\` paths.

## License

Licensed under the European Union Public Licence v1.2. See [LICENSE](LICENSE).
