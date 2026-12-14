# MoreUserTags for MamboCord

Adds a tag for moderative roles and webhooks next to the names of the people who have them:
`Owner`, `Admin`, `Staff`, `Mod`, `VC Mod`, `Chat Mod`, `Webhook`.

Ported from Vencord's `MoreUserTags` (GPL-3.0-or-later, Copyright (c) 2022 Vendicated and
contributors; authors Cyn, TheSun, RyanCaoDev, LordElias, AutumnVN, maddie480). Discord draws those
badges in the renderer; Phoenix is native and redraws names from the member objects the gateway
sends, so this port does what `ShowMeYourName` does: it rewrites the traffic instead of the drawing.

What it changes, and only in a server:

- `nick` in every member object in the gateway stream (message authors, member lists and chunks,
  typing, voice states, the initial `READY` and `GUILD_CREATE`), so chat, the member list, mentions
  and profiles show `bob [Mod]`;
- `global_name`/`username` of a message author whose message has a `webhook_id`;
- a `nick` written this way is taken back out of `PATCH /guilds/{guild}/members/{user}`, so a
  moderator's "Change Nickname" field never sends the tag. The real nickname is never lost: every
  incoming member object carries the nickname Discord itself has.

One tag per person, the first that matches, in Vencord's order: Webhook, Owner, Admin (administrator
permission), Staff (manage server/channels/roles), Mod (manage messages, kick, ban), VC Mod (move,
mute, deafen members), Chat Mod (timeout members). Bots are skipped unless you turn that off.

Difference from Vencord: permissions are computed from the guild's roles only, not the per-channel
overwrites (a plugin here sees the guild, not the permission overwrite cache), and a tag is text in
the name rather than a separate badge.

## Settings

In `config.toml` of the client, section `[plugins.more_user_tags]`. Every key is optional; the
default is shown.

| Key | Default | Meaning |
|:--|:--|:--|
| `format` | `"{name} [{tag}]"` | How a tagged name is built. `{name}` and `{tag}` are replaced |
| `webhook` | `Website` | Tag text, per tag: `webhook`, `owner`, `admin`, `staff`, `mod`, `vc_mod`, `chat_mod` |
| `owner` | `Owner` | |
| `admin` | `Admin` | |
| `staff` | `Staff` | |
| `mod` | `Mod` | |
| `vc_mod` | `VC Mod` | |
| `chat_mod` | `Chat Mod` | |
| `show_webhook`, `show_owner`, … | `true` | Turn a single tag off |
| `tag_bots` | `false` | Also tag bots that are not webhooks |

```toml
[plugins.more_user_tags]
format = "{name} ({tag})"
mod = "MOD"
tag_bots = false
show_webhook = false
```

## Install

Windows, with the client closed:

```powershell
mambocord install .\more_user_tags.zip      # MamboCord
phoecord  install .\more_user_tags.zip      # PhoeCord 1.0.9, the compat build
```

Then turn it on in the plugin list. It needs no rights: it reads settings and rewrites gateway
payloads, never messages or the network outside Discord.

## Build

```sh
cargo build --release --target wasm32-wasip2                 # MamboCord package
cargo build --release --target wasm32-wasip2 \
  --features phoecord-compat                                # PhoeCord package
zip -j more_user_tags.zip plugin.toml target/wasm32-wasip2/release/more_user_tags.wasm
```

The `phoecord-compat` feature is forwarded to the SDK and generates the same API from
`wit/compat/phoecord.wit`, whose package is still `phoecord:plugin@1.0.0`; a PhoeCord 1.x host
links components by that name. `.github/workflows/plugin.yml` builds and zips both variants.
