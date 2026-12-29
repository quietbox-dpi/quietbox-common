# quietbox-common

The blocked sites that quietbox tests strategies on, in [`sites.toml`](sites.toml). That is the
only file to edit. `src/lib.rs` just hands it to
[quietbox-core](https://github.com/quietbox-dpi/quietbox-core).

- Only safe-for-work sites that [EngelliWeb](https://ifade.org.tr/kacgundur/?lang=tr) lists as blocked.
- New sites also reach people who already have a configuration, with the next app release.
- A new category needs a Turkish name in the apps.

`cargo test` checks the file.
