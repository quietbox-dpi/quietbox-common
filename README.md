# quietbox-common

What the quietbox apps share: the config file format and the sites that Setup
tests. One small Rust library, used by the desktop app and meant for the mobile
apps later.

## What goes where

- This repo: the `Config` struct, loading and saving it as TOML, and the default
  probe categories.
- [quietbox-core](https://github.com/quietbox-dpi/quietbox-core): the DPI engine,
  DNS and blockcheck. Used here only for the `Profile` and `Strategy` types.
- [quietbox-desktop](https://github.com/quietbox-dpi/quietbox-desktop): the UI,
  the background service, and where the config file actually lives.

`Config::load` and `Config::save` take the path from the caller. There are no
OS-specific paths in here.

## Build and test

    cargo build
    cargo test
    cargo clippy --all-targets -- -D warnings

After a `quietbox-core` change was pushed: `cargo update core-engine`

## Probe sites

The default categories are sites blocked in Turkey, taken from EngelliWeb:
https://ifade.org.tr/kacgundur/?lang=tr

- Safe-for-work sites only, and each one has to be listed there as blocked.
- They are only used to test which strategy works. They don't limit which sites
  the bypass applies to.
- A saved config contains the whole list, so changing the defaults doesn't affect
  people who already have one.

## Notes

- Names and messages are in English; the apps translate them. The desktop tests
  fail if a category has no Turkish name, so add it there too.
- Installed background services read the same file and may be older than the app.
  Keep existing keys and what they mean.
- The code is not formatted with rustfmt. Don't run `cargo fmt` on it.
