# 🖱️ Copy-on-Select

Bringing the beloved **Linux-style "copy on highlight"** feature to macOS (and beyond). 

A blazingly fast, lightweight, cross-platform Rust daemon that automatically copies text to your clipboard the moment you select it with your mouse. No more `Cmd+C` or `Ctrl+C` — simply highlight and paste!

## ✨ Features

- **Blazing Fast & Lightweight**: Written in Rust 🦀. Consumes virtually zero CPU when idle and has a tiny memory footprint.
- **Global Integration**: Works system-wide across browsers, terminals, and native applications.
- **Background Daemon**: Runs quietly in the background without a dock icon.
- **Native OS APIs**: 
  - **macOS**: Utilizes the native Accessibility API and `CGEvent` mouse hooks.
  - **Linux**: Wayland/X11 integration (Placeholder).
  - **Windows**: UI Automation (Placeholder).
- **Auto-Start**: Easy native integration with macOS `launchd` so it starts on boot.

---

## 🚀 Installation

### macOS / Linux

Build and install the daemon automatically:
```bash
git clone https://github.com/zerakjamil/copyOnSelect.git
cd copyOnSelect
./install.sh
```

### Windows
```powershell
.\install.ps1
```

---

## ⚙️ Setup & Auto-Start (macOS)

After running `./install.sh`, the binary is available at `/usr/local/bin/copy-on-select`.
The installer will optionally set up a macOS `launchd` agent for you so the process starts automatically in the background when you log in.

**Manual Start/Stop:**
* Start as daemon: `copy-on-select --daemon`
* Start Launch Agent: `launchctl start com.user.copy-on-select`
* Stop Launch Agent: `launchctl stop com.user.copy-on-select`

---

## 🛠 Troubleshooting: macOS Accessibility Permissions

macOS aggressively protects mouse and keyboard events. **The app will fail to run if it is not granted Accessibility permissions.**

If you see the error: `Error starting hook: "Accessibility permissions not granted"`:

1. Open **System Settings** > **Privacy & Security** > **Accessibility**.
2. Click the **`+`** button (or authenticate).
3. Press `Cmd + Shift + G` and navigate to `/usr/local/bin/copy-on-select`.
4. Click **Open** and ensure the toggle is switched **ON**.

*(Note: If you run it manually from a terminal like VS Code or iTerm2, you must also give that terminal app Accessibility permissions).*

---

## 🧠 Architecture & Best Practices

To ensure `copy-on-select` never becomes computer bloatware, we strictly adhere to:
* **Event Debouncing**: Rapid mouse drags are throttled safely so the OS event loop isn't overwhelmed.
* **Aggressive Drop Trait**: Rust's ownership model destroys intermediate string buffers and event wrappers the millisecond the selection is evaluated, preventing memory leaks over long uptimes.
* **Non-Polling OS Hooks**: Uses native OS asynchronous callbacks instead of expensive `while(true)` polling, protecting battery life on laptops.

## 🤝 Contributing
Contributions are more than welcome! Read the [CONTRIBUTING.md](CONTRIBUTING.md) to get started.

## 📜 License
MIT License.
