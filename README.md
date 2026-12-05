# Vultrite Wasm Plugin Template

A Rust template for WebAssembly components using the [Vultrite](https://github.com/VultriteMC/Vultrite) v0.2 SDK. The example registers `/wasmping` and `/wping` with the `wasm-template:command.wasmping` permission node.

```sh
git clone https://github.com/VultriteMC/Vultrite-Plugin-Template-wasm.git
cd Vultrite-Plugin-Template-wasm
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

Enable the v0.2 host when building from the server repository.

```sh
cargo build --release --locked -p vultrite --features plugin-v0_2
```

Copy the plugin's `target/wasm32-wasip2/release/vultrite_wasm_template.wasm` to `plugins/` and restart the server. Run `/wasmping` in-game or `wasmping` in the console.

Change the package name in `Cargo.toml` and update `NAME` and `NODE` in `src/lib.rs`. Use the plugin name as the node's namespace. `on_load` registers the permission and command, and `CommandHandler` implements the reply. `Cargo.toml` pins the SDK revision to keep the template's API stable as `main` changes.

See the [WebAssembly plugin guide](https://github.com/VultriteMC/Vultrite-Docs/blob/main/plugins/wasm.md) for SDK and host details.

## License

This template is available under the [MIT License](LICENSE). Keep the copyright and license notices when distributing copies or substantial portions of the template.
