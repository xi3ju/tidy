# tidy — Rust file organizer CLI

[Source](src/main.rs) · [Package manifest](Cargo.toml)

A standard-library Rust learning project for sorting files by extension. Preview changes with dry-run before moving any files.

A tiny command-line file organizer. It sorts the files in a folder into
subfolders named after their extension: `photo.png` → `png/`, `notes.pdf` →
`pdf/`, files with no extension → `misc/`. Hidden files and subfolders are
left alone, and it never overwrites — a clash becomes `notes (1).pdf`.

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

## Uninstall it

```sh
cargo uninstall tidy
```

That removes the `tidy` binary. Folders you already sorted stay as they are.

## On your Windows PC

1. Install Rust from https://rustup.rs (run `rustup-init.exe`, accept the defaults),
   then close and reopen your terminal.
2. Copy this folder to your PC, open a terminal in it, and run the same
   `cargo run` commands above. `cargo run -- ~\Downloads --dry-run` works
   there too — try the dry run first.

## What it teaches

- `Result` + `?` for error handling — Rust has no exceptions and no nulls.
- `PathBuf` / `Path` — file paths that work on every OS.
- `match` and `Option` instead of long if/else chains.
- The borrow checker in miniature: everything here is owned, moved or
  borrowed, and the compiler checks it before the program ever runs.

## Requirements

- A stable Rust toolchain - install it from https://rustup.rs.
- No external crates: tidy uses only the pure Rust standard library.


## Supported file types

tidy works with any file type -- there is no fixed list. It sorts each file by its extension, lowercased, so `photo.PNG` and `photo.png` both go into `png/`.

- Files with an extension go into a folder named after that extension, for example `pdf/`, `jpg/`, `mp3/` or `zip/`.
- Files with no extension go into `misc/`.
- Hidden files (names starting with `.`, like `.gitignore`) are left in place.
- Folders inside the target folder are left alone -- tidy only moves files, and it does not look inside subfolders.

## How dry-run works

Run tidy with `--dry-run` to preview what it would do without moving anything:

```sh
tidy --dry-run .
```

- tidy prints one `would move: <file> -> <destination>` line per file instead of moving it.
- No folders are created and no files are moved.
- The summary at the end says how many files it `would move` and how many it skipped.
- Run the same command without `--dry-run` to actually move the files.

## What happens with duplicate file names

tidy never overwrites a file. If a file with the same name is already in the destination folder, tidy adds a number in brackets before the extension:

- First copy: `notes.pdf`
- Second copy: `notes (1).pdf`
- Third copy: `notes (2).pdf`

The same rule applies to files with no extension: `notes`, `notes (1)`, `notes (2)`.

## How to run from source

If you have the source code and Rust installed, you can run tidy without installing it first:

```sh
git clone https://github.com/xi3ju/tidy.git
cd tidy
cargo run -- .
```

- `cargo run -- <folder>` builds tidy (if needed) and runs it on `<folder>`.
- Preview first with a dry run: `cargo run -- --dry-run .`
- To build a binary you can use again and again, run `cargo build --release`; the binary is at `target/release/tidy`.

## Troubleshooting

- `folder not found: <path>` -- tidy cannot find the folder you named. Check the spelling and the path, and run it from the right directory.
- Nothing moved -- files already inside a subfolder are not touched, and hidden files (names starting with `.`) are skipped. Run with `--dry-run` first to see what tidy plans to do.
- A file ended up as `name (1).pdf` -- a file with that name was already in the destination folder, so tidy renamed the new one instead of overwriting it.
- `cargo` is not found -- install Rust (which includes cargo) from https://rustup.rs, then try again.
