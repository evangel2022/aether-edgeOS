################################################################################
#
# Aether-EdgeOS terminal profile
#
# Opens the Aether TUI for interactive serial logins, then returns to a shell
# when the TUI exits.
#
# Design notes (AEOS-002-E):
#  * The TUI is NOT auto-started by default: a login session must always land
#    in a usable shell first. Operators start the interface explicitly with
#    `aether` (or `aether-tui`), and the shell survives a TUI crash.
#  * Set AETHER_TUI_AUTOSTART=1 in the environment (or edit this file) to open
#    the TUI automatically after login. It is off by default because automated
#    login, scripts and recovery work need a plain shell.
#
################################################################################

TERM="${TERM:-vt100}"
export TERM
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin

if [ "${AETHER_TUI_AUTOSTART:-0}" = "1" ] && [ -x /usr/bin/aether-tui ]; then
    # Run the TUI; never let its exit status kill the session.
    /usr/bin/aether-tui || true
    printf '\nAether TUI exited. Run `aether` to restart.\n\n'
fi
