# quietbox-common

English · [Türkçe](README.tr.md) · [Русский](README.ru.md)

The blocked sites that quietbox tests strategies on, in [`sites.toml`](sites.toml). That is the
only file to edit. `src/lib.rs` just hands it to
[quietbox-core](https://github.com/quietbox-dpi/quietbox-core).

- Only safe-for-work sites that [EngelliWeb](https://ifade.org.tr/kacgundur/?lang=tr) lists as blocked.
- Only what many people need: every site makes the setup slower.
- Changes also reach people who already have a configuration, with the next app release. Sites they added stay.
- A new category needs a Turkish and a Russian name in the apps.

`cargo test` checks the file.
