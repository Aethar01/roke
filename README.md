# roke

Terminal todo list and Kanban board written in Rust.

- Todo list and 3-column Kanban views with Vim keybindings and mouse support
- Plain JSONL storage (`~/.local/share/roke/todos.jsonl`), with per-project `.roke.jsonl` and `.roke.toml`
- Tags, due/start dates, recurrence, reminders, subtasks, and Markdown notes (`$EDITOR` with YAML frontmatter)
- Scriptable CLI with `--json` output and a stdio MCP server (`roke mcp`)
- TOML config with theme presets, file imports, and live reload
- Two-way sync over SSH, CalDAV, Microsoft To Do, Google Tasks, WebDAV, and local/Syncthing files

## Install

Homebrew (macOS and Linux):

```bash
brew install aethar01/tap/roke
```

Arch Linux ([AUR](https://aur.archlinux.org/packages/roke)):

```bash
yay -S roke   # or paru -S roke
```

From source (Rust 1.75+):

```bash
cargo build --release
install -m 755 target/release/roke ~/.local/bin/roke
```

## Usage

```bash
roke                      # open TUI (auto-discovers .roke.jsonl / .roke.toml)
roke --all                # merge project and global boards
roke --global             # force global board inside a project
roke init                 # create a project-local .roke.jsonl
roke --print-config       # print default config.toml with all options
roke completions zsh      # bash, zsh, fish, elvish, powershell
```

### CLI

Subcommands accept numeric IDs or UIDs, `--file`, `--global`, `--all`, `--json`, and `--color`. Changes reload live in an open TUI. Run `roke --help` for all flags.

```bash
roke list --status todo --tag work --sort priority
roke add "Ship release" -p high -t work --due +3d --repeat weekly --remind -1h
roke add -Q "Weekly retro #team !med @fri ~weekly"
roke edit 1 --priority high --due eow
roke notes 1              # edit task frontmatter + Markdown notes in $EDITOR
roke move 1 2 in-progress
roke done 1 2 3
roke rm 4 5
roke archive              # move Done tasks to archive.jsonl (--list / unarchive)
roke stats --oneline      # compact status line for prompts or tmux
roke auth microsoft       # OAuth login for Microsoft To Do or Google Tasks
roke sync
```

Batch-add from JSON or JSONL on stdin:

```bash
echo '[{"title":"Task A","priority":"high"},{"title":"Task B","tags":["ops"]}]' | roke add --stdin --json
```

### MCP

Run `roke mcp` to expose the board over stdio:

```json
{
  "mcpServers": {
    "roke": {
      "command": "roke",
      "args": ["mcp"]
    }
  }
}
```

Pass `--file <path>` to target a specific board, or `--read-only` to disable writes.

## Keybindings

Press `?` in the TUI for the full list. Mouse clicks, scrolling, and drag-and-drop also work.

| Key | Action |
|---|---|
| `j` / `k`, `h` / `l` | Move selection / switch column or status filter |
| `gg` / `G` | First / last task |
| `Tab` / `1` / `2` | Switch between Todo List and Kanban |
| `a` / `Q` | New task / quick-add (`title #tag !high @due ~repeat`) |
| `e` / `Enter` | Edit task |
| `v` / `n` | Preview task (toggle checklists) / edit in `$EDITOR` |
| `Space` | Toggle done or cycle status |
| `H` / `L`, `J` / `K` | Move across columns / reorder |
| `s` / `p` / `O` | Cycle status / priority / sort order |
| `t` / `T` | Tag filter picker / edit tags |
| `D` / `@` | Edit due date / due-today and overdue filter |
| `m` / `M` | Mark task(s) for batch actions |
| `d` / `A` / `V` | Delete / archive Done / browse archive |
| `y` / `Y` / `gx` | Yank title / yank Markdown / open URL |
| `u` / `Ctrl-R` | Undo / redo |
| `/` / `Esc` | Search (`p:high due:overdue #tag -done`) / clear |
| `b` / `S` | Switch board scope / sync |
| `?` / `q` | Help / quit |

## Configuration

Optional. Put overrides in `~/.config/roke/config.toml` (`roke --print-config` lists every key):

```toml
editor = "nvim"
default_view = "todos"     # todos | kanban
default_filter = "all"     # all | todo | in-progress | done
default_sort = "manual"    # manual | priority | due | updated
merge_global = false

import = [
  "themes/catppuccin.toml",
  { path = "local.toml", optional = true },
]

[theme]
preset = "catppuccin"      # default | catppuccin | tokyo-night | gruvbox | nord | minimal
accent = "blue"            # ANSI name, 0-255, or #rrggbb

[sync]
auto_sync_on_start = true
auto_sync_on_save = false

[[sync.peers]]
name = "server"
kind = "ssh"               # default; uses ssh -o BatchMode=yes
host = "server"            # user@host or ~/.ssh/config alias

[[sync.peers]]
name = "phone"
kind = "caldav"
url = "https://caldav.tasks.org/"
username = "user"
password_env = "ROKE_CALDAV_PASSWORD" # or password_cmd = "pass show caldav"
```

Config files support `import` at top level or inside `[theme]` / `[sync]`, with deep merging and live reload.

### Sync backends

| `kind` | Backend | Notes |
|---|---|---|
| `ssh` | Remote host over SSH (default) | Uses `ssh -o BatchMode=yes` and `~/.ssh/config` |
| `caldav` | CalDAV `VTODO` (Tasks.org, Radicale, Nextcloud, etc.) | Auto-discovers list URL; preserves phone-only VTODO fields |
| `webdav` | Single remote `todos.jsonl` | `ETag` compare-and-swap |
| `file` | Local or Syncthing-synced `todos.jsonl` | Auto-merges `*.sync-conflict-*.jsonl` |
| `ms-todo` | Microsoft To Do (Graph API) | Authenticate once with `roke auth <peer>` |
| `google-tasks` | Google Tasks API v1 | Authenticate once with `roke auth <peer>` |

Sync state and OAuth tokens are stored in `$XDG_STATE_HOME/roke`.

### Project-local boards

Add `.roke.jsonl` or `.roke.toml` to a directory to scope `roke` to that project. A repo can commit just `.roke.toml` pointing at a shared sync peer without committing `.roke.jsonl`; local cache and sync state stay in `$XDG_STATE_HOME/roke`. Project configs inherit your personal `[theme]` and `editor` but cannot override `editor` or run shell commands.

## Storage

Tasks are stored as one JSON object per line in `~/.local/share/roke/todos.jsonl`:

```json
{"id":1,"uid":"macbook-1764143800000-123-1","title":"Ship release","status":"Todo","priority":"High","tags":["work"],"updated_at":1764143800000,"origin":"macbook"}
```

Minimal lines like `{"title":"Buy milk"}` can be appended directly and are normalized on load.

## Name

Named after Roke in Ursula K. Le Guin's *Earthsea* ([map](https://www.ursulakleguin.com/maps-and-drawings), Ursula K. Le Guin Foundation, [CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/)).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
