#!/usr/bin/env bash
set -e

echo "Building copy-on-select..."
cargo xtask build --release

echo "Installing to /usr/local/bin..."
sudo cp target/release/copy-on-select-cli /usr/local/bin/copy-on-select
sudo chmod +x /usr/local/bin/copy-on-select

echo "Installation complete!"

if [[ "$OSTYPE" == "darwin"* ]]; then
    read -p "Do you want to set up copy-on-select to start automatically as a background service on login? (y/n): " setup_launchd
    if [[ "$setup_launchd" == "y" || "$setup_launchd" == "Y" ]]; then
        echo "Setting up macOS Launch Agent..."
        PLIST_DIR="$HOME/Library/LaunchAgents"
        PLIST_FILE="$PLIST_DIR/com.user.copy-on-select.plist"
        
        mkdir -p "$PLIST_DIR"
        
        cat << 'PLIST' > "$PLIST_FILE"
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.user.copy-on-select</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/bin/copy-on-select</string>
        <string>--daemon</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/tmp/copy-on-select.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/copy-on-select.err</string>
</dict>
</plist>
PLIST

        # Unload if it already exists, ignoring errors
        launchctl unload "$PLIST_FILE" 2>/dev/null || true
        launchctl load "$PLIST_FILE"
        launchctl start com.user.copy-on-select
        echo "✅ Launch Agent installed and started successfully!"
        echo ""
        echo "⚠️  IMPORTANT: macOS Accessibility permissions are required."
        echo "If the daemon exits immediately, go to System Settings > Privacy & Security > Accessibility"
        echo "Click the '+' button and select '/usr/local/bin/copy-on-select'"
    else
        echo "Run 'copy-on-select --daemon' to start it manually."
    fi
else
    echo "Run 'copy-on-select --daemon' to start it manually."
fi
