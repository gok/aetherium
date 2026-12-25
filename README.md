# AETHERIUM — The Clockwork Isle

A *realMyst*-inspired 3D first-person steampunk adventure and puzzle game built in **Rust** with **wgpu**, **winit**, and **egui**, compiling natively to macOS **Apple Metal** and to the browser via **WASM + WebGPU**.

## Controls

| Action | Control |
| --- | --- |
| Move | `WASD` |
| Run | `Shift` |
| Mouse Look | Click the canvas to lock cursor |
| Free Cursor | `Esc` |
| Interact | `E` or Left Click |
| Journal | `J` |
| Help | `H` |
| Toggle Audio | `M` |

## Local Development

- **Native macOS (Metal):**
  ```sh
  ./run_metal.sh
  ```
- **Web (WASM + WebGPU):**
  ```sh
  ./build_web.sh
  ```
  Outputs prebuilt web artifacts into `pkg/`, served alongside `index.html`, `assets/`, and `legacy-threejs/`.
- **Unit tests:**
  ```sh
  cargo test --lib
  ```

## Deployment

The prebuilt WebGPU bundle (`pkg/`) is committed so **Cloudflare Pages** can deploy straight from GitHub without installing Rust or `wasm-bindgen-cli` in CI.

After changing Rust code, run `./build_web.sh`, commit the updated `pkg/` files, and push to `main` to trigger an automatic redeploy.
