################################################################################
#
# asio - standalone header-only C++ async I/O library
#
# Required by Fast DDS 3.6.3:  eprosima_find_thirdparty(Asio asio VERSION 1.13.0)
#
# Provenance:
#   repo  : https://github.com/chriskohlhoff/asio
#   tag   : asio-1-30-2   (upstream release tag)
#   sha256: f571df5f2b071b24e095c73509ae27c90dbeaca17dfcc10614e984505b9346e6
#
# License: Boost Software License 1.0
#
################################################################################

ASIO_VERSION = 1.30.2
ASIO_SOURCE = asio-1.30.2.tar.gz
ASIO_SITE = https://github.com/chriskohlhoff/asio/archive/refs/tags
ASIO_LICENSE = BSL-1.0
ASIO_LICENSE_FILES = asio/include/asio/copyright.hpp
ASIO_INSTALL_STAGING = YES
ASIO_DEPENDENCIES =

# Upstream tarball layout after Buildroot's generic --strip-components=1:
#   ./asio/{include,src,test,...}   ./configure   ...
# So the headers we need live at $(@D)/asio/include/
define ASIO_BUILD_CMDS
	: # header-only: nothing to build
endef

define ASIO_INSTALL_STAGING_CMDS
	mkdir -p $(STAGING_DIR)/usr/include
	cp -r $(@D)/asio/include/* $(STAGING_DIR)/usr/include/
endef

define ASIO_INSTALL_TARGET_CMDS
	: # header-only: nothing to install on the target
endef

$(eval $(generic-package))
