# Contributing to Copy-on-Select

We'd love your help! 

## How to build
We use an `xtask` pattern:
```bash
cargo xtask build
```

## Adding platform support 
Right now, OS-specific text extraction modules are stubbed out in `core/src/extractor.rs`. To help out:
1. Provide a real implementation using Apple Accessibility APIs for macOS.
2. Provide a real implementation using UI Automation for Windows.
3. Use Wayland Protocols or X11 selections for Linux.

Please maintain the common `TextExtractor` trait to preserve the CLI's agnostic interface.

## PRs
Create a branch, write your tests, and ensure CI passes.
