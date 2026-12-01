# Captures the README screenshots with https://github.com/charmbracelet/vhs.
#
#   make dev-up        # the four kind clusters these screens browse
#   make screenshots   # cargo build --release, this tape, then hack/frame.sh
#
# The frames land in target/screens/; copy the ones the README uses to
# assets/screenshots/. VHS takes a Screenshot a little late, so each one is
# followed by a pause before the next key.
# Let the dev clusters run a few minutes first, so there are logs to search and
# metrics-server has samples. If a key binding changes, update the step here.

Output target/screens/session.gif

Set Shell "bash"
Set FontFamily "Menlo"
Set FontSize 18
Set LineHeight 1.15
Set Width 1800
Set Height 820
Set Padding 18
Set Theme { "name": "kscope", "black": "#0b1020", "red": "#ff5d6c", "green": "#52d68a", "yellow": "#f3c64b", "blue": "#6aa0ff", "magenta": "#d78cff", "cyan": "#3ad6e8", "white": "#c9d4e3", "brightBlack": "#5b6b82", "brightRed": "#ff8591", "brightGreen": "#7ee2a8", "brightYellow": "#f7d77e", "brightBlue": "#94bbff", "brightMagenta": "#e3adff", "brightCyan": "#7ff0fb", "brightWhite": "#f2f6fb", "background": "#0b1020", "foreground": "#c9d4e3", "cursor": "#3ad6e8", "selection": "#1b2638" }
Set TypingSpeed 40ms
Set Framerate 10

Hide
Type "export PATH=$PWD/target/release:$PATH && clear"
Enter
Sleep 500ms
Show

# 1. A fleet: both staging clusters as one list, problems sorted first.
Type "kscope -u stg -n shop"
Enter
Sleep 5s
Type "S"
Sleep 400ms
Type "g"
Sleep 2s
Screenshot target/screens/fleet.png
Sleep 3s

# 2. A deployment's replicas, on both clusters, merged into one log; search it.
Type "S"
Sleep 300ms
Type "S"
Sleep 300ms
Type "S"
Sleep 300ms
Type ":deploy"
Sleep 600ms
Enter
Sleep 2s
Type "/checkout"
Enter
Sleep 600ms
Enter
Sleep 6s
Type "/ERROR"
Enter
Sleep 1500ms
Type "k"
Sleep 200ms
Type "k"
Sleep 1s
Screenshot target/screens/logs.png
Sleep 3s

# 3. What the same replicas use, against their limits.
Type "m"
Sleep 6s
Screenshot target/screens/metrics.png
Sleep 3s

# 4. Events, and the deployment compared across the fleet.
Type "e"
Sleep 3s
Screenshot target/screens/events.png
Sleep 3s
Escape
Sleep 1s
Type "a"
Sleep 5s
Screenshot target/screens/compare.png
Sleep 3s
Escape
Sleep 1s

# 5. Every key, one overlay.
Type "?"
Sleep 1s
Screenshot target/screens/help.png
Sleep 3s
Escape
Sleep 500ms
Type "q"
Sleep 500ms
