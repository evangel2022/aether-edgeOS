################################################################################
#
# foonathan-memory (eProsima fork, tag vendor-1.4.1)
#
# Required by Fast DDS 3.6.3:   find_package(foonathan_memory REQUIRED)
#
# Provenance (FACT, verified during C2-1):
#   The ROS vendor package foonathan_memory_vendor
#   (github.com/eProsima/foonathan_memory_vendor, C1-1 lock 347cb675...)
#   declares:
#       GIT_REPOSITORY https://github.com/eProsima/memory.git
#       GIT_TAG        vendor-1.4.1
#   Resolved: annotated tag object fe698dbc956f8c728f90ce95cc18e02cb24633db
#             PEELED COMMIT     1de8562aa2b8241ca3d562ddc6d1e9a5cfc07e94
#   The fork is a full foonathan/memory source tree (include/ src/ cmake/).
#
# License: Zlib  (LICENSE: "This software is provided 'as-is' ...")
#
################################################################################

FOONATHAN_MEMORY_VERSION = 1.4.1
FOONATHAN_MEMORY_SOURCE = foonathan-memory-vendor-1.4.1.tar.gz
FOONATHAN_MEMORY_SITE = https://github.com/eProsima/memory/archive
FOONATHAN_MEMORY_LICENSE = Zlib
FOONATHAN_MEMORY_LICENSE_FILES = LICENSE
FOONATHAN_MEMORY_INSTALL_STAGING = YES

# The fork's CMakeLists declares project(FOONATHAN_MEMORY) with no VERSION,
# so a plain cmake-package works once the top dir is stripped.
FOONATHAN_MEMORY_CONF_OPTS = \
	-DFOONATHAN_MEMORY_BUILD_EXAMPLES=OFF \
	-DFOONATHAN_MEMORY_BUILD_TESTS=OFF \
	-DFOONATHAN_MEMORY_BUILD_TOOLS=OFF \
	-DFOONATHAN_MEMORY_BUILD_POSIX_MALLOC=OFF \
	-DBUILD_SHARED_LIBS=ON

# Upstream tarball top directory is memory-<sha>/ ; Buildroot's generic extract
# already strips one component, so nothing extra is required.
$(eval $(cmake-package))
