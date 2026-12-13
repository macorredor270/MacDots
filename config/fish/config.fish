# MacDots · fish con el mismo prompt, alias y variables que zsh y bash.
if status is-interactive
    set -g fish_greeting
    fish_add_path -g "$HOME/.local/bin"
    set -gx TERMINAL kitty
    set -gx EDITOR nano

    set -l lista "$HOME/.config/macdots/alias.list"
    if test -r $lista
        for linea in (string match -rv '^\s*(#|$)' <$lista)
            set -l par (string split -m1 = -- $linea)
            alias $par[1] $par[2]
        end
    end

    command -q starship; and starship init fish | source
    command -q zoxide; and zoxide init fish --cmd z | source
end
