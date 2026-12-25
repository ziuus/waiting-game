#!/bin/bash
# Waiting Game - Hyprland Module Installer & Controller

BIN_NAME="waiting-game"
BIN_DEST="$HOME/.local/bin"
CONF_DEST="$HOME/.config/hypr"
ICON_DEST="$HOME/.local/share/icons"
DESKTOP_DEST="$HOME/.local/share/applications"

# Default paths
BINARY_PATH="$BIN_DEST/waiting-game"
TAURI_BIN="./src-tauri/target/release/waiting-game"

is_running() {
    pgrep -x "waiting-game" >/dev/null 2>&1 || \
    pgrep -x "waiting-game-bi" >/dev/null 2>&1 || \
    pgrep -f "waiting-game" >/dev/null 2>&1
}

case "$1" in
    run)
        if is_running; then
            echo "✅ Waiting Game daemon is already running"
        else
            echo "🎮 Starting Waiting Game in background..."
            nohup "$BIN_DEST/waiting-game-bin" >/dev/null 2>&1 &
            disown
        fi
        ;;
    stop)
        pkill -9 -x "waiting-game" 2>/dev/null || true
        pkill -9 -x "waiting-game-bi" 2>/dev/null || true
        killall -9 waiting-game-bin 2>/dev/null || true
        killall -9 waiting-game 2>/dev/null || true
        echo "🛑 Waiting Game stopped."
        ;;
    status)
        if is_running; then
            echo "🟢 Waiting Game is running."
        else
            echo "🔴 Waiting Game is NOT running."
        fi
        ;;
    toggle)
        if is_running; then
            ADDR=""
            if command -v hyprctl >/dev/null 2>&1; then
                ADDR=$(hyprctl clients -j 2>/dev/null | jq -r '.[] | select(.class | test("^waiting-game.*")) | .address' 2>/dev/null | head -n1)
            fi
            if [ -n "$ADDR" ]; then
                CLIENT_INFO=$(hyprctl clients -j | jq -r ".[] | select(.address == \"$ADDR\")")
                IS_SPECIAL=$(echo "$CLIENT_INFO" | jq -r '.workspace.name' | grep -c "special:" || true)
                CUR_WS=$(hyprctl activeworkspace -j | jq -r '.name')
                
                if [ "$IS_SPECIAL" -eq 1 ]; then
                    # Hidden -> Show on Current Workspace
                    hyprctl dispatch movetoworkspace "$CUR_WS",address:"$ADDR"
                    hyprctl dispatch focuswindow address:"$ADDR"
                    echo "🔄 Summoned Waiting Game to $CUR_WS."
                else
                    # Visible -> Hide to Scratchpad
                    hyprctl dispatch movetoworkspacesilent special:waiting,address:"$ADDR"
                    echo "🌑 Sent Waiting Game to Scratchpad."
                fi
            else
                touch "${TMPDIR:-/tmp}/waiting-game-toggle"
                echo "🔄 Triggered native toggle signal."
            fi
        else
            echo "🔴 Waiting Game is NOT running."
        fi
        ;;
    pin)
        if is_running; then
            ADDR=""
            if command -v hyprctl >/dev/null 2>&1; then
                ADDR=$(hyprctl clients -j 2>/dev/null | jq -r '.[] | select(.class | test("^waiting-game.*")) | .address' 2>/dev/null | head -n1)
            fi
            if [ -n "$ADDR" ]; then
                CLIENT_INFO=$(hyprctl clients -j | jq -r ".[] | select(.address == \"$ADDR\")")
                IS_SPECIAL=$(echo "$CLIENT_INFO" | jq -r '.workspace.name' | grep -c "special:" || true)
                IS_PINNED=$(echo "$CLIENT_INFO" | jq -r '.pinned')
                CUR_WS=$(hyprctl activeworkspace -j | jq -r '.name')
                
                if [ "$IS_SPECIAL" -eq 1 ]; then
                    # Hidden -> Sticky (Teleport + Pin)
                    hyprctl dispatch movetoworkspace "$CUR_WS",address:"$ADDR"
                    hyprctl dispatch focuswindow address:"$ADDR"
                    sleep 0.1
                    hyprctl dispatch pin address:"$ADDR"
                    echo "📌 Sticky Mode ON (Teleported & Pinned)."
                elif [ "$IS_PINNED" = "true" ]; then
                    # Sticky -> Local (Unpin)
                    hyprctl dispatch pin address:"$ADDR"
                    echo "📍 Local Mode ON (Fixed to $CUR_WS)."
                else
                    # Local -> Hidden (Teleport to Scratchpad)
                    hyprctl dispatch movetoworkspacesilent special:waiting,address:"$ADDR"
                    echo "🌑 Hidden Mode ON (Returned to Scratchpad)."
                fi
            else
                touch "${TMPDIR:-/tmp}/waiting-game-pin"
                echo "📌 Triggered native pin signal."
            fi
        else
            echo "🔴 Waiting Game is NOT running."
        fi
        ;;
    reload)
        if is_running; then
            touch "${TMPDIR:-/tmp}/waiting-game-reload"
            echo "🔄 Triggered configuration reload."
        else
            echo "🔴 Waiting Game is NOT running."
        fi
        ;;
    -y|--yes|--default)
        echo "⚙️ Waiting Game - Initial Configuration"
        # Resolve the checkout before changing directory. A failed build or
        # missing artifact must never stop a running copy or modify configs.
        SCRIPT_PATH=$(realpath -- "${BASH_SOURCE[0]}") || exit 1
        cd -- "$(dirname -- "$SCRIPT_PATH")" || exit 1
        if ! pnpm tauri build --no-bundle; then
            echo "Waiting Game build failed; installation was not changed." >&2
            exit 1
        fi
        if [ ! -f "$TAURI_BIN" ] || [ ! -x "$TAURI_BIN" ]; then
            echo "Waiting Game build did not produce an executable: $TAURI_BIN" >&2
            exit 1
        fi
        if [ ! -f ./src-tauri/icons/icon.png ]; then
            echo "Waiting Game source icon is missing; installation was not changed." >&2
            exit 1
        fi
        if command -v hyprctl >/dev/null 2>&1 && [ ! -f ./waiting-game.conf ]; then
            echo "Waiting Game Hyprland configuration is missing; installation was not changed." >&2
            exit 1
        fi
        # Copy and verify the artifact before touching the installed copy.
        # The temporary stage also catches missing/unreadable source assets.
        set -e
        STAGE=$(mktemp -d "${TMPDIR:-/tmp}/waiting-game-install.XXXXXX")
        trap 'rm -rf -- "$STAGE"' EXIT
        cp -p -- "$TAURI_BIN" "$STAGE/waiting-game-bin"
        if [ ! -x "$STAGE/waiting-game-bin" ] || ! cmp -s -- "$TAURI_BIN" "$STAGE/waiting-game-bin"; then
            echo "Waiting Game artifact staging failed; installation was not changed." >&2
            exit 1
        fi
        cp -- ./src-tauri/icons/icon.png "$STAGE/waiting-game.png"
        if command -v hyprctl >/dev/null 2>&1; then
            sed "s|__BIN_PATH__|$BIN_DEST/waiting-game|g" ./waiting-game.conf > "$STAGE/waiting-game.conf"
        fi
        mkdir -p "$BIN_DEST"
        pkill -9 -x "waiting-game" 2>/dev/null || true
        pkill -9 -x "waiting-game-bi" 2>/dev/null || true
        killall -9 waiting-game-bin 2>/dev/null || true
        killall -9 waiting-game 2>/dev/null || true
        sleep 1
        cp -p -- "$STAGE/waiting-game-bin" "$BIN_DEST/waiting-game-bin"
        printf '#!/bin/bash\nexec %q "$@"\n' "$SCRIPT_PATH" > "$BIN_DEST/waiting-game"
        chmod +x "$BIN_DEST/waiting-game"
        mkdir -p "$ICON_DEST"
        cp -- "$STAGE/waiting-game.png" "$ICON_DEST/waiting-game.png"
        mkdir -p "$DESKTOP_DEST"
        cat << EOF > "$DESKTOP_DEST/waiting-game.desktop"
[Desktop Entry]
Name=Waiting Game
Comment=Dino game overlay
Exec=$BIN_DEST/waiting-game run
Icon=waiting-game
Terminal=false
Type=Application
Categories=Game;Utility;
EOF
        if command -v hyprctl >/dev/null 2>&1; then
            echo "💙 Hyprland detected! Applying native integration..."
            mkdir -p "$CONF_DEST"
            # Preserve user-edited module configurations and other lines.
            if [ ! -e "$CONF_DEST/waiting-game.conf" ] && [ ! -L "$CONF_DEST/waiting-game.conf" ]; then
                cp -- "$STAGE/waiting-game.conf" "$CONF_DEST/waiting-game.conf"
            fi
            SOURCE_LINE="source = $CONF_DEST/waiting-game.conf"
            HAS_SOURCE=false
            for conf in "$CONF_DEST/hyprland.conf" "$CONF_DEST/userprefs.conf"; do
                if [ -f "$conf" ] && { grep -Fxq -- "$SOURCE_LINE" "$conf" ||
                        grep -Fxq -- 'source = ~/.config/hypr/waiting-game.conf' "$conf"; }; then
                    HAS_SOURCE=true
                fi
            done
            if [ "$HAS_SOURCE" = false ]; then
                if [ -f "$CONF_DEST/userprefs.conf" ]; then
                    printf '\n%s\n' "$SOURCE_LINE" >> "$CONF_DEST/userprefs.conf"
                else
                    printf '\n%s\n' "$SOURCE_LINE" >> "$CONF_DEST/hyprland.conf"
                fi
            fi
        fi
        echo "🚀 Installation Complete!"
        "$BIN_DEST/waiting-game" run >/dev/null 2>&1 &
        ;;
    *)
        echo "Usage: waiting-game {run|stop|status|toggle|pin|reload}"
        exit 1
        ;;
esac
