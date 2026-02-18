# contextd - Shell integration for zsh
# Add this to your ~/.zshrc

# Auto-load context when entering directories
contextd_autoload() {
    if [[ -f ".context/claude.md" ]]; then
        export CLAUDE_CONTEXT_FILE="$(pwd)/.context/claude.md"
        # Optional: Show notification
        # echo "📝 Context loaded: $(basename $(pwd))"
    else
        unset CLAUDE_CONTEXT_FILE
    fi
}

# Hook into directory changes
autoload -Uz add-zsh-hook
add-zsh-hook chpwd contextd_autoload

# Also run on shell startup
contextd_autoload

# Aliases
alias cx='contextd'
alias cxi='contextd init'
alias cxs='contextd show'
alias cxe='contextd edit'
