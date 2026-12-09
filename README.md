# More Chat History (Horizon Rust Mod)

A native Rust mod for **Horizon** (`horizon-rust/horizon`) that captures incoming chat and system messages beyond vanilla's 100-message cap and provides `/chathistory` client commands to browse, search, and manage extended history.

- **Author:** Viush (Mod manifest author: `NotViush`)
- **Mod ID:** `more_chat_history`
- **Version:** `0.1.0`
- **License:** MIT
- **Target Game / Horizon SDK:** Minecraft `26.3` / Horizon commit `f1bb66f353cf67f2aa4665293fc75c8d91186fc7` (Nightly `2026-11-22`)

## Features
- **Extended Capacity:** Stores up to `16,384` messages by default (configurable via **Options > Mods > More Chat History**: `1000`, `4096`, `16384`, or `65536`).
- **Client Commands:**
  - `/chathistory` or `/chathistory count` — View stored message count and capacity.
  - `/chathistory recent [n]` — Print the last `n` messages (default `15`, max `50`).
  - `/chathistory page <page>` — Browse stored history 10 messages per page (newest first).
  - `/chathistory search <query>` — Case-insensitive search across all stored history.
  - `/chathistory clear` — Clear the extended history buffer.

## Running Unit Tests
```sh
rustc --test --edition 2024 src/history.rs -o history_test
./history_test
```
