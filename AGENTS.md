# Commands

- Test: `cargo test`
- Lint: `cargo clippy --all-targets`
- After a breaking `quietbox-core` change was pushed: `cargo update core-engine`

# Conventions

- Commits: use Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`, `style:`, `test:`) with an imperative, lowercase subject, e.g. `feat: add category-based blockcheck probes` or `refactor: extract shared config to quietbox-common`.
- Shared by the desktop app and future Android/iOS apps. `load` and `save` always take a path from the caller; never hardcode an OS config path.
- Default probe sites are strictly SFW and must be listed as blocked on https://ifade.org.tr/kacgundur/?lang=tr. Never add NSFW domains or sites that are not blocked (such as `itch.io`).
- Names and messages stay in English. The apps translate them.
- `core-engine` is a dependency only for the `Profile` and `Strategy` types. Do not add other `quietbox-core` crates.

# Gotchas

- Do not run `cargo fmt`: the code does not follow rustfmt.
- Users' configs store the whole category list, so changed defaults only reach new configs. Do not assume that editing them updates existing users.
- The desktop app maps category names to Turkish in its `turkish.rs`. Its tests fail until a new or renamed category is added there.
- Older installed background services read the same config file, so keep existing keys and their meaning.
