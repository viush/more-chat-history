//! More Chat History: native Horizon mod on `horizon-mod-api`.
//! Captures incoming chat & system messages beyond vanilla's 100-message cap and provides
//! `/chathistory` client commands to browse, search, and manage extended history.

mod history;

use history::ChatHistory;
use mod_api::{
    ClientChatReceivedEvent, ClientHost, Command, CommandEvent, Hooks,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, SettingSpec, Text,
    runtime::Flow, text::TextContent,
};
use std::sync::Mutex;

const MOD_ID: &str = "more_chat_history";
const CAP_SETTING: &str = "history_limit";
const CAP_CHOICES: [&str; 4] = ["1000", "4096", "16384", "65536"];
const DEFAULT_CAP_INDEX: usize = 2;

struct Mod {
    history: Mutex<ChatHistory>,
}

impl Default for Mod {
    fn default() -> Self {
        Self {
            history: Mutex::new(ChatHistory::default()),
        }
    }
}

fn sync_capacity(host: &dyn ClientHost, history: &mut ChatHistory) {
    if let Some(choice) = host.setting(MOD_ID, CAP_SETTING)
        && let Ok(cap) = choice.parse::<usize>()
    {
        history.set_capacity(cap);
    }
}

fn text_to_plain(text: &Text, out: &mut String) {
    match &text.content {
        TextContent::Literal(s) => out.push_str(s),
        TextContent::Translatable {
            key,
            fallback,
            arguments,
        } => {
            if let Some(fb) = fallback {
                out.push_str(fb);
            } else {
                out.push_str(key);
                if !arguments.is_empty() {
                    out.push('(');
                    for (i, arg) in arguments.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        text_to_plain(arg, out);
                    }
                    out.push(')');
                }
            }
        }
        TextContent::Keybind(k) => out.push_str(k),
        TextContent::Selector { pattern, .. } => out.push_str(pattern),
        TextContent::Score { name, objective } => {
            out.push_str(name);
            out.push(':');
            out.push_str(objective);
        }
        TextContent::Nbt { path, .. } => out.push_str(path),
        _ => {}
    }
    for child in &text.children {
        text_to_plain(child, out);
    }
}

fn tell(host: &mut dyn ClientHost, msg: impl Into<String>) {
    let _ = host.chat_line(Text::literal(msg.into()));
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(SettingSpec::choice(
            CAP_SETTING,
            "more_chat_history.setting.history_limit",
            CAP_CHOICES,
            DEFAULT_CAP_INDEX,
        ));
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        for usage in [
            "chathistory",
            "chathistory count",
            "chathistory clear",
            "chathistory recent",
            "chathistory recent <count:integer>",
            "chathistory page <page:integer>",
            "chathistory search <query:greedy>",
        ] {
            event.commands.push(Command::new(usage));
        }
    }

    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        if event.overlay || !host.on(MOD_ID) {
            return Flow::Continue;
        }
        let mut plain = String::new();
        text_to_plain(&event.message, &mut plain);
        if !plain.is_empty()
            && let Ok(mut history) = self.history.lock()
        {
            sync_capacity(host, &mut history);
            let kind = if event.system { "SYSTEM" } else { "CHAT" };
            history.push(kind, plain);
        }
        Flow::Continue
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let raw = event.command.trim();
        let Some(rest) = raw
            .strip_prefix("chathistory")
            .filter(|r| r.is_empty() || r.starts_with(' '))
        else {
            return Flow::Continue;
        };

        let args = rest.trim();
        let Ok(mut history) = self.history.lock() else {
            return Flow::Cancel;
        };
        sync_capacity(host, &mut history);

        if args.is_empty() || args == "count" {
            tell(
                host,
                format!(
                    "[MoreChatHistory] Stored {}/{} messages. Use /chathistory recent [n], page <n>, search <text>, or clear.",
                    history.len(),
                    history.capacity()
                ),
            );
        } else if args == "clear" {
            history.clear();
            tell(host, "[MoreChatHistory] Cleared extended chat history.");
        } else if args == "recent" || args.starts_with("recent ") {
            let n = args
                .strip_prefix("recent")
                .unwrap_or("")
                .trim()
                .parse::<usize>()
                .unwrap_or(15)
                .clamp(1, 50);
            let items = history.recent(n);
            tell(
                host,
                format!("[MoreChatHistory] Showing last {} message(s):", items.len()),
            );
            for entry in items {
                tell(host, format!("#{} [{}] {}", entry.index, entry.kind, entry.text));
            }
        } else if let Some(page_arg) = args.strip_prefix("page ") {
            let page_num = page_arg.trim().parse::<usize>().unwrap_or(1).max(1);
            let (items, total) = history.page(page_num, 10);
            if total == 0 {
                tell(host, "[MoreChatHistory] History is empty.");
            } else {
                tell(
                    host,
                    format!("[MoreChatHistory] Page {}/{total} (newest first):", page_num.min(total)),
                );
                for entry in items {
                    tell(host, format!("#{} [{}] {}", entry.index, entry.kind, entry.text));
                }
            }
        } else if let Some(query) = args.strip_prefix("search ") {
            let hits = history.search(query, 20);
            tell(
                host,
                format!("[MoreChatHistory] {} match(es) for \"{}\":", hits.len(), query.trim()),
            );
            for entry in hits {
                tell(host, format!("#{} [{}] {}", entry.index, entry.kind, entry.text));
            }
        } else {
            tell(
                host,
                "[MoreChatHistory] Usage: /chathistory [count|recent [n]|page <n>|search <query>|clear]",
            );
        }

        Flow::Cancel
    }
}
