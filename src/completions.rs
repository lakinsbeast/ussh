//! Shell completion scripts for bash, zsh, and fish (`ussh --completions SHELL`).

pub fn print(shell: &str) -> Result<(), String> {
    match shell {
        "bash" => print!("{BASH}"),
        "zsh" => print!("{ZSH}"),
        "fish" => print!("{FISH}"),
        _ => return Err(format!("unknown shell {shell:?}; expected bash, zsh, or fish")),
    }
    Ok(())
}

const BASH: &str = r#"_ussh_hosts() {
    local hosts=""
    if [ -r "$HOME/.ssh/config" ]; then
        hosts=$(awk 'tolower($1)=="host" { for (i=2; i<=NF; i++) if ($i !~ /[*?!]/) print $i }' "$HOME/.ssh/config" 2>/dev/null)
    fi
    if [ -r "$HOME/.ussh/last" ]; then
        hosts="$hosts $(head -n 1 "$HOME/.ussh/last" 2>/dev/null)"
    fi
    printf '%s\n' $hosts | sort -u
}

_ussh_sessions() {
    local host="$1"
    echo "last"
    [ -z "$host" ] && return
    command ssh -T -o BatchMode=yes -o ConnectTimeout=1 \
        -o ControlMaster=auto -o "ControlPath=%d/.ussh/cm-%C" -o ControlPersist=600 \
        "$host" 'B="$HOME/.local/bin/ussh"; [ -x "$B" ] && "$B" server list' 2>/dev/null \
        | awk 'NF>0 && $1 !~ /^USSH_/ { print $1 }'
}

_ussh() {
    local cur prev words cword
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    words=("${COMP_WORDS[@]}")

    case "$prev" in
        -s|--session)
            local host="" w skip=0
            for w in "${words[@]:1}"; do
                if [ "$skip" -eq 1 ]; then skip=0; continue; fi
                case "$w" in
                    -s|--session|--ssh|--completions) skip=1 ;;
                    -*) ;;
                    *) host="$w" ;;
                esac
            done
            COMPREPLY=( $(compgen -W "$(_ussh_sessions "$host")" -- "$cur") )
            return
            ;;
        --completions)
            COMPREPLY=( $(compgen -W "bash zsh fish" -- "$cur") )
            return
            ;;
        --ssh)
            COMPREPLY=( $(compgen -c -- "$cur") )
            return
            ;;
    esac

    if [[ "$cur" == --completions=* ]]; then
        COMPREPLY=( $(compgen -W "bash zsh fish" -- "${cur#--completions=}") )
        return
    fi

    if [[ "$cur" == -* ]]; then
        local opts="-s --session -n --new -i --pick -l --list --kill --clean --clean= --ssh --ssh= --completions --completions= -h --help -V --version"
        COMPREPLY=( $(compgen -W "$opts" -- "$cur") )
        return
    fi

    COMPREPLY=( $(compgen -W "$(_ussh_hosts)" -- "$cur") )
}

complete -F _ussh ussh
"#;

const ZSH: &str = r#"#compdef ussh

_ussh_hosts() {
    local -a hosts
    if [[ -r "$HOME/.ssh/config" ]]; then
        hosts+=(${(f)"$(awk 'tolower($1)=="host" { for (i=2; i<=NF; i++) if ($i !~ /[*?!]/) print $i }' "$HOME/.ssh/config" 2>/dev/null)"})
    fi
    if [[ -r "$HOME/.ussh/last" ]]; then
        local last
        last=$(head -n 1 "$HOME/.ussh/last" 2>/dev/null)
        [[ -n "$last" ]] && hosts+=("$last")
    fi
    _describe -t hosts 'host' hosts
}

_ussh_sessions() {
    local -a sessions
    sessions=("last:most recently used live session")
    local host="" skip=0 w
    for w in "${words[@]:1}"; do
        if (( skip )); then skip=0; continue; fi
        case "$w" in
            -s|--session|--ssh|--completions) skip=1 ;;
            -*) ;;
            *) host="$w" ;;
        esac
    done
    if [[ -n "$host" ]]; then
        local line name desc
        while IFS= read -r line; do
            [[ -z "$line" || "$line" == USSH_* ]] && continue
            name="${line%%[[:space:]]*}"
            desc="${line#$name}"
            desc="${desc#"${desc%%[![:space:]]*}"}"
            desc="${desc//:/\\:}"
            sessions+=("${name}:${desc}")
        done < <(command ssh -T -o BatchMode=yes -o ConnectTimeout=1 \
            -o ControlMaster=auto -o "ControlPath=%d/.ussh/cm-%C" -o ControlPersist=600 \
            "$host" 'B="$HOME/.local/bin/ussh"; [ -x "$B" ] && "$B" server list' 2>/dev/null)
    fi
    _describe -t sessions 'session' sessions
}

_ussh() {
    _arguments \
        '(-n --new -s --session)'{-s,--session}'[Attach session (or "last" for most recent)]:session:_ussh_sessions' \
        '(-s --session -n --new)'{-n,--new}'[Start a new session with a generated name]' \
        '(-i --pick)'{-i,--pick}'[Pick a session interactively]' \
        '(-l --list)'{-l,--list}'[List sessions on host]' \
        '--kill[End the session on host]' \
        '--clean=-[End sessions idle longer than DAYS (default 7)]:days:' \
        '--ssh=[SSH command to use (e.g. "ssh -p 2222")]:command:' \
        '--completions=[Print shell completions]:shell:(bash zsh fish)' \
        '(- *)'{-h,--help}'[Show help and exit]' \
        '(- *)'{-V,--version}'[Print version and exit]' \
        '1:host:_ussh_hosts'
}

_ussh "$@"
"#;

const FISH: &str = r#"function __ussh_host_from_cmd
    set -l tokens (commandline -opc)
    set -l skip 0
    for t in $tokens[2..-1]
        if test $skip -eq 1
            set skip 0
            continue
        end
        switch $t
            case -s --session --ssh --completions
                set skip 1
            case '-*'
                continue
            case '*'
                echo $t
                return 0
        end
    end
    return 1
end

function __ussh_hosts
    if test -r "$HOME/.ssh/config"
        awk 'tolower($1)=="host" { for (i=2; i<=NF; i++) if ($i !~ /[*?!]/) print $i "\tSSH host" }' "$HOME/.ssh/config" 2>/dev/null
    end
    if test -r "$HOME/.ussh/last"
        set -l h (head -n 1 "$HOME/.ussh/last" 2>/dev/null)
        if test -n "$h"
            printf '%s\tLast host\n' "$h"
        end
    end
end

function __ussh_sessions
    printf 'last\tMost recently used session\n'
    set -l host (__ussh_host_from_cmd)
    if test -z "$host"
        return
    end
    command ssh -T -o BatchMode=yes -o ConnectTimeout=1 \
        -o ControlMaster=auto -o "ControlPath=%d/.ussh/cm-%C" -o ControlPersist=600 \
        "$host" 'B="$HOME/.local/bin/ussh"; [ -x "$B" ] && "$B" server list' 2>/dev/null \
        | while read -l line
            test -z "$line"; and continue
            string match -q 'USSH_*' -- "$line"; and continue
            set -l name (string split -m 1 -f 1 ' ' -- "$line")
            set -l desc (string replace -r '^\S+\s*' '' -- "$line")
            if test -n "$name"
                printf '%s\t%s\n' "$name" "$desc"
            end
        end
end

complete -c ussh -f

# Use -o (non-stackable single-dash) instead of -s because ussh does not
# accept bundled flags like -hiln or glued -sname.
complete -c ussh -o s -l session -r -x -a '(__ussh_sessions)' -d 'Attach session (or last)'
complete -c ussh -o n -l new -d 'Start a new session with a generated name'
complete -c ussh -o i -l pick -d 'Pick a session interactively'
complete -c ussh -o l -l list -d 'List sessions on host'
complete -c ussh -l kill -d 'End the session on host'
complete -c ussh -l clean -d 'End sessions idle longer than DAYS (default 7)'
complete -c ussh -l ssh -r -d 'SSH command to use'
complete -c ussh -l completions -r -x -a 'bash zsh fish' -d 'Print shell completions'
complete -c ussh -o h -l help -d 'Display help and exit'
complete -c ussh -o V -l version -d 'Print version and exit'

complete -c ussh -n 'not __ussh_host_from_cmd >/dev/null' -a '(__ussh_hosts)'
"#;
