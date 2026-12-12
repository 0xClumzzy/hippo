//! Shell completion scripts for bash, zsh, and fish.

use crate::card::DOMAINS;
use crate::cli::CompletionShell;

pub const COMMANDS: &[&str] = &[
    "draw",
    "start",
    "done",
    "note",
    "review",
    "list",
    "search",
    "domains",
    "stats",
    "tui",
    "check",
    "export",
    "completions",
    "help",
];

const STATUSES: &[&str] = &["unseen", "drawn", "active", "done", "mastered"];
const SHELLS: &[&str] = &["bash", "zsh", "fish"];

fn words(values: &[&str]) -> String {
    values.join(" ")
}

fn domain_words() -> String {
    DOMAINS
        .into_iter()
        .map(|domain| domain.key())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn render(shell: CompletionShell) -> String {
    match shell {
        CompletionShell::Bash => render_bash(),
        CompletionShell::Zsh => render_zsh(),
        CompletionShell::Fish => render_fish(),
    }
}

fn render_bash() -> String {
    let commands = words(COMMANDS);
    let domains = domain_words();
    let statuses = words(STATUSES);
    let shells = words(SHELLS);

    format!(
        r#"# bash completion for hippo
_hippo() {{
    local cur prev command
    cur="${{COMP_WORDS[COMP_CWORD]}}"
    prev="${{COMP_WORDS[COMP_CWORD-1]}}"
    command="${{COMP_WORDS[1]}}"

    local commands="{commands}"
    local domains="{domains}"
    local statuses="{statuses}"
    local shells="{shells}"

    case "$prev" in
        --domain|-d)
            COMPREPLY=( $(compgen -W "$domains" -- "$cur") )
            return 0
            ;;
        --status)
            COMPREPLY=( $(compgen -W "$statuses" -- "$cur") )
            return 0
            ;;
    esac

    if [[ $COMP_CWORD -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "$commands --domain -d" -- "$cur") )
        return 0
    fi

    case "$command" in
        start|done|note)
            if [[ $COMP_CWORD -eq 2 ]]; then
                COMPREPLY=( $(compgen -W "$(hippo __complete-card-ids 2>/dev/null)" -- "$cur") )
            elif [[ $command == note && $COMP_CWORD -eq 3 ]]; then
                COMPREPLY=( $(compgen -W "--append --clear" -- "$cur") )
            fi
            return 0
            ;;
        completions)
            if [[ $COMP_CWORD -eq 2 ]]; then
                COMPREPLY=( $(compgen -W "$shells" -- "$cur") )
            fi
            return 0
            ;;
        check)
            COMPREPLY=( $(compgen -f -- "$cur") )
            return 0
            ;;
        export)
            COMPREPLY=( $(compgen -W "--markdown" -- "$cur") )
            return 0
            ;;
        draw|list|search)
            local options="--domain -d"
            if [[ $command == search ]]; then
                options="$options --status --difficulty"
            fi
            COMPREPLY=( $(compgen -W "$options" -- "$cur") )
            return 0
            ;;
    esac

    return 0
}}
complete -F _hippo hippo
"#
    )
}

fn render_zsh() -> String {
    let commands = words(COMMANDS);
    let domains = domain_words();
    let statuses = words(STATUSES);
    let shells = words(SHELLS);

    format!(
        r#"#compdef hippo

_hippo() {{
    local -a commands domains statuses shells ids
    commands=({commands})
    domains=({domains})
    statuses=({statuses})
    shells=({shells})

    if (( CURRENT == 2 )); then
        if [[ $words[CURRENT-1] == (--domain|-d) ]]; then
            _describe 'domain' domains
        else
            _describe 'command' commands
        fi
        return
    fi

    if [[ $words[CURRENT-1] == (--domain|-d) ]]; then
        _describe 'domain' domains
        return
    elif [[ $words[CURRENT-1] == --status ]]; then
        _describe 'status' statuses
        return
    fi

    case $words[2] in
        start|done|note)
            if (( CURRENT == 3 )); then
                ids=(${{(f)"$(hippo __complete-card-ids 2>/dev/null)"}})
                _describe 'card id' ids
            elif (( CURRENT == 4 )) && [[ $words[2] == note ]]; then
                compadd -- --append --clear
            fi
            ;;
        completions)
            if (( CURRENT == 3 )); then
                _describe 'shell' shells
            fi
            ;;
        check)
            _files
            ;;
        export)
            compadd -- --markdown
            ;;
        draw|list|search)
            local -a options
            options=(--domain -d)
            if [[ $words[2] == search ]]; then
                options+=(--status --difficulty)
            fi
            _describe 'option' options
            ;;
    esac
}}

compdef _hippo hippo
"#
    )
}

fn render_fish() -> String {
    let commands = words(COMMANDS);
    let domains = domain_words();
    let statuses = words(STATUSES);

    format!(
        r#"# fish completion for hippo
complete -c hippo -n '__fish_use_subcommand' -a '{commands}'
complete -c hippo -s d -l domain -a '{domains}'
complete -c hippo -n '__fish_seen_subcommand_from start done note' -a '(hippo __complete-card-ids 2>/dev/null)'
complete -c hippo -n '__fish_seen_subcommand_from note' -l append
complete -c hippo -n '__fish_seen_subcommand_from note' -l clear
complete -c hippo -n '__fish_seen_subcommand_from search' -l status -a '{statuses}'
complete -c hippo -n '__fish_seen_subcommand_from search' -l difficulty -a '1 2 3 4 5'
complete -c hippo -n '__fish_seen_subcommand_from completions' -a 'bash zsh fish'
complete -c hippo -n '__fish_seen_subcommand_from check' -F
complete -c hippo -n '__fish_seen_subcommand_from export' -l markdown
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_all_shells_with_dynamic_card_ids() {
        for shell in [CompletionShell::Bash, CompletionShell::Zsh, CompletionShell::Fish] {
            let script = render(shell);
            assert!(script.contains("hippo __complete-card-ids"));
            assert!(script.contains("ai"));
            assert!(script.contains("cyber"));
            assert!(script.contains("search"));
            assert!(script.contains("export"));
        }
    }
}
