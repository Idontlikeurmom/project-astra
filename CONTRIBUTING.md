# Contributing to Project Astra

This is a personal/independent project.

## What to focus on

- Keep changes small and verifiable.
- Match existing code style and module structure.
- Prefer fixes/features that are backed by real behavior in the app.

## Building

Requirements (Windows): Rust stable toolchain, Visual Studio C++ build tools (MSVC), NASM, and `libclang` for bindgen.

```powershell
$env:Path = "C:\Program Files\NASM;$env:Path"
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"   # adjust for your machine
cargo build -p phoenix-app --bin project-astra
```

## Notes

- Project Astra is an independent, unofficial client and is not affiliated with Discord Inc.
- Do not include secrets/tokens in commits, logs, or screenshots.
