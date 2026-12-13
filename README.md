# sunbird-plugins

Prebuilt [Sunbird](https://github.com/sunbird-tools/sunbird) plugins.

| File | Version | Description |
|---|---|---|
| [`read-all.wasm`](read-all.wasm) | 1.2.0 | Adds a "Read All" button under Home in the server list that marks every server as read (desktop only) |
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

`read-all` is written by acasamit and toxin.zero as part of Sunbird. This file is the unmodified version 1.2.0
published at `https://assets.sunbird.tools/plugins/read-all.wasm`. Its source is in [`read-all/`](read-all), copied from
[sunbird-tools/sunbird@2282a20f](https://github.com/sunbird-tools/sunbird/tree/2282a20fdf4fae8c2e643df545e6d4b140d5b497/plugins/read-all).

SHA-256: `43af966b60242c812ad8a2914249bd0047b255686bcbb191e35f1cfd911a3f42`

## message-logger

Written by amaanq in [sunbird-tools/plugins](https://github.com/sunbird-tools/plugins/tree/2932af1/message-logger) (0.4.16).
This build, 0.4.17 in [`message-logger/`](message-logger), changes one thing: a deleted message no longer sets a tint.
On some Discord builds Sunbird draws that tint as a solid red background over the whole message instead of a faint wash.
The red "Deleted · time" line under the message stays.

SHA-256: `96e94ec77e564e901a7c3666005c7ed3daec84f99758774189837cffc69a0ef7`

## License

Licensed under the European Union Public Licence v1.2. See [LICENSE](LICENSE).
