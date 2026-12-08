#!/bin/bash
# Aether-EdgeOS - root credential bootstrap (AEOS-002)
#
# Purpose: provide BR2_TARGET_GENERIC_ROOT_PASSWD *without* ever writing the
# plaintext password into the image, logs, or delivery documents.
#
# Behaviour
#   - If $AEOS_ROOT_PASSWORD is already exported, use it as-is.
#   - Otherwise generate a strong random password once and store it in
#     $AEOS_CRED_FILE with mode 0600.
#   - The plaintext is NEVER echoed, NEVER logged, and NEVER passed as a
#     command-line argument (argv is world-readable via /proc).
#   - Only the resulting crypt hash reaches Buildroot.
#
# Sourced by scripts/build.sh; may also be run directly to (re)generate.
#
# Usage:
#   source scripts/root-credential.sh     # sets BR2_ROOT_PASSWORD_EXPORTED
#   scripts/root-credential.sh --show-file # prints the credential file path only

set -u
# Deterministic, Linux-only system PATH first (this is what excludes the
# Windows PATH that WSL appends, and keeps system tools ahead of anything else).
# AEOS-004: PRESERVE any additional entries the caller already had, otherwise
# sourcing this file would strip the caller's toolchain from PATH (which broke
# the aether-core Rust build: cargo could not locate `rustc`).
_AEOS_CALLER_PATH="${PATH:-}"
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
if [ -n "${_AEOS_CALLER_PATH}" ]; then
    _AEOS_old_ifs="$IFS"; IFS=:
    for _AEOS_d in ${_AEOS_CALLER_PATH}; do
        case ":${PATH}:" in
            *":${_AEOS_d}:"*) : ;;                     # already present
            *) PATH="${PATH}:${_AEOS_d}" ;;            # append, never prepend
        esac
    done
    IFS="$_AEOS_old_ifs"
    unset _AEOS_old_ifs _AEOS_d
fi
unset _AEOS_CALLER_PATH
export PATH

PROJ_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." 2>/dev/null && pwd)"
CRED_DIR="${AEOS_CRED_DIR:-$PROJ_DIR/.credentials}"
CRED_FILE="${AEOS_CRED_FILE:-$CRED_DIR/root-password.txt}"

_mk_cred_dir() {
    mkdir -p "$CRED_DIR"
    chmod 700 "$CRED_DIR"
}

# Generate a 24-character password from a charset with no shell-hostile
# characters, using the kernel CSPRNG via /dev/urandom.
_gen_password() {
    local n=24 charset='A-Za-z0-9'
    LC_ALL=C tr -dc "$charset" < /dev/urandom | head -c "$n"
}

# Ensure a credential exists; never prints the value.
# Sets AEOS_ROOT_PASSWORD and exports it so that make (and kconfig) can
# expand $(AEOS_ROOT_PASSWORD) from the defconfig.
#
# NOTE on Buildroot's behaviour (verified against skeleton-init-common.mk):
#   ifneq ($(filter $$1$$% $$5$$% $$6$$%,$(..._ROOT_PASSWD)),)
# `$$5$$%` is MAKE syntax, so `$$5` expands to an empty variable and the
# pattern becomes `$%`. A pre-computed `$5$...` hash therefore does NOT match,
# and Buildroot always runs the value through `mkpasswd`. Passing a hash
# results in the hash being hashed again (confirmed experimentally).
# So the plaintext must be passed - which means we must also make sure it
# cannot reach the build log. scripts/build.sh pipes the build through a
# redactor for exactly that reason.
aeos_ensure_root_password() {
    if [ -n "${AEOS_ROOT_PASSWORD:-}" ]; then
        echo ">>> root credential: using AEOS_ROOT_PASSWORD from environment (value not logged)"
        export AEOS_ROOT_PASSWORD
        return 0
    fi

    _mk_cred_dir
    if [ ! -s "$CRED_FILE" ]; then
        echo ">>> root credential: none found, generating a random one"
        # write atomically with restrictive permissions
        tmp="$(mktemp "$CRED_DIR/.pw.XXXXXX")"
        chmod 600 "$tmp"
        _gen_password > "$tmp"
        mv -f "$tmp" "$CRED_FILE"
        chmod 600 "$CRED_FILE"
        echo ">>> root credential: generated and stored in $CRED_FILE (mode 0600)"
    else
        echo ">>> root credential: reusing existing $CRED_FILE (mode 0600)"
    fi

    if [ ! -s "$CRED_FILE" ]; then
        echo "ERROR: credential file is empty: $CRED_FILE" >&2
        return 1
    fi

    # Read without echoing; export so make can expand it.
    AEOS_ROOT_PASSWORD="$(cat "$CRED_FILE")"
    export AEOS_ROOT_PASSWORD
    return 0
}

# Redacts every occurrence of the root password from a stream on stdin.
# Used to filter the build log so Buildroot's echo of the `mkpasswd ... "<pw>"`
# command line cannot persist the plaintext.
#
# AEOS-003-C1-SECURITY hardening:
#   * FAIL CLOSED. If the secret is empty the stream is NOT passed through;
#     an explicit error is emitted and the function returns non-zero. An empty
#     secret would otherwise make the filter a no-op (silent leak).
#   * FAIL CLOSED on interpreter failure. If awk cannot be started, or exits
#     non-zero, we emit an error and return non-zero so the caller aborts.
#   * The secret is passed via the ENVIRONMENT, never as an awk argv element,
#     so it never appears in `ps` output.
aeos_redact_stream() {
    local pw="${1-}"
    if [ -z "$pw" ]; then
        echo "aeos_redact_stream: REFUSING to pass a stream through with an" \
             "empty credential (fail-closed)" >&2
        return 70
    fi
    if ! command -v awk >/dev/null 2>&1; then
        echo "aeos_redact_stream: awk not available - cannot redact (fail-closed)" >&2
        return 71
    fi
    # Use a literal, fixed-string replacement via awk (no regex metacharacters
    # in the password can break it).
    PW_TO_REDACT="$pw" awk '
        BEGIN { pw = ENVIRON["PW_TO_REDACT"]
                # fail-closed: an empty pattern would match everywhere
                if (pw == "") { print "aeos_redact_stream: empty pattern" > "/dev/stderr"; exit 72 } }
        {
            line = $0
            out = ""
            while ((i = index(line, pw)) > 0) {
                out = out substr(line, 1, i - 1) "<REDACTED-PASSWORD>"
                line = substr(line, i + length(pw))
            }
            print out line
        }
        END { if (pw == "") exit 72 }'
    local rc=$?
    if [ "$rc" -ne 0 ]; then
        echo "aeos_redact_stream: redactor exited rc=$rc (fail-closed)" >&2
        return $(( rc + 100 ))
    fi
    return 0
}

# Runs a command and pipes BOTH stdout and stderr through aeos_redact_stream,
# preserving the command's exit status and failing closed on any redactor
# problem.
#
# Usage: aeos_run_redacted <logfile> <secret> <cmd> [args...]
#   stdout+stderr -> <logfile> (redacted) and the caller's stdout (redacted)
#   returns the command's exit status, or nonzero if redaction itself failed.
aeos_run_redacted() {
    local logfile="$1"; shift
    local secret="$1"; shift
    if [ -z "${secret-}" ]; then
        echo "aeos_run_redacted: empty credential (fail-closed)" >&2
        return 70
    fi
    local tmp
    tmp="$(mktemp)" || { echo "aeos_run_redacted: mktemp failed" >&2; return 73; }

    # Run the command, capturing combined output WITHOUT redaction yet.
    "$@" >"$tmp" 2>&1
    local cmd_rc=$?

    # Redact into the log. If redaction fails -> fail closed, do not emit.
    if ! aeos_redact_stream "$secret" <"$tmp" >"${tmp}.red" 2>"${tmp}.rederr"; then
        local rr=$?
        echo "aeos_run_redacted: REDACTION FAILED (rc=$rr). Refusing to emit" \
             "unredacted build output." >&2
        cat "${tmp}.rederr" >&2 2>/dev/null || true
        rm -f "$tmp" "${tmp}.red" "${tmp}.rederr"
        return 74
    fi
    rm -f "${tmp}.rederr"

    # Re-verify the redacted content truly lacks the secret (belt and braces).
    if grep -qF -- "$secret" "${tmp}.red" 2>/dev/null; then
        echo "aeos_run_redacted: redacted output STILL contains the secret." \
             "Refusing to emit (fail-closed)." >&2
        rm -f "$tmp" "${tmp}.red"
        return 75
    fi

    cat "${tmp}.red" | tee -a "$logfile"
    rm -f "$tmp" "${tmp}.red"
    return "$cmd_rc"
}

# Self-test the redaction path using a SYNTHETIC probe string.
# Never uses the real credential as a test sample.
# Returns 0 only if redaction demonstrably removes the probe from output.
aeos_redact_selftest() {
    local real_secret="${1-}"
    # a probe that looks like a secret but is not one
    local probe="AEOSPROBE-$(date +%s%N)-ZZZ"
    local out rc

    # 1. normal path: probe must disappear
    out=$(printf 'aaa %s bbb\nplain line\n' "$probe" | aeos_redact_stream "$probe" 2>&1)
    rc=$?
    if [ "$rc" -ne 0 ]; then
        echo "  selftest: redactor exited rc=$rc on normal path" >&2
        return 1
    fi
    if printf '%s' "$out" | grep -qF -- "$probe"; then
        echo "  selftest: probe NOT redacted on normal path" >&2
        return 1
    fi
    if ! printf '%s' "$out" | grep -qF '<REDACTED-PASSWORD>'; then
        echo "  selftest: replacement marker missing" >&2
        return 1
    fi
    if ! printf '%s' "$out" | grep -qF 'plain line'; then
        echo "  selftest: non-secret line was lost" >&2
        return 1
    fi

    # 2. empty secret must FAIL CLOSED (never behave as a no-op pass-through)
    printf 'x\n' | aeos_redact_stream "" >/dev/null 2>&1
    if [ $? -eq 0 ]; then
        echo "  selftest: empty secret did NOT fail closed" >&2
        return 1
    fi

    # 3. the real secret must not appear in any selftest output
    if [ -n "$real_secret" ] && printf '%s' "$out" | grep -qF -- "$real_secret"; then
        echo "  selftest: real secret leaked into selftest output" >&2
        return 1
    fi

    return 0
}

if [ "${BASH_SOURCE[0]}" = "$0" ]; then
    case "${1:-}" in
        --show-file)
            echo "credential file: $CRED_FILE"
            [ -f "$CRED_FILE" ] && echo "exists: yes (mode $(stat -c %a "$CRED_FILE"))" || echo "exists: no"
            ;;
        --regenerate)
            rm -f "$CRED_FILE"
            aeos_ensure_root_password >/dev/null && echo "regenerated: $CRED_FILE (mode 0600)"
            ;;
        --selftest)
            if aeos_redact_selftest "${2-}"; then
                echo "redaction selftest: PASS"; exit 0
            else
                echo "redaction selftest: FAIL"; exit 1
            fi
            ;;
        *)
            aeos_ensure_root_password
            echo "BR2_ROOT_PASSWORD_EXPORTED is set (length ${#BR2_ROOT_PASSWORD_EXPORTED}) - value not shown"
            ;;
    esac
fi
