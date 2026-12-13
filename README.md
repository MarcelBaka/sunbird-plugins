# sunbird-plugins

Prebuilt [Sunbird](https://github.com/sunbird-tools/sunbird) plugins.

| File | Version | Description |
|---|---|---|
| [`read-all.wasm`](read-all.wasm) | 1.1.0 | Adds a "Read All" button under Home in the server list that marks every server as read (desktop only) |
| [`view-icons-plus.wasm`](view-icons-plus.wasm) | 1.0.0 | Adds "View Avatar" and "View Banner" to a person's context menu and "View Icon" and "View Banner" to a server's, like Vencord's ViewIcons (desktop only) |

## Install

In Discord with Sunbird: Settings → Sunbird → Plugins → **Install from file**, then pick the `.wasm` file.

## view-icons-plus

Right click a person or a server and pick a "View …" row. The picture opens at full size in a Sunbird page, with buttons to open it in the browser or copy its link. Animated avatars, icons and banners open as GIF.

Settings: image format for still images (PNG, WebP or JPG) and image size (256 to 4096).

It reads `/users/{id}` and `/guilds/{id}` through Discord's own session (the `discord_read` grant) to find the picture.

Source: [`view-icons-plus/`](view-icons-plus). To build it you need the toolchain in `rust-toolchain.toml`, binaryen's `wasm-opt`, and `plugin-pack` from the Sunbird commit pinned in `Cargo.toml`:

```sh
cargo install --locked --git https://github.com/sunbird-tools/sunbird --rev ad03d8db1b5c075e0254d4c4a801d752c4f7d028 plugin-pack
plugin-pack view-icons-plus/ --out dist
```

On Windows with the GNU toolchain, set `CARGO_TARGET_DIR` to a plain path first, or the MinGW linker fails on `\\?\` paths.

SHA-256: `45d01253b22e6218b7b80cea7e8f6c104e25056c9836e80297948febc8c7dd40`

## read-all

`read-all` is written by acasamit and toxin.zero as part of Sunbird. Its source code is in
[`sunbird-tools/sunbird/plugins/read-all`](https://github.com/sunbird-tools/sunbird/tree/ad03d8db1b5c075e0254d4c4a801d752c4f7d028/plugins/read-all).
This file is the unmodified build published at `https://assets.sunbird.tools/plugins/read-all.wasm`.

SHA-256: `43af966b60242c812ad8a2914249bd0047b255686bcbb191e35f1cfd911a3f42`

## License

Licensed under the European Union Public Licence v1.2. See [LICENSE](LICENSE).
