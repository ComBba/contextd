use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use colored::*;
use std::fs;
use std::path::{Path, PathBuf};

const CONTEXT_DIR: &str = ".context";
const MAIN_CONTEXT: &str = "claude.md";

#[derive(Parser)]
#[command(name = "contextd")]
#[command(about = "AI Development Context Manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize context tracking in current directory
    Init {
        /// Use a template (nodejs, python, rust, ios, nextjs)
        #[arg(short, long)]
        template: Option<String>,
    },
    /// Load context for current directory
    Load,
    /// Save current notes to context
    Save {
        /// Notes to save
        #[arg(short, long)]
        message: Option<String>,
    },
    /// Show current context
    Show,
    /// List available templates
    Templates,
    /// Edit context file
    Edit,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { template } => cmd_init(template)?,
        Commands::Load => cmd_load()?,
        Commands::Save { message } => cmd_save(message)?,
        Commands::Show => cmd_show()?,
        Commands::Templates => cmd_templates()?,
        Commands::Edit => cmd_edit()?,
    }

    Ok(())
}

fn cmd_init(template: Option<String>) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let context_dir = cwd.join(CONTEXT_DIR);

    if context_dir.exists() {
        println!("{} Context already initialized", "⚠️".yellow());
        return Ok(());
    }

    fs::create_dir_all(&context_dir)?;

    // Create main context file
    let main_context = context_dir.join(MAIN_CONTEXT);
    let template_content = if let Some(tmpl) = template {
        get_template(&tmpl)
    } else {
        get_default_template()
    };
    fs::write(&main_context, template_content)?;

    // Create additional context files
    fs::write(context_dir.join("architecture.md"), "# Architecture Decisions\n\n")?;
    fs::write(context_dir.join("todo.md"), "# Current Tasks\n\n- [ ] ")?;
    fs::write(context_dir.join("scratchpad.md"), "# Scratchpad\n\n")?;

    println!("{} Context initialized!", "✅".green());
    println!(
        "   {} {} created",
        "📁".blue(),
        context_dir.display()
    );
    println!(
        "   {} Edit {} to customize",
        "✏️".blue(),
        main_context.display()
    );
    println!();
    println!("   Next: Run {} to see your context", "contextd show".cyan());

    Ok(())
}

fn cmd_load() -> Result<()> {
    let context_file = find_context_file()?;
    let content = fs::read_to_string(&context_file)?;

    // Output in a format that can be sourced by shell
    println!("{}", content);

    Ok(())
}

fn cmd_save(message: Option<String>) -> Result<()> {
    let context_dir = find_context_dir()?;
    let scratchpad = context_dir.join("scratchpad.md");

    let note = message.unwrap_or_else(|| {
        eprintln!("{} Use --message or pipe content", "⚠️".yellow());
        std::process::exit(1);
    });

    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M");
    let entry = format!("\n## {}\n{}\n", timestamp, note);

    fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&scratchpad)?;

    fs::write(&scratchpad, entry)?;

    println!("{} Note saved to scratchpad", "✅".green());

    Ok(())
}

fn cmd_show() -> Result<()> {
    let context_file = find_context_file()?;
    let content = fs::read_to_string(&context_file)?;

    println!("{}", "═══ Current Context ═══".bold().cyan());
    println!();
    println!("{}", content);

    // Show additional context files
    let context_dir = context_file.parent().unwrap();
    println!("{}", "═══ Additional Files ═══".bold().cyan());

    for entry in fs::read_dir(context_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.file_name() != Some(MAIN_CONTEXT.as_ref()) {
            let metadata = entry.metadata()?;
            let size = metadata.len();
            println!(
                "   {} {} ({} bytes)",
                "📄".blue(),
                path.file_name().unwrap().to_string_lossy(),
                size
            );
        }
    }

    Ok(())
}

fn cmd_templates() -> Result<()> {
    println!("{}", "Available Templates:".bold());
    println!();
    println!("   {} nodejs    - Node.js/TypeScript projects", "📦".blue());
    println!("   {} python    - Python projects", "🐍".blue());
    println!("   {} rust      - Rust projects", "🦀".blue());
    println!("   {} ios       - iOS/Swift projects", "📱".blue());
    println!("   {} nextjs    - Next.js applications", "▲".blue());
    println!();
    println!("   Usage: {} --template nextjs", "contextd init".cyan());

    Ok(())
}

fn cmd_edit() -> Result<()> {
    let context_file = find_context_file()?;

    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());

    std::process::Command::new(&editor)
        .arg(&context_file)
        .status()
        .context("Failed to open editor")?;

    Ok(())
}

fn find_context_dir() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    let context_dir = cwd.join(CONTEXT_DIR);

    if !context_dir.exists() {
        anyhow::bail!(
            "No .context/ directory found. Run '{}' first.",
            "contextd init".cyan()
        );
    }

    Ok(context_dir)
}

fn find_context_file() -> Result<PathBuf> {
    let context_dir = find_context_dir()?;
    let main_context = context_dir.join(MAIN_CONTEXT);

    if !main_context.exists() {
        anyhow::bail!("Main context file not found: {}", main_context.display());
    }

    Ok(main_context)
}

fn get_default_template() -> String {
    r#"# Project Context

## Current Focus
- What are you working on right now?
- Any blockers or dependencies?

## Recent Changes
- What did you just implement?
- Any important decisions made?

## Architecture
- Tech stack
- Key patterns
- Important files

## Commands
```bash
# Build
# Test
# Deploy
```

## Notes
"#
    .to_string()
}

fn get_template(name: &str) -> String {
    match name {
        "nextjs" => r#"# Next.js Project

## Current Focus
- 

## Tech Stack
- Next.js 14 (App Router)
- TypeScript
- Tailwind CSS
- 

## Key Files
- `app/page.tsx` - Main page
- `app/layout.tsx` - Root layout
- `lib/` - Utilities

## Commands
```bash
npm run dev      # Development server
npm run build    # Production build
npm run lint     # ESLint
```
"#
        .to_string(),
        "nodejs" => r#"# Node.js Project

## Current Focus
- 

## Tech Stack
- Node.js
- TypeScript/JavaScript
- 

## Commands
```bash
npm install      # Install dependencies
npm run dev      # Development
npm test         # Run tests
```
"#
        .to_string(),
        _ => get_default_template(),
    }
}
