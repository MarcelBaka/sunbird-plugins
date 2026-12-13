# sunbird-plugins

Prebuilt [Sunbird](https://github.com/sunbird-tools/sunbird) plugins.

| File | Version | Description |
|---|---|---|
| [`read-all.wasm`](read-all.wasm) | 1.3.2 | Adds a "Read All" button under Home in the server list that marks every server as read, including channels never opened (desktop only) |
| [`message-logger.wasm`](message-logger.wasm) | 0.4.17 | Keeps deleted messages and edit history. Deleted messages get a red "Deleted · time" line but no red background |
| [`view-icons-plus.wasm`](view-icons-plus.wasm) | 1.0.1 | Adds "View Avatar" and "View Banner" to a person's context menu and "View Icon" and "View Banner" to a server's, like Vencord's ViewIcons (desktop only) |

## Requirements

Built for Sunbird `2026.12.12.2131` (commit [`2282a20f`](https://github.com/sunbird-tools/sunbird/commit/2282a20fdf4fae8c2e643df545e6d4b140d5b497)) or later.

## Install

In Discord with Sunbird: Settings → Sunbird → Plugins → **Install from file**, then pick the `.wasm` file.

## view-icons-plus

Right click a person or a server and pick a "View …" row. The picture opens at full size in a Sunbird page, with buttons to open it in the browser or copy its link. Animated avatars, icons and banners open as GIF.

Settings: image format for still images (PNG, WebP or JPG) and image size (256 to 4096).

It reads `/users/{id}` and `/guilds/{id}` through Discord's own session (the `discord_read` grant) to find the picture.

Source: [`view-icons-plus/`](view-icons-plus). To build it you need the toolchain in `rust-toolchain.toml`, binaryen's `wasm-opt`, and `plugin-pack` from the Sunbird commit pinned in `Cargo.toml`:

```sh
cargo install --locked --git https://github.com/sunbird-tools/sunbird --rev 2282a20fdf4fae8c2e643df545e6d4b140d5b497 plugin-pack
plugin-pack view-icons-plus/ --out dist
```

On Windows with the GNU toolchain, set `CARGO_TARGET_DIR` to a plain path first, or the MinGW linker fails on `\\?\` paths.

SHA-256: `9b23c11d5e52ddec4e24816d7fd80d87141ceab63a8a22845a7b210baffc9062`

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

## License

Licensed under the European Union Public Licence v1.2. See [LICENSE](LICENSE).
