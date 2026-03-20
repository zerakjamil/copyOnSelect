$ErrorActionPreference = "Stop"

Write-Host "Building copy-on-select..."
cargo xtask build --release

$installPath = "$env:USERPROFILE\scoop\apps\copy-on-select"
if (!(Test-Path $installPath)) {
    New-Item -ItemType Directory -Force -Path $installPath
}

Write-Host "Installing..."
Copy-Item ".\target\release\copy-on-select-cli.exe" "$installPath\copy-on-select.exe" -Force

Write-Host "Please add $installPath to your PATH if not already present."
Write-Host "Installation complete! Run 'copy-on-select' to start."
