//! MoreUserTags: a tag next to the names of owners, admins, staff, moderators and webhooks.
//!
//! Ported from Vencord `src/plugins/moreUserTags.ts` (GPL-3.0-or-later, Copyright (c) 2022
//! Vendicated and contributors; authors Cyn, TheSun, RyanCaoDev, LordElias, AutumnVN, maddie480).
//! Vencord adds badge components while Discord's renderer draws a name; Phoenix draws the member
//! object the gateway sent, so this port rewrites the traffic instead, the way `show_me_your_name`
//! does: every member object in the stream gets `nick = "<name> [<tag>]"`, and the client then
//! shows that line in chat, the member list, mentions, typing and profiles.
//!
//! Rules, in Vencord's order, first match wins: Webhook (the message carries `webhook_id`), Owner
//! (`guild.owner_id`), Admin (administrator permission), Staff (manage server, channels or roles),
//! Mod (manage messages, kick, ban), VC Mod (move, mute, deafen members), Chat Mod (timeout
//! members). Permissions come from the guild's roles, not from per-channel overwrites.
//!
//! A name written here is not sent back: `PATCH /guilds/{guild}/members/{user}` loses the suffix
//! before it leaves, so a moderator's "Change Nickname" field keeps the real nickname. Nothing is
//! kept between events except the guild role tables: every member object arrives with the roles
//! Discord itself put on it.

use mambocord::{Event, EventKind, Manifest, Node, Outcome, Plugin, Tree, host};
use std::collections::HashMap;

const PLUGIN_ID: &str = "more_user_tags";
const DEFAULT_FORMAT: &str = "{name} [{tag}]";

/// Administrators.
const ADMINISTRATOR: u64 = 1 << 3;
/// Manage channels.
const MANAGE_CHANNELS: u64 = 1 << 4;
/// Manage server (guild).
const MANAGE_GUILD: u64 = 1 << 5;
/// Kick members.
const KICK_MEMBERS: u64 = 1 << 1;
/// Ban members.
const BAN_MEMBERS: u64 = 1 << 2;
/// Manage messages.
const MANAGE_MESSAGES: u64 = 1 << 13;
/// Manage roles.
const MANAGE_ROLES: u64 = 1 << 28;
/// Mute members.
const MUTE_MEMBERS: u64 = 1 << 22;
/// Deafen members.
const DEAFEN_MEMBERS: u64 = 1 << 23;
/// Move members.
const MOVE_MEMBERS: u64 = 1 << 24;
/// Timeout members (moderate members).
const MODERATE_MEMBERS: u64 = 1 << 40;

/// One tag: its settings key, its default text, and the permissions any one of which earns it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    Webhook,
    Owner,
    Admin,
    Staff,
    Mod,
    VcMod,
    ChatMod,
}

impl Tag {
    const ALL: [Tag; 7] = [
        Tag::Webhook,
        Tag::Owner,
        Tag::Admin,
        Tag::Staff,
        Tag::Mod,
        Tag::VcMod,
        Tag::ChatMod,
    ];

    /// The `config.toml` key that holds this tag's text.
    fn key(self) -> &'static str {
        match self {
            Tag::Webhook => "webhook",
            Tag::Owner => "owner",
            Tag::Admin => "admin",
            Tag::Staff => "staff",
            Tag::Mod => "mod",
            Tag::VcMod => "vc_mod",
            Tag::ChatMod => "chat_mod",
        }
    }

    fn default_text(self) -> &'static str {
        match self {
            Tag::Webhook => "Website",
            Tag::Owner => "Owner",
            Tag::Admin => "Admin",
            Tag::Staff => "Staff",
            Tag::Mod => "Mod",
            Tag::VcMod => "VC Mod",
            Tag::ChatMod => "Chat Mod",
        }
    }

    /// The permissions that earn this tag; empty when it is not a permission tag.
    fn permissions(self) -> &'static [u64] {
        match self {
            Tag::Webhook | Tag::Owner => &[],
            Tag::Admin => &[ADMINISTRATOR],
            Tag::Staff => &[MANAGE_GUILD, MANAGE_CHANNELS, MANAGE_ROLES],
            Tag::Mod => &[MANAGE_MESSAGES, KICK_MEMBERS, BAN_MEMBERS],
            Tag::VcMod => &[MOVE_MEMBERS, MUTE_MEMBERS, DEAFEN_MEMBERS],
            Tag::ChatMod => &[MODERATE_MEMBERS],
        }
    }
}

/// The settings of one event, read from `[plugins.more_user_tags]` in `config.toml`.
struct Config {
    format: String,
    texts: [String; 7],
    show: [bool; 7],
    tag_bots: bool,
}

impl Config {
    fn load() -> Config {
        let mut cfg = Config {
            format: setting_str("format").unwrap_or_else(|| DEFAULT_FORMAT.to_string()),
            texts: std::array::from_fn(|_| String::new()),
            show: [true; 7],
            tag_bots: setting_bool("tag_bots").unwrap_or(false),
        };
        for (i, tag) in Tag::ALL.iter().enumerate() {
            cfg.texts[i] = setting_str(tag.key()).unwrap_or_else(|| tag.default_text().to_string());
            let key = format!("show_{}", tag.key());
            cfg.show[i] = setting_bool(&key).unwrap_or(true);
        }
        if cfg.format.is_empty() || !cfg.format.contains("{name}") {
            cfg.format = DEFAULT_FORMAT.to_string();
        }
        cfg
    }

    fn text(&self, tag: Tag) -> &str {
        let i = Tag::ALL.iter().position(|t| *t == tag).unwrap_or(0);
        &self.texts[i]
    }

    fn shows(&self, tag: Tag) -> bool {
        Tag::ALL
            .iter()
            .position(|t| *t == tag)
            .map(|i| self.show[i])
            .unwrap_or(true)
    }

    /// `bob [Mod]` for the name and tag, with the configured format.
    fn render(&self, name: &str, tag: Tag) -> String {
        self.format
            .replace("{name}", name)
            .replace("{tag}", self.text(tag))
    }

    /// `s` without a tag this plugin would have added, so a name is never tagged twice.
    fn strip(&self, s: &str) -> &str {
        let Some(open) = s.rfind(" [") else {
            return s;
        };
        let Some(end) = s[open + 2..].find(']') else {
            return s;
        };
        let inner = &s[open + 2..open + 2 + end];
        let ours = Tag::ALL
            .iter()
            .any(|t| self.text(*t) == inner || t.default_text() == inner);
        if ours { &s[..open] } else { s }
    }
}

fn setting_str(key: &str) -> Option<String> {
    let tree = host::setting(key)?;
    node_text(&tree, *tree.nodes.first()?).map(str::to_string)
}

fn setting_bool(key: &str) -> Option<bool> {
    let tree = host::setting(key)?;
    match tree.nodes.first()? {
        Node::Bool(b) => Some(*b),
        Node::Int(i) => Some(*i != 0),
        node => node_text(&tree, node).map(|s| s == "true" || s == "1"),
    }
}

/// The text of a string, atom or binary node.
fn node_text<'a>(tree: &'a Tree, node: &'a Node) -> Option<&'a str> {
    match node {
        Node::String(s) | Node::Atom(s) => Some(s),
        Node::Bin(b) | Node::Charlist(b) => std::str::from_utf8(b).ok(),
        _ => None,
    }
}

/// The value index under `key` in the map at `map`.
fn map_get(tree: &Tree, map: usize, key: &str) -> Option<usize> {
    let Node::Map(pairs) = tree.nodes.get(map)? else {
        return None;
    };
    pairs.iter().find_map(|(k, v)| {
        let k = usize::try_from(*k).ok()?;
        (node_text(tree, tree.nodes.get(k)?) == Some(key)).then_some(*v as usize)
    })
}

/// All item indexes of the list at `list`.
fn list_items(tree: &Tree, list: usize) -> Vec<usize> {
    match tree.nodes.get(list) {
        Some(Node::List(items)) => items.iter().map(|i| *i as usize).collect(),
        _ => Vec::new(),
    }
}

fn push(tree: &mut Tree, node: Node) -> u32 {
    tree.nodes.push(node);
    u32::try_from(tree.nodes.len() - 1).unwrap_or(0)
}

/// `map[key] = <string>`, adding the key when the map does not have it yet.
fn set_str(tree: &mut Tree, map: usize, key: &str, value: String) {
    let existing = map_get(tree, map, key);
    let value_index = push(tree, Node::String(value));
    let key_index = existing.is_none().then(|| push(tree, Node::String(key.to_string())));
    let Node::Map(pairs) = &mut tree.nodes[map] else {
        return;
    };
    match existing {
        Some(old) => {
            if let Some(pair) = pairs.iter_mut().find(|(_, v)| *v as usize == old) {
                pair.1 = value_index;
            }
        }
        None => {
            if let Some(key_index) = key_index {
                pairs.push((key_index, value_index));
            }
        }
    }
}

fn is_true(tree: &Tree, i: usize) -> bool {
    match tree.nodes.get(i) {
        Some(Node::Bool(b)) => *b,
        Some(node) => node_text(tree, node).map(|s| s == "true").unwrap_or(false),
        None => false,
    }
}

/// An id either as a JSON string or an ETF integer.
fn id_at(tree: &Tree, i: usize) -> Option<u64> {
    match tree.nodes.get(i)? {
        Node::Int(n) => u64::try_from(*n).ok(),
        Node::Big((0, low)) => Some(*low),
        node => node_text(tree, node)?.parse().ok(),
    }
}

/// A Discord permission bitfield: a decimal string in JSON, an integer in ETF.
fn perms_at(tree: &Tree, i: usize) -> u64 {
    match tree.nodes.get(i) {
        Some(Node::Int(n)) => u64::try_from(*n).unwrap_or(0),
        Some(Node::Big((0, low))) => *low,
        Some(node) => node_text(tree, node)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0),
        None => 0,
    }
}

/// One guild's permission table: its owner and the permissions of every role.
#[derive(Default)]
struct Guild {
    owner: u64,
    roles: HashMap<u64, u64>,
}

/// What the plugin knows: one entry per guild that has been seen.
struct Tags {
    guilds: HashMap<u64, Guild>,
}

impl Tags {
    /// Reads `owner_id` and `roles` from a guild object into the table.
    fn learn(&mut self, tree: &Tree, guild: usize) -> Option<u64> {
        let id = map_get(tree, guild, "id").and_then(|i| id_at(tree, i))?;
        let entry = self.guilds.entry(id).or_default();
        if let Some(i) = map_get(tree, guild, "owner_id").and_then(|i| id_at(tree, i)) {
            entry.owner = i;
        }
        if let Some(roles) = map_get(tree, guild, "roles") {
            if let Some(Node::List(_)) = tree.nodes.get(roles) {
                let mut table = HashMap::new();
                for role in list_items(tree, roles) {
                    let Some(role_id) = map_get(tree, role, "id").and_then(|i| id_at(tree, i))
                    else {
                        continue;
                    };
                    let perms = map_get(tree, role, "permissions")
                        .map(|i| perms_at(tree, i))
                        .unwrap_or(0);
                    table.insert(role_id, perms);
                }
                entry.roles = table;
            }
        }
        Some(id)
    }

    /// The permissions `user` has in `guild_id` from its roles; `None` when the guild is unknown.
    fn permissions(&self, guild_id: u64, roles: &[u64]) -> Option<u64> {
        let guild = self.guilds.get(&guild_id)?;
        Some(roles.iter().fold(0, |acc, role| {
            acc | guild.roles.get(role).copied().unwrap_or(0)
        }))
    }

    fn owner(&self, guild_id: u64) -> Option<u64> {
        self.guilds.get(&guild_id).map(|g| g.owner)
    }

    /// The tag `user_id` earns in `guild_id`, in Vencord's order.
    fn tag(&self, cfg: &Config, guild_id: u64, user_id: u64, roles: &[u64]) -> Option<Tag> {
        let perms = self.permissions(guild_id, roles).unwrap_or(0);
        let owner = self.owner(guild_id) == Some(user_id);
        for tag in Tag::ALL {
            if tag == Tag::Webhook {
                continue;
            }
            if !cfg.shows(tag) {
                continue;
            }
            let earned = if tag == Tag::Owner {
                owner
            } else {
                tag.permissions().iter().any(|bit| perms & *bit != 0)
            };
            if earned {
                return Some(tag);
            }
        }
        None
    }
}

/// Every member object under `start`: a map with a `roles` list and a `user` map that has an `id`.
fn collect_members(tree: &Tree, start: usize, out: &mut Vec<usize>) {
    let Some(node) = tree.nodes.get(start) else {
        return;
    };
    match node {
        Node::Map(pairs) => {
            let has_user = map_get(tree, start, "user").is_some_and(|u| {
                map_get(tree, u, "id").is_some() && matches!(tree.nodes.get(u), Some(Node::Map(_)))
            });
            let has_roles = map_get(tree, start, "roles")
                .is_some_and(|r| matches!(tree.nodes.get(r), Some(Node::List(_))));
            if has_user && has_roles {
                out.push(start);
                return;
            }
            for (_, v) in pairs {
                collect_members(tree, *v as usize, out);
            }
        }
        Node::List(items) => {
            for item in items {
                collect_members(tree, *item as usize, out);
            }
        }
        Node::Tuple(items) => {
            for item in items {
                collect_members(tree, *item as usize, out);
            }
        }
        _ => {}
    }
}

impl Tags {
    /// Rewrites the nickname of every member object under `start` that has a tag.
    fn rewrite(&self, cfg: &Config, tree: &mut Tree, start: usize, guild_id: u64) -> bool {
        let mut members = Vec::new();
        collect_members(tree, start, &mut members);
        let mut touched = false;
        for member in members {
            touched |= self.rewrite_one(cfg, tree, member, guild_id);
        }
        touched
    }

    fn rewrite_one(&self, cfg: &Config, tree: &mut Tree, member: usize, guild_id: u64) -> bool {
        let Some(user) = map_get(tree, member, "user") else {
            return false;
        };
        let Some(user_id) = map_get(tree, user, "id").and_then(|i| id_at(tree, i)) else {
            return false;
        };
        let bot = map_get(tree, user, "bot").is_some_and(|i| is_true(tree, i));
        if bot && !cfg.tag_bots {
            return false;
        }
        let roles: Vec<u64> = map_get(tree, member, "roles")
            .map(|r| list_items(tree, r))
            .unwrap_or_default()
            .into_iter()
            .filter_map(|i| id_at(tree, i))
            .collect();
        let Some(tag) = self.tag(cfg, guild_id, user_id, &roles) else {
            return false;
        };
        let nick = map_get(tree, member, "nick").and_then(|i| node_text(tree, tree.nodes.get(i)?));
        let base = nick
            .map(|n| cfg.strip(n))
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .or_else(|| {
                map_get(tree, user, "global_name")
                    .and_then(|i| node_text(tree, tree.nodes.get(i)?).map(str::to_string))
            })
            .or_else(|| {
                map_get(tree, user, "username")
                    .and_then(|i| node_text(tree, tree.nodes.get(i)?).map(str::to_string))
            })
            .unwrap_or_default();
        if base.is_empty() {
            return false;
        }
        set_str(tree, member, "nick", cfg.render(&base, tag));
        true
    }

    /// `d.author.global_name` (or `username`) of a webhook message gets the webhook tag.
    fn rewrite_webhook(&self, cfg: &Config, tree: &mut Tree, data: usize) -> bool {
        if !cfg.shows(Tag::Webhook) {
            return false;
        }
        let Some(webhook) = map_get(tree, data, "webhook_id") else {
            return false;
        };
        if id_at(tree, webhook).is_none() {
            return false;
        }
        let Some(author) = map_get(tree, data, "author") else {
            return false;
        };
        let Some(base) = map_get(tree, author, "username")
            .and_then(|i| node_text(tree, tree.nodes.get(i)?).map(str::to_string))
        else {
            return false;
        };
        let base = cfg.strip(&base).to_string();
        set_str(tree, author, "global_name", cfg.render(&base, Tag::Webhook));
        true
    }
}

#[mambocord::plugin]
impl Plugin for Tags {
    fn new() -> Self {
        Tags {
            guilds: HashMap::new(),
        }
    }

    fn manifest(&mut self) -> Manifest {
        let mut m = mambocord::manifest(
            PLUGIN_ID,
            "MoreUserTags",
            "Tags owners, admins, staff, moderators and webhooks next to their names",
        );
        m.authors = vec![
            "Cyn".into(),
            "TheSun".into(),
            "RyanCaoDev".into(),
            "LordElias".into(),
            "AutumnVN".into(),
            "maddie480".into(),
            "ItsFLoweS".into(),
        ];
        m.vencord = Some("MoreUserTags".into());
        m
    }

    fn wants(&mut self, _kind: &EventKind) -> bool {
        true
    }

    fn on_event(&mut self, event: Event) -> Outcome {
        match event {
            Event::Dispatch(d) => self.dispatch(&d.name, d.payload),
            Event::RestRequest(r) => self.strip_request(r),
            _ => Outcome::pass(),
        }
    }
}

impl Tags {
    fn dispatch(&mut self, name: &str, mut payload: Tree) -> Outcome {
        let cfg = Config::load();
        let touched = match name {
            "READY" => self.ready(&cfg, &mut payload),
            "GUILD_CREATE" => {
                let Some(data) = map_get(&payload, 0, "d") else {
                    return Outcome::pass();
                };
                let before = self.learn(&payload, data);
                let touched = before
                    .map(|id| self.rewrite(&cfg, &mut payload, data, id))
                    .unwrap_or(false);
                touched
            }
            "GUILD_UPDATE" => {
                if let Some(data) = map_get(&payload, 0, "d") {
                    self.learn(&payload, data);
                }
                false
            }
            "GUILD_DELETE" => {
                if let Some(data) = map_get(&payload, 0, "d") {
                    if let Some(id) = map_get(&payload, data, "id").and_then(|i| id_at(&payload, i))
                    {
                        self.guilds.remove(&id);
                    }
                }
                false
            }
            "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE" => self.role_set(&payload),
            "GUILD_ROLE_DELETE" => self.role_delete(&payload),
            _ => {
                let Some(data) = map_get(&payload, 0, "d") else {
                    return Outcome::pass();
                };
                let Some(guild_id) = map_get(&payload, data, "guild_id").and_then(|i| id_at(&payload, i))
                else {
                    return Outcome::pass();
                };
                let mut touched = false;
                if name == "MESSAGE_CREATE" || name == "MESSAGE_UPDATE" {
                    touched |= self.rewrite_webhook(&cfg, &mut payload, data);
                }
                touched | self.rewrite(&cfg, &mut payload, data, guild_id)
            }
        };
        if touched {
            Outcome::changed(payload)
        } else {
            Outcome::pass()
        }
    }

    /// `READY.d.guilds[]`: learn every guild, then tag the members it brought with it.
    fn ready(&mut self, cfg: &Config, payload: &mut Tree) -> bool {
        let Some(guilds) = map_get(payload, 0, "d").and_then(|d| map_get(payload, d, "guilds"))
        else {
            return false;
        };
        let mut touched = false;
        for guild in list_items(payload, guilds) {
            let Some(id) = self.learn(payload, guild) else {
                continue;
            };
            touched |= self.rewrite(cfg, payload, guild, id);
        }
        touched
    }

    fn role_set(&mut self, payload: &Tree) -> bool {
        let Some(data) = map_get(payload, 0, "d") else {
            return false;
        };
        let Some(guild_id) = map_get(payload, data, "guild_id").and_then(|i| id_at(payload, i))
        else {
            return false;
        };
        let Some(role) = map_get(payload, data, "role") else {
            return false;
        };
        let Some(role_id) = map_get(payload, role, "id").and_then(|i| id_at(payload, i)) else {
            return false;
        };
        let perms = map_get(payload, role, "permissions")
            .map(|i| perms_at(payload, i))
            .unwrap_or(0);
        self.guilds
            .entry(guild_id)
            .or_default()
            .roles
            .insert(role_id, perms);
        false
    }

    fn role_delete(&mut self, payload: &Tree) -> bool {
        let Some(data) = map_get(payload, 0, "d") else {
            return false;
        };
        let Some(guild_id) = map_get(payload, data, "guild_id").and_then(|i| id_at(payload, i))
        else {
            return false;
        };
        let Some(role_id) = map_get(payload, data, "role_id").and_then(|i| id_at(payload, i))
            .or_else(|| map_get(payload, data, "role").and_then(|r| map_get(payload, r, "id")).and_then(|i| id_at(payload, i)))
        else {
            return false;
        };
        if let Some(guild) = self.guilds.get_mut(&guild_id) {
            guild.roles.remove(&role_id);
        }
        false
    }

    /// A nickname written here must not travel back out with a "Change Nickname".
    fn strip_request(&mut self, request: mambocord::RestRequest) -> Outcome {
        let Some(mut body) = request.body else {
            return Outcome::pass();
        };
        let cfg = Config::load();
        let Some(nick) = map_get(&body, 0, "nick").and_then(|i| {
            node_text(&body, body.nodes.get(i)?).map(str::to_string)
        }) else {
            return Outcome::pass();
        };
        let real = cfg.strip(&nick).to_string();
        if real == nick {
            return Outcome::pass();
        }
        set_str(&mut body, 0, "nick", real);
        Outcome::changed(body)
    }
}
