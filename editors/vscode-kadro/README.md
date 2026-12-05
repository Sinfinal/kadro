# Kadro DSL Extension for VS Code / Cursor / Windsurf / Antigravity

Provides syntax highlighting, bracket & comment matching, folding, and 14 productivity snippets for `.kdr` files.

## Local Install (No Marketplace Required)

Copy or symlink this folder into your editor's extensions directory and reload the window:

- **macOS / Linux:**
  ```bash
  ln -s "$(pwd)/editors/vscode-kadro" ~/.vscode/extensions/sinfinal.kadro-dsl
  ```
- **Windows (PowerShell):**
  ```powershell
  Copy-Item -Recurse editors\vscode-kadro "$HOME\.vscode\extensions\sinfinal.kadro-dsl"
  ```

Pair with `kadro serve scene.kdr --port 7744` or `kadro watch . --out-dir dist --svg --png --fix` for an instant live design studio inside your editor!
