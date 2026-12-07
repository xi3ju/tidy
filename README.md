# tidy â a first Rust project

A tiny command-line file organizer. It sorts the files in a folder into
subfolders named after their extension: `photo.png` â `png/`, `notes.pdf` â
`pdf/`, files with no extension â `misc/`. Hidden files and subfolders are
left alone, and it never overwrites â a clash becomes `notes (1).pdf`.

Pure standard library, no external crates, so it builds fast and runs the
same on Linux, macOS and Windows.

## Safety

- Preview first: run with `--dry-run` to see the moves before anything changes.
- It never overwrites — a clash becomes `notes (1).pdf`.
- It never deletes anything, and it never touches hidden files or subfolders.
- It only moves files in the folder you pass it, not files in subfolders.

## Example

Before:

Downloads/ with photo.png, notes.pdf, song.mp3

After `cargo run -- ~/Downloads`:

Downloads/png/photo.png, pdf/notes.pdf, mp3/song.mp3

Run with `--dry-run` first to preview the moves.

## Run it

```sh
cargo run -- --dry-run                 # preview on the current folder
cargo run -- ~/Downloads --dry-run     # preview on Downloads, moves nothing
cargo run -- ~/Downloads               # actually sort Downloads
cargo build --release                  # optimized binary at target/release/tidy
```

## Install it

`cargo install --path .`

That puts a `tidy` binary on your PATH, so you can run `tidy --dry-run` from anywhere. Requires a stable Rust toolchain (install from https://rustup.rs).

## On your Windows PC

1. Install Rust from https://rustup.rs (run `rustup-init.exe`, accept the defaults),
   then close and reopen your terminal.
2. Copy this folder to your PC, open a terminal in it, and run the same
   `cargo run` commands above. `cargo run -- ~\Downloads --dry-run` works
   there too â try the dry run first.

## What it teaches

- `Result` + `?` for error handling â Rust has no exceptions and no nulls.
- `PathBuf` / `Path` â file paths that work on every OS.
- `match` and `Option` instead of long if/else chains.
- The borrow checker in miniature: everything here is owned, moved or
  borrowed, and the compiler checks it before the program ever runs.
