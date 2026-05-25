# Installing Rust (Windows, Linux, macOS, WSL)

These projects need **rustc** (the compiler) and **cargo** (the build tool). Use **rustup** — the official installer — to get both and keep them updated.

Official docs: [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)

> **Do not use** `sudo apt install cargo` or `sudo snap install rustup` on Ubuntu/WSL for these projects. Those packages are often outdated or separate from rustup and can conflict. Use rustup instead.

---

## Quick fix: `cargo: command not found`

If Ubuntu suggests `apt install cargo` but you already ran rustup (or a teammate did), Rust may be installed but not on your `PATH`:

```bash
source "$HOME/.cargo/env"
cargo --version
```

If that works, make it permanent (skip if the line already exists):

```bash
grep -q '.cargo/env' ~/.bashrc 2>/dev/null || echo '. "$HOME/.cargo/env"' >> ~/.bashrc
```

Open a **new** terminal, then build:

```bash
cd ~/Development-projects/programming-practice/Rust-programming/cli-search
cargo build --release
```

Check whether rustup is installed without relying on `PATH`:

```bash
ls "$HOME/.cargo/bin/cargo"
```

If that file is missing, follow the install steps below for your platform.

---

## Linux & macOS

Open a terminal and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the prompts (option **1** — default install — is fine). Then load cargo into the **current** shell:

```bash
source "$HOME/.cargo/env"
```

Rustup usually adds `. "$HOME/.cargo/env"` to `~/.bashrc`, `~/.zshrc`, or `~/.profile`. If new terminals still cannot find `cargo`, add it manually:

```bash
echo '. "$HOME/.cargo/env"' >> ~/.bashrc   # bash
# or
echo '. "$HOME/.cargo/env"' >> ~/.zshrc    # zsh
```

---

## Windows (native)

1. Download and run **rustup-init.exe** from [https://rustup.rs](https://rustup.rs).
2. Choose the default **x86_64-pc-windows-msvc** toolchain unless you need GNU (MinGW).
3. Install **Visual Studio C++ Build Tools** if prompted (required to link native binaries).
4. Close and reopen **Command Prompt**, **PowerShell**, or **Windows Terminal**.

**winget (optional):**

```powershell
winget install Rustlang.Rustup
```

Restart the terminal after install.

---

## WSL (Windows Subsystem for Linux)

Develop in WSL using the **Linux** steps above — run rustup **inside** your WSL distro (Ubuntu, etc.), not only in Windows PowerShell, unless you intentionally use Windows-native Rust.

```bash
# Inside WSL (Ubuntu)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
cargo --version
```

Clone and build from your WSL home path, for example:

```bash
cd ~/Development-projects/programming-practice/Rust-programming/cli-search
cargo build --release
```

### WSL: stale `source` lines in `~/.bashrc`

If every new shell prints:

```text
/path/to/some-project/.cargo/env: No such file or directory
```

comment out or remove the broken `source` line in `~/.bashrc` and `~/.profile`. Keep only:

```bash
. "$HOME/.cargo/env"
```

---

## Verify installation

```bash
rustc --version
cargo --version
rustup --version
```

Example output: `rustc 1.xx.x`, `cargo 1.xx.x`.

---

## Build these projects

From the repository root:

```bash
cd cli-search && cargo build --release
cd ../tcp-chat-server && cargo build --release
```

Run the binaries:

```bash
./cli-search/target/release/rgrep "pattern" .
./tcp-chat-server/target/release/tcp-chat-server
```

**Windows cmd:**

```cmd
cd cli-search
cargo build --release
cd ..\tcp-chat-server
cargo build --release
```

**PowerShell:**

```powershell
cd cli-search; cargo build --release
cd ..\tcp-chat-server; cargo build --release
```

Debug builds (faster compile, slower run):

```bash
cargo run -- "pattern" .
```

---

## Updating Rust

```bash
rustup update
rustc --version
```

---

## Uninstalling

```bash
rustup self uninstall
```

On Windows, you can also remove Rust from **Settings → Apps** if installed via winget.

---

## Troubleshooting

| Issue | What to try |
|-------|-------------|
| `cargo: command not found` (Linux/macOS/WSL) | `source "$HOME/.cargo/env"` then `cargo --version`. Ensure `~/.cargo/bin` is on `PATH`. |
| Ubuntu suggests `apt install cargo` | Ignore for this repo; use rustup (see [Quick fix](#quick-fix-cargo-command-not-found)). |
| `cargo` works in one terminal only | Add `. "$HOME/.cargo/env"` to `~/.bashrc` or `~/.zshrc`; open a new terminal. |
| WSL vs Windows | Install and run `cargo` in the same environment where you edit code (usually WSL). |
| Windows: `link.exe` / linker errors | Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**. |
| `rustup` / download failures behind proxy | Set `https_proxy` and `http_proxy`, then retry. See [rustup proxies](https://rust-lang.github.io/rustup/network-proxies.html). |
| Permission errors under `~/.cargo` | Avoid `sudo` with rustup or cargo; fix ownership: `sudo chown -R "$USER:$USER" "$HOME/.cargo"`. |

---

## Optional: IDE support

- **rust-analyzer** in VS Code / Cursor for completions and diagnostics.
- Formatting and lints:

```bash
rustup component add rustfmt clippy
```
