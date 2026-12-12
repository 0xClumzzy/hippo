//! Deck discovery: built-in cards compiled in, user cards from the config dir.

use std::collections::BTreeMap;
use std::path::Path;

use crate::card::Card;
use crate::state;

const BUILTIN: &[(&str, &str)] = &[
    ("ai/agent-loop", include_str!("../deck/ai/agent-loop.toml")),
    ("ai/evals", include_str!("../deck/ai/evals.toml")),
    ("ai/finetune", include_str!("../deck/ai/finetune.toml")),
    ("ai/interpretability", include_str!("../deck/ai/interpretability.toml")),
    ("ai/mcp", include_str!("../deck/ai/mcp.toml")),
    ("ai/rag", include_str!("../deck/ai/rag.toml")),
    ("ai/transformer", include_str!("../deck/ai/transformer.toml")),
    ("cyber/active-directory", include_str!("../deck/cyber/active-directory.toml")),
    ("cyber/blue", include_str!("../deck/cyber/blue.toml")),
    ("cyber/blockchain", include_str!("../deck/cyber/blockchain.toml")),
    ("cyber/bug-bounty", include_str!("../deck/cyber/bug-bounty.toml")),
    ("cyber/cloud", include_str!("../deck/cyber/cloud.toml")),
    ("cyber/crypto", include_str!("../deck/cyber/crypto.toml")),
    ("cyber/exploit-dev", include_str!("../deck/cyber/exploit-dev.toml")),
    ("cyber/forensics", include_str!("../deck/cyber/forensics.toml")),
    ("cyber/game-hacking", include_str!("../deck/cyber/game-hacking.toml")),
    ("cyber/hardware", include_str!("../deck/cyber/hardware.toml")),
    ("cyber/heap-101", include_str!("../deck/cyber/heap-101.toml")),
    ("cyber/kernel-pwn", include_str!("../deck/cyber/kernel-pwn.toml")),
    ("cyber/malware-analysis", include_str!("../deck/cyber/malware-analysis.toml")),
    ("cyber/malware-dev", include_str!("../deck/cyber/malware-dev.toml")),
    ("cyber/mobile", include_str!("../deck/cyber/mobile.toml")),
    ("cyber/osint", include_str!("../deck/cyber/osint.toml")),
    ("cyber/pwn-101", include_str!("../deck/cyber/pwn-101.toml")),
    ("cyber/re-101", include_str!("../deck/cyber/re-101.toml")),
    ("cyber/threat-intel", include_str!("../deck/cyber/threat-intel.toml")),
    ("cyber/web-101", include_str!("../deck/cyber/web-101.toml")),
    ("cyber/wifi", include_str!("../deck/cyber/wifi.toml")),
    ("langs/c-pitfalls", include_str!("../deck/langs/c-pitfalls.toml")),
    ("langs/go-concurrency", include_str!("../deck/langs/go-concurrency.toml")),
    ("langs/python-perf", include_str!("../deck/langs/python-perf.toml")),
    ("langs/rust-ownership", include_str!("../deck/langs/rust-ownership.toml")),
    ("langs/tiny-lua", include_str!("../deck/langs/tiny-lua.toml")),
    ("langs/type-system", include_str!("../deck/langs/type-system.toml")),
    ("lowlevel/bump-allocator", include_str!("../deck/lowlevel/bump-allocator.toml")),
    ("lowlevel/ebpf", include_str!("../deck/lowlevel/ebpf.toml")),
    ("lowlevel/kernel-module", include_str!("../deck/lowlevel/kernel-module.toml")),
    ("lowlevel/syscalls", include_str!("../deck/lowlevel/syscalls.toml")),
    ("lowlevel/unsafe-rust", include_str!("../deck/lowlevel/unsafe-rust.toml")),
    ("lowlevel/x86-asm", include_str!("../deck/lowlevel/x86-asm.toml")),
    ("misc/git-archaeology", include_str!("../deck/misc/git-archaeology.toml")),
    ("misc/regex", include_str!("../deck/misc/regex.toml")),
    ("misc/shell", include_str!("../deck/misc/shell.toml")),
    ("philosophy/epistemology", include_str!("../deck/philosophy/epistemology.toml")),
    ("philosophy/ethics-ai", include_str!("../deck/philosophy/ethics-ai.toml")),
    ("philosophy/mind", include_str!("../deck/philosophy/mind.toml")),
    ("psychology/attention", include_str!("../deck/psychology/attention.toml")),
    ("psychology/biases", include_str!("../deck/psychology/biases.toml")),
    ("psychology/habits", include_str!("../deck/psychology/habits.toml")),
    ("quant/backtest", include_str!("../deck/quant/backtest.toml")),
    ("quant/microstructure", include_str!("../deck/quant/microstructure.toml")),
    ("quant/options", include_str!("../deck/quant/options.toml")),
    ("quant/orderbook", include_str!("../deck/quant/orderbook.toml")),
    ("research/experiment", include_str!("../deck/research/experiment.toml")),
    ("research/paper", include_str!("../deck/research/paper.toml")),
    ("research/sources", include_str!("../deck/research/sources.toml")),
    ("research/stats", include_str!("../deck/research/stats.toml")),
    ("self/deep-work", include_str!("../deck/self/deep-work.toml")),
    ("self/notes", include_str!("../deck/self/notes.toml")),
    ("self/spaced-repetition", include_str!("../deck/self/spaced-repetition.toml")),
    ("ai/agent-memory", include_str!("../deck/ai/agent-memory.toml")),
    ("ai/context-engineering", include_str!("../deck/ai/context-engineering.toml")),
    ("ai/guardrails", include_str!("../deck/ai/guardrails.toml")),
    ("ai/security-agent-boss", include_str!("../deck/ai/security-agent-boss.toml")),
    ("cyber/incident-response", include_str!("../deck/cyber/incident-response.toml")),
    ("cyber/network-fundamentals", include_str!("../deck/cyber/network-fundamentals.toml")),
    ("cyber/password-attacks", include_str!("../deck/cyber/password-attacks.toml")),
    ("cyber/prompt-injection", include_str!("../deck/cyber/prompt-injection.toml")),
    ("cyber/threat-modeling", include_str!("../deck/cyber/threat-modeling.toml")),
    ("lowlevel/database", include_str!("../deck/lowlevel/database.toml")),
    ("lowlevel/hashmap", include_str!("../deck/lowlevel/hashmap.toml")),
    ("lowlevel/http-server", include_str!("../deck/lowlevel/http-server.toml")),
    ("misc/vim", include_str!("../deck/misc/vim.toml")),
    ("philosophy/free-will", include_str!("../deck/philosophy/free-will.toml")),
    ("quant/portfolio", include_str!("../deck/quant/portfolio.toml")),
    ("quant/time-series", include_str!("../deck/quant/time-series.toml")),
    ("research/writing", include_str!("../deck/research/writing.toml")),
    ("lowlevel/container", include_str!("../deck/lowlevel/container.toml")),
    ("lowlevel/emulator", include_str!("../deck/lowlevel/emulator.toml")),
    ("lowlevel/debugger", include_str!("../deck/lowlevel/debugger.toml")),
    ("lowlevel/bittorrent", include_str!("../deck/lowlevel/bittorrent.toml")),
    ("langs/regex-engine", include_str!("../deck/langs/regex-engine.toml")),
    ("langs/json-parser", include_str!("../deck/langs/json-parser.toml")),
    ("ai/llm-scratch", include_str!("../deck/ai/llm-scratch.toml")),
    ("quant/execution", include_str!("../deck/quant/execution.toml")),
    ("quant/statarb", include_str!("../deck/quant/statarb.toml")),
    ("cyber/ctf", include_str!("../deck/cyber/ctf.toml")),
    ("cyber/fuzzing", include_str!("../deck/cyber/fuzzing.toml")),
    ("misc/shell-project", include_str!("../deck/misc/shell-project.toml")),
];

pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn load() -> (Self, Vec<String>) {
        let mut warnings = Vec::new();
        let mut map: BTreeMap<String, Card> = BTreeMap::new();

        for (name, text) in BUILTIN {
            match toml::from_str::<Card>(text) {
                Ok(card) => {
                    map.insert(card.id.clone(), card);
                }
                Err(err) => warnings.push(format!("☾ built-in card {name} didn't parse: {err}")),
            }
        }

        load_user_deck(&mut map, &mut warnings);
        (Self {
            cards: map.into_values().collect(),
        }, warnings)
    }

    pub fn get(&self, id: &str) -> Option<&Card> {
        self.cards.iter().find(|card| card.id == id)
    }
}

fn load_user_deck(map: &mut BTreeMap<String, Card>, warnings: &mut Vec<String>) {
    let dir = state::config_dir().join("deck");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Ok(inner) = std::fs::read_dir(&path) {
                for file in inner.flatten() {
                    load_card_file(&file.path(), map, warnings);
                }
            }
        } else {
            load_card_file(&path, map, warnings);
        }
    }
}

fn load_card_file(path: &Path, map: &mut BTreeMap<String, Card>, warnings: &mut Vec<String>) {
    if path.extension().and_then(|ext| ext.to_str()) != Some("toml") {
        return;
    }
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            warnings.push(format!("☾ could not read {}: {err}", path.display()));
            return;
        }
    };
    match toml::from_str::<Card>(&text) {
        Ok(card) => {
            map.insert(card.id.clone(), card);
        }
        Err(err) => warnings.push(format!("☾ {} didn't parse: {err}", path.display())),
    }
}
