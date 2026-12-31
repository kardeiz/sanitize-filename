# sanitize-filename

A basic filename sanitizer, based on Node's [sanitize-filename](https://www.npmjs.com/package/sanitize-filename).

Use like:

```rust
extern crate sanitize_filename;

fn main() {
    println!("{}", sanitize_filename::sanitize("some-user-defined/../../../string"));
    // prints some-user-defined......string
}
```

You can also configure a few basic options:

```rust
let options = sanitize_filename::Options {
    truncate: true, // true by default, truncates to 255 bytes
    windows: true, // default value depends on the OS, removes reserved names like `con` from start of strings on Windows
    replacement: "" // str to replace sanitized chars/strings
};

let sanitized = sanitize_filename::sanitize_with_options("some-user-defined/../../../string", options);
```

Also provides a basic command line binary. Use like:

```bash
cargo install sanitize-filename
sanitize-filename my_filename.txt
```

```
Pass a file name to clean to the program (also reads STDIN)

FLAGS:
    -r, --replace <r>          Replacement characters
    --windows, --no-windows    Whether to handle filenames for Windows
    --truncate, --no-truncate  Whether to truncate file names to 255 bytes
```

## Release lines

- `stable/0.6` is the maintenance line for `0.6.x`. It keeps the `regex` dependency and supports Rust 1.70+, and receives bug fixes only.
- `master` is the development line for the `0.8` beta series. It has no `regex` dependency and requires Rust 1.80+.

## Releasing

Releases are performed with [`cargo-release`](https://github.com/crate-ci/cargo-release) using the branch-specific `release.toml`:

- Stable: `git switch stable/0.6 && cargo release patch --execute`
- Beta: `git switch master && cargo release 0.8.0-beta.1 --execute` (choose the next unused prerelease version)

To backport a fix from `master` to `stable/0.6`, label the merged PR with `backport stable/0.6` or cherry-pick the commits manually with `git cherry-pick -x`. The two lines use different implementations in `src/lib.rs`, so resolve conflicts by porting the behavior and tests rather than the implementation.
