# `all` — cat everything, everywhere, all at once

A simple but smart recursive file dumper that respects `.gitignore` and lets you exclude stuff with zero fuss.

Perfect for feeding entire codebases into LLMs, archival, or just seeing all your ~shit~ code at once.

## Features

* Recursive by default — crawls from current directory.
* `.gitignore` aware — skip what you'd normally skip (optional).
* Hidden files skipped by default, opt-in with `--hidden`.
* Exclude patterns — substring, filename, or glob (`*`) matching.
* Blazingly™ fast — uses `ignore` and `walkdir` under the hood.
* Zero-config defaults — just works.

## Installation
```bash
cargo install --git https://github.com/redavy/all
```
Or build from source:
```bash
git clone https://github.com/redavy/all
cd all
cargo build --release
```

## Usage
```bash
# Dump everything (except hidden files)
all

# Include hidden files/folders
all --hidden

# Respect .gitignore rules
all --gitignore

# Exclude files containing "test" or named "Cargo.lock"
all --except test --except Cargo.lock

# Combine gitignore + excludes
all --gitignore -e test -e "*.log"

# See help
all --help
```

---

Made with 🦀 by redavy
