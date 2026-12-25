# TwinFind

TwinFind is a small Rust command-line tool that finds files with identical contents. It first groups files by size, then compares SHA-256 hashes. It only reports results: **it never deletes or changes files**.

## Requirements

- Rust toolchain (install from [rustup.rs](https://rustup.rs/)).
- Cargo, included with Rust.

## Run from source

Clone the repository, enter its folder, then run:

```sh
cargo run -- .
```

Replace `.` with the folder you want to scan. Example:

```sh
cargo run -- "C:\Users\Surya\Pictures"
```

The first build downloads Rust crate dependencies from crates.io. After that, Cargo reuses the build cache.

## Install the command

From the project directory:

```sh
cargo install --path .
```

Then scan a folder with:

```sh
twinfind "C:\Users\Surya\Pictures"
```

On macOS or Linux, use a path such as `~/Pictures`.

## Options

```text
twinfind <PATH> [OPTIONS]
```

- `--min-size <BYTES>`: ignore files smaller than this size. Defaults to `1` byte. Set `0` to include empty files.
- `--json`: print duplicate groups as JSON, useful for scripts.
- `-h`, `--help`: show help.
- `-V`, `--version`: show version.

Examples:

```sh
twinfind ./project --min-size 1024
twinfind ./project --json
```

Each reported group has matching file contents. The “bytes could be saved” estimate assumes you keep one copy from each group; TwinFind does not perform that cleanup.

## Build a release binary

```sh
cargo build --release
```

The executable is written to `target/release/` (`twinfind.exe` on Windows).

## Publish this repository

Create a public repository named `twinfind` on GitHub, then replace `USERNAME` in `Cargo.toml` with your GitHub username. From this folder:

```sh
git init
git add .
git commit -m "Initial TwinFind release"
git branch -M main
git remote add origin https://github.com/USERNAME/twinfind.git
git push -u origin main
```

Or use GitHub CLI after authenticating with `gh auth login`:

```sh
gh repo create twinfind --public --source=. --remote=origin --push
```

## Safety and limitations

- TwinFind only reads files and prints paths; it does not delete, move, or rewrite files.
- It does not follow symbolic links.
- Permission and read errors are printed as warnings and skipped.
- SHA-256 is used to group identical content; file names do not affect matching.

## License

MIT. See [LICENSE](LICENSE).
