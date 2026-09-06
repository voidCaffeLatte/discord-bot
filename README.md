# Discord Bot

A feature-rich Discord bot written in Rust that brings AI-powered character chat, image generation, content discovery, and a recurring battle royale to your server.

## Features

### AI Chat (`/ai-chat`)

Have one-on-one conversations with customizable AI characters. Each character has a name, title, and personality traits defined in a configuration file.

- Persistent chat history per user per character
- Web reference citations included in AI responses
- Daily usage limit per user

### AI Conversation (`/ai-conversation`)

Start a group conversation between two or more AI characters on a given theme and watch them interact with each other in-character.

### AI Image Generation (`/ai-image`)

Generate images from text prompts. Daily usage limit per user.

### Random YouTube Video (`/random-you-tube-video`)

Fetch random videos from a YouTube channel by providing its handle (e.g. `@channel`). Displays title, view count, duration, publish date, and link.

### Random Twitch Clip (`/random-twitch-clip`)

Fetch random clips from a Twitch streamer by providing their user ID, with an optional amount to fetch more than one at a time. Displays title, view count, duration, creation date, and link.

### Battle Royale (`/battle-royale`)

A battle royale between the members of a server, held automatically once a day.

1. Members enter with `/battle-royale join name:<text> character:<text>` — a character name plus free-form prose describing it, rewritable any number of times, withdrawable with `/battle-royale leave`
2. At 21:00 in the Asia/Tokyo time zone the roster freezes, and the AI writes the arena, the battle round by round, and the final ranking
3. The battle is posted to the announcement channel — the arena, then who entered and with what character, then one message per round, ending with the ranking
4. The round and every character entered into it are discarded, and only the winner is remembered, as the server's champion
5. The next round opens straight away and is announced, with the character that just won already standing in it, and recruits until the next evening's 21:00

A round is therefore always being recruited: a battle is followed at once by the recruitment for
the next, and the announcement channel goes from the ranking to the invitation to enter again.

A character belongs to the round it was entered in and never outlives it: the recruiting window is
the only chance to take part, and everyone writes a fresh character each time.

The one exception is the champion. Whoever wins a round leaves their character behind as the
server's reigning champion, and it is entered into the next round as a combatant nobody owns, so
that every round has a title to be taken. It fights under a participant of its own rather than
under the member who won with it, which leaves that member free to enter a fresh character
alongside it. A champion that wins its own defence keeps the throne, so it stands in round after
round until a member takes it. The champion counts towards the two characters a round needs and
occupies one of its 10 slots, and `/debug battle-royale clear` leaves it standing.

Each victory, including the first, gives the champion one lasting scar or weakness drawn from
that battle, up to five. Scars are stored separately from the original profile, shown with
the next recruitment and the pre-battle character introductions, and take precedence over
regeneration or immunity in subsequent battles.
At five scars the list stays fixed. A new champion starts with its own first scar; cancelled or
failed battles do not add scars.

One participant always fights with exactly one character, whatever they name it: entering again
rewrites the character already entered rather than adding a second one.

Every reply the commands give is ephemeral, so a character's name and description are only ever
shown to its author until the battle is posted. What the server sees in the meantime is a one-line
notice naming whoever entered, rewrote their character, or left. Once the results go up, a
character is shown as `character name (owner)` so the ranking still says who won.

A round needs at least 2 characters to be held and is fought between at most 10, the champion
included. Once the roster is full the next member to enter is turned away rather than quietly left
out of the battle — though anyone already entered can still rewrite their character, which never
grows the roster.

An administrator opts a server in with `/admin battle-royale register channel:<channel>` and out
with `/admin battle-royale unregister`. Both post a
public notice to the announcement channel — registering tells the channel it has become the venue
and when the battle is fought, and unregistering tells it the battle royale has ended there.
Unregistering also forgets the server's champion, so registering again starts over.

#### Debug-only sub-commands

Three further sub-commands exist to try the feature out, and are **only registered in a debug
build** (the whole `/debug` command is compiled out under `#[cfg(debug_assertions)]`, so a released
bot never offers it).

| Sub-command | Purpose |
|---|---|
| `/debug battle-royale finish` | Close the round being held and post its battle immediately, without waiting for the battle hour |
| `/debug battle-royale join` | Enter a combatant nobody owns into the round being recruited, named by `name` and described by `character`. Entering the same name again rewrites that stand-in. |
| `/debug battle-royale clear` | Remove every stand-in from the round being recruited, leaving the characters the members entered |

### Utility

- `/ping` — Check bot status
- `/choices` — Randomly pick from a list of user-provided options

### Administration (`/admin`)

Everything only an administrator may do lives under `/admin`, grouped by the feature it belongs to
(`/admin battle-royale register`, and so on). Discord grants permissions to a command as a whole
rather than to its sub-commands, so gathering them under one command restricted to the
Administrator permission is what keeps them out of the members' reach. A feature that gains an
administrator-only operation adds it here rather than beside the commands its members run.

`/debug` mirrors this for what is there to try a feature out, and the whole command is compiled out
of a release build.

## Architecture

The project follows clean architecture principles with a Cargo workspace made up of the root binary crate and five member crates:

```
src/presentation/ Presentation layer (Discord command & modal handlers, announcers)
src/scheduler/    Background tasks driving the recurring features on a timer
application/      Use cases and gateway/repository trait definitions
domain/           Business models and value objects
infrastructure/   Concrete implementations (API clients, in-memory repositories)
common/           Shared utilities (i18n, caching, collections)
lib/gemini/       Standalone client library for the Google Gemini API
```

Key design decisions:

- **Dependency inversion** — Traits are defined in `application/`, implementations live in `infrastructure/`
- **In-memory storage** — All state (chat history, activity counters) is currently held in `DashMap` as a provisional implementation without transaction management. A migration to an RDBMS with proper transaction support is planned.
- **Localization** — All user-facing strings are managed via Fluent (`.ftl` files) with Japanese as the primary locale
- **Scheduling** — Recurring features run as background tasks under `src/scheduler/`, started once the bot is ready. A scheduler is a driving adapter rather than a presenter, so it sits beside `src/presentation/` and announces through it rather than living inside it. It only decides how often to look; when a battle is fought is a domain rule held by `BattleSchedule`.

## Prerequisites

- **Nix** with flakes enabled, and **direnv** — running `direnv allow` in the project root enters the development shell defined in `flake.nix`, which provides the Rust toolchain, `rust-analyzer`, the native build dependencies (`pkg-config`, `openssl`, `libopus`), and the Railway CLI
- Without Nix, install **Rust** 1.96.1 (pinned via `rust-toolchain.toml`) and the native dependencies yourself
- API keys for the external services (see [Configuration](#configuration))

## Configuration

### Environment Variables

`.envrc` loads the environment variables through direnv, so copy the template and fill in your credentials:

```bash
cp .env.template .env
```

`.env` is loaded first, and `.env.development` is loaded afterwards if it exists, so you can keep development-only overrides there without touching `.env`. All `.env*` files except `.env.template` are gitignored.

| Variable | Description |
| --- | --- |
| `DISCORD_TOKEN` | Discord bot token |
| `DISCORD_BOT_APPLICATION_ID` | Discord application ID |
| `GEMINI_API_KEY` | Google Gemini API key |
| `YOU_TUBE_DATA_API_KEY` | YouTube Data API v3 key |
| `TWITCH_APP_CLIENT_ID` | Twitch application client ID |
| `TWITCH_APP_CLIENT_SECRET` | Twitch application client secret |
| `LOGGING_WEB_HOOK_URL` | Discord webhook URL for error logging |

### Character Definition

AI characters are configured in `resource/character.toml`. Copy the template to get started:

```bash
cp resource/character.toml.template resource/character.toml
```

Each character entry has the following fields:

```toml
[[characters]]
name = "Character Name"
title = "Title"
characteristics = ["trait1", "trait2", "trait3"]
```

### Locale Override

You can override any localized string by creating `resource/locale/ja-JP.override.ftl`. This file is gitignored and will not be committed.

## Building & Running

### Local

With direnv active, the toolchain and the environment variables from `.env` are already loaded in the shell:

```bash
cargo build --release
cargo run
```

Without direnv, enter the development shell manually with `nix develop` and load the environment variables yourself.

### Docker

```bash
docker build -t discord-bot .
docker run --env-file .env discord-bot
```

### Railway

The project includes a `.railwayignore` for deployment on [Railway](https://railway.app/). The Railway CLI is available inside the Nix development shell.

## Tech Stack

| Category | Technology |
| --- | --- |
| Language | Rust (Edition 2024) |
| Discord Library | Serenity |
| Async Runtime | Tokio |
| AI Text Generation | Google Gemini API (`gemini-3.8-flash`) |
| AI Image Generation | Google Gemini API (`gemini-3.1-flash-image-preview`) |
| HTTP Client | reqwest |
| Data Storage | In-memory (DashMap) |
| Localization | Fluent (Japanese) |
| Logging | tracing / tracing-subscriber |
| Development Environment | Nix flake + direnv |

---

<sub>This document was generated by Claude Opus 4.6 on [Claude Code](https://claude.com/claude-code) and reviewed and adjusted by [@voidCaffeLatte](https://github.com/voidCaffeLatte).</sub>
