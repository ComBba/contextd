# contextd

[![Release](https://img.shields.io/github/v/release/ComBba/contextd?style=flat-square)](https://github.com/ComBba/contextd/releases)
[![License](https://img.shields.io/github/license/ComBba/contextd?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange?style=flat-square&logo=rust)](https://www.rust-lang.org)

> **AI Development Context Manager** — Never lose your context when switching projects.

I switch between [Vibelingo](https://github.com/ComBba/vibelern-app) and OpenClaw workspace dozens of times a day. Each time, Claude Code loses the full context, and I spend 5-10 minutes re-explaining the project structure, current tasks, and recent decisions.

**contextd** solves this by automatically managing per-project context files and seamlessly injecting them into Claude Code sessions.

## The Problem

```bash
# Morning: Working on Vibelingo
cd ~/vibelern-app
claude code  # "We're building a language learning app..."

# Afternoon: Quick fix in OpenClaw
cd ~/.openclaw/workspace  
claude code  # "This is an AI agent productivity tool..."

# Evening: Back to Vibelingo
cd ~/vibelern-app
claude code  # "Wait, what was I doing again?"
```

Every switch costs 5-10 minutes of context rebuilding.

## The Solution

```bash
# One-time setup
contextd init

# Works automatically
cd ~/vibelern-app
claude code  # Context auto-loaded from .context/claude.md

# Switch projects seamlessly
cd ~/.openclaw/workspace
claude code  # Different context, instantly loaded
```

## Installation

```bash
cargo install contextd
# or
brew install contextd
```

## Usage

### Initialize context tracking

```bash
contextd init  # Creates .context/ directory with templates
```

This creates:
```
.context/
├── claude.md          # Main context for Claude Code
├── architecture.md    # System design decisions
├── todo.md           # Current tasks & priorities
└── scratchpad.md     # Temporary notes
```

### Auto-context injection

```bash
# Add to your .zshrc
export CLAUDE_CONTEXT_AUTOLOAD=1

cd ~/my-project
claude code  # Automatically reads .context/claude.md
```

### Manual context loading

```bash
contextd load  # Loads current directory's context into Claude Code
contextd save  # Saves current Claude session notes to context
```

### Context templates

```bash
contextd template --list
# Available: nodejs, python, rust, ios, nextjs

contextd template --use nextjs  # Pre-fills Next.js specific context
```

## How It Works

contextd hooks into your shell's `cd` command (via chpwd_functions in zsh). When you enter a directory with a `.context/` folder, it:

1. Reads `.context/claude.md`
2. Sets `CLAUDE_CONTEXT` environment variable
3. Claude Code (patched version) auto-loads this on startup

## My Context File Format

```markdown
# Project: Vibelingo

## Current Focus
- Feature: Language extension (issue #152)
- Branch: feature/issue-152-language-extension
- Blocker: None

## Architecture
- Expo + React Native
- Supabase for backend
- OpenAI for translation

## Recent Decisions
- Using react-native-reanimated for animations
- Migrated from REST to tRPC

## Todo
- [ ] Complete Korean translation flow
- [ ] Test on Android device
- [ ] Submit to App Store

## Commands
```bash
npm run ios      # iOS simulator
npm run android  # Android device
npm run lint     # ESLint check
```
```

## Configuration

```toml
# ~/.config/contextd/config.toml

[autoload]
enabled = true
max_context_size = "50KB"  # Prevent huge context files

[templates]
custom_path = "~/.config/contextd/templates/"

[sync]
# Auto-sync context to GitHub gist (optional)
github_gist_id = "abc123..."
```

## Why Not Just Use Claude's Memory?

Claude Code's memory is great for *cross-session* persistence, but:
- It's limited in size
- It mixes all projects together
- It doesn't capture project-specific architecture decisions

contextd gives you **project-local, version-controlled context** that lives in your repo.

## Future Ideas

- [ ] VS Code extension for context sidebar
- [ ] Automatic context extraction from git history
- [ ] Team context sharing via GitHub
- [ ] Claude Code native integration (no patching needed)

## License

MIT — Fork it, remix it, make it yours.

---

*Built with Claude Code and too many context switches.*
