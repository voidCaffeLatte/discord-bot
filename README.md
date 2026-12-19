# Discord Bot

A Discord bot in Rust: AI character chat, AI image generation, YouTube and Twitch lookup, and a
daily battle royale.

## Commands

| Command | Description |
| --- | --- |
| `/ping` | Health check |
| `/choices` | Pick randomly from given options |
| `/ai-chat` | One-on-one chat with an AI character, with history and a daily quota per user |
| `/ai-conversation` | Two or more AI characters converse on a theme |
| `/ai-image` | Generate an image from a prompt, under a daily quota per user |
| `/random-youtube-video` | Random video from a YouTube channel |
| `/random-twitch-clip` | Random clips from a Twitch streamer |
| `/battle-royale` | `join` / `leave` the round being recruited |
| `/admin battle-royale` | `register` / `unregister` a server's announcement channel |
| `/debug battle-royale` | `join` / `clear` / `finish`, for trying the feature out |

Administrator-only operations live under `/admin` because Discord grants permissions per command,
not per sub-command. `/debug` is compiled out of release builds under `#[cfg(debug_assertions)]`.

Battle royale rounds recruit until 21:00 Asia/Tokyo, then freeze and are resolved by the AI. A round
holds 2 to 10 characters, one per participant. Characters last a single round; the winner survives
as the server's champion, re-enters the next round as an unowned combatant, and gains one scar per
victory up to three. The battle hour is a domain rule in `BattleSchedule`; `src/scheduler/` only
decides how often to look, and works every server through on a task of its own so that a battle
taking minutes to generate never holds up the servers whose rounds are ready.

## Architecture

A Cargo workspace following clean architecture:

```
src/presentation/ Discord command and modal handlers, announcers
src/scheduler/    Background tasks for the recurring features
application/      Use cases, and the gateway/repository traits they depend on
domain/           Models and value objects holding the business rules
infrastructure/   Trait implementations (API clients, Firestore and in-memory repositories)
common/           Fluent proxy, caching, collections
lib/gemini/       Google Gemini API client
```

`presentation/command/<name>.rs` calls a use case in `application/`, which reaches the outside world
only through a gateway or repository trait. Implementations are bound once in `src/main.rs` and
shared through `Dependencies`, so nothing in `application/` or `domain/` depends on Serenity or
reqwest.

Battle royale venues and champions live in Firestore, one document per guild in
`battle_royale_venues` and `battle_royale_champions` respectively. Reads are
retried by the client and writes run in transactions, both up to three times on transient failures.
All other state lives in `DashMap` — provisional, without transaction management, and moving to
Firestore one repository at a time. Until then a battle royale is kept consistent by `BattleRoyaleGuildLock`, which every
use case taking part in a round holds while it reads and writes a server's round, its combatants
and its champion. Battle generation runs outside the lock: the round is first claimed as fighting,
which closes it to everything else, and settled under the lock again once the battle is back.

## Setup

Requires **Nix** with flakes and **direnv**: `direnv allow` enters the development shell defined in
`flake.nix`, which provides the toolchain and the native build dependencies. Without Nix, install
the Rust version pinned in `rust-toolchain.toml` and take the rest from `flake.nix`. **Docker** is
needed besides, for the Firestore emulator the tests run against.

```bash
cp .env.template .env                                       # fill in the credentials
cp resource/character.toml.template resource/character.toml # defines the AI characters
cargo run
```

direnv loads `.env` and then `.env.development`, so development-only overrides go in the latter.
`resource/locale/ja-JP.override.ftl` overrides any message locally. All three are gitignored.

Every variable in `.env.template` is required except `LOGGING_WEB_HOOK_URL`, which sends errors to a
Discord webhook, and `DISCORD_BOT_APPLICATION_ID`, which nothing reads at the moment.

`GOOGLE_CLOUD_PROJECT` names the project holding the Firestore databases, and
`FIRESTORE_DATABASE_ID` the database to use: `development` locally, as `.env.template` has it, so
that trying the bot out never touches the data production keeps in a database of its own.
`GOOGLE_SERVICE_ACCOUNT_KEY_BASE64` takes the service account key itself rather than a path to it,
encoded in Base64 so that the JSON can be passed in an environment variable without any quoting.
The account needs the Cloud Datastore User role.

```bash
echo "GOOGLE_SERVICE_ACCOUNT_KEY_BASE64=$(base64 --wrap=0 path/to/key.json)" >> .env
```

## Development

```bash
task test # Starts a Firestore emulator in Docker, runs cargo test --workspace, then stops it
cargo clippy --workspace --all-targets
cargo fmt --all
```

**Adding a command** — write `specification()`, `parse()`, and `run()` in
`src/presentation/command/<name>.rs`, then wire it into `src/presentation/command.rs` in four places:
the module declaration, the `Command` variant, the `parse` arm keyed by command path
(`["admin", "battle-royale", "register"]`), and `specifications()`. The logic goes in a use case,
external access behind a trait in `application/` implemented in `infrastructure/`, constructed in
`main.rs` and added to `Dependencies`.

**Messages** — every user-facing string is Fluent, keyed `<feature>--<category>--<name>` with the
category one of `command`, `command-option`, `response`, `error`. A missing key is logged and
returned verbatim rather than panicking.

**Errors** — each fallible operation gets its own `thiserror` enum named after it, beside the trait
it belongs to (`BattleRoyaleRepository::get` returns `GetError`), mapped explicitly at every layer
boundary. `anyhow::Error` appears only at the presentation boundary, as `CommandResult`.

**Naming** — no abbreviations, and English compounds still split in snake_case, which is why the
module `random_you_tube_video` registers the command `random-youtube-video`.

**Tests** — unit tests go in `#[cfg(test)]` modules beside the rules they cover. Cross-layer tests
go in `tests/`, driving a use case against the in-memory repositories and a fake gateway. The
Firestore repositories are tested in `infrastructure/tests/` against the emulator that
`FIRESTORE_EMULATOR_HOST` points at, which they require. Their client is given the emulator's
URL and anonymous credentials explicitly, so it can never reach a real project. Run them
through `task test`, which passes what follows `--` on to cargo (`task test -- venue`).

## Deployment

```bash
nix build # Leaves the bot in result/bin and the default messages in result/share/discord-bot
```

How to run the package is left to the host's configuration, which has to provide the variables in
`.env.template` and, since the bot reads `./resource` from its working directory, place
`resource/locale/ja-JP.ftl` from the package and a `resource/character.toml` there.

---

<sub>This document was generated by Claude Opus 4.6 on [Claude Code](https://claude.com/claude-code) and reviewed and adjusted by [@voidCaffeLatte](https://github.com/voidCaffeLatte).</sub>
