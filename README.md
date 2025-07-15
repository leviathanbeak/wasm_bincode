
## How to Build and Run

1. **Install prerequisites:**
   - Rust (`rustup target add wasm32-unknown-unknown`)
   - [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)   

2. **Build the WASM package:**
   ```sh
   wasm-pack build --target web
   ```

3. **Serve the project locally:**
   with Python:
     ```sh
     python3 -m http.server
     ```

4. **Open `index.html` in your browser.**

You can now use the web UI to interact with your Rust WebAssembly module!
