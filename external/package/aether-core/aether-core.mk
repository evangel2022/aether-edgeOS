################################################################################
#
# aether-core - Aether-EdgeOS Rust system core (aetherd + aether-tui)
#
# Build notes
# -----------
# * Buildroot has no Rust infrastructure package, so this recipe drives the
#   host Rust toolchain directly.
# * All crate dependencies are VENDORED in aether-core/vendor together with
#   aether-core/.cargo/config.toml, so the build is completely offline and
#   reproducible. Regenerate with:
#       cd aether-core && cargo vendor --versioned-dirs vendor
# * Linking uses Buildroot's own aarch64 toolchain so the resulting ELF
#   binaries match the target glibc exactly.
#
# The host toolchain path is taken from AETHER_CARGO_HOME (set in the
# environment by scripts/build.sh) and falls back to ~/.cargo.
#
################################################################################

AETHER_CORE_VERSION = 0.2.0
# The Rust workspace lives in the project tree (E:\OS\aether-edgeOS\aether-core),
# NOT next to the synced external tree in the build workspace. Prefer the
# explicit override from scripts/build.sh, then fall back to a sibling of the
# project's external/ directory.
AETHER_CORE_SITE = $(if $(AEOS_PROJECT_DIR),$(AEOS_PROJECT_DIR)/aether-core,$(BR2_EXTERNAL_AETHER_EDGEOS_PATH)/../aether-core)
AETHER_CORE_SITE_METHOD = local
AETHER_CORE_LICENSE = GPL-2.0-only

AETHER_CORE_TARGET = aarch64-unknown-linux-gnu

# Host Rust location. scripts/build.sh exports AETHER_CARGO_HOME=/root/.cargo.
AETHER_CORE_CARGO_HOME = $(if $(AETHER_CARGO_HOME),$(AETHER_CARGO_HOME),$(HOME)/.cargo)
AETHER_CORE_CARGO      = $(AETHER_CORE_CARGO_HOME)/bin/cargo
AETHER_CORE_RUSTUP     = $(if $(AETHER_RUSTUP_HOME),$(AETHER_RUSTUP_HOME),$(HOME)/.rustup)

# Local source: rsync rather than a tarball, and no download step.
AETHER_CORE_OVERRIDE_SRCDIR_RSYNC_EXCLUSIONS = \
	--exclude target --exclude '**/target'

# Buildroot's `local` site method copies the source once and never notices
# later edits. The Rust workspace changes far more often than other packages,
# so force a re-sync of the source tree on every build. The Cargo `target/`
# directory is preserved by the exclusions above, so incremental compilation
# still applies and this stays cheap.
define AETHER_CORE_RESYNC_SOURCE
	rm -rf $(@D)/crates $(@D)/Cargo.toml $(@D)/Cargo.lock $(@D)/.cargo
	rsync -a \
		--exclude target \
		$(AETHER_CORE_SITE)/ \
		$(@D)/
endef
AETHER_CORE_PRE_BUILD_HOOKS += AETHER_CORE_RESYNC_SOURCE

define AETHER_CORE_CHECK_TOOLCHAIN
	if [ ! -x "$(AETHER_CORE_CARGO)" ]; then \
		echo "ERROR: host cargo not found at $(AETHER_CORE_CARGO)"; \
		echo "       set AETHER_CARGO_HOME or install a Rust toolchain"; \
		exit 1; \
	fi
endef
AETHER_CORE_PRE_BUILD_HOOKS += AETHER_CORE_CHECK_TOOLCHAIN

define AETHER_CORE_BUILD_CMDS
	cd $(@D) && \
	CARGO_HOME=$(AETHER_CORE_CARGO_HOME) \
	RUSTUP_HOME=$(AETHER_CORE_RUSTUP) \
	CARGO_NET_OFFLINE=true \
	CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=$(TARGET_CC) \
	CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_AR=$(TARGET_AR) \
	$(AETHER_CORE_CARGO) build \
		--release --offline --locked \
		--target $(AETHER_CORE_TARGET) \
		--bin aetherd --bin aether-tui
endef

define AETHER_CORE_INSTALL_TARGET_CMDS
	$(INSTALL) -D -m 0755 \
		$(@D)/target/$(AETHER_CORE_TARGET)/release/aetherd \
		$(TARGET_DIR)/usr/sbin/aetherd
	$(INSTALL) -D -m 0755 \
		$(@D)/target/$(AETHER_CORE_TARGET)/release/aether-tui \
		$(TARGET_DIR)/usr/bin/aether-tui
endef

$(eval $(generic-package))
