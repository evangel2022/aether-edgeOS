################################################################################
#
# fastcdr 2.3.8
#
# Required by Fast DDS 3.6.3:  eprosima_find_package(fastcdr 2 REQUIRED)
#
# Provenance (C1-1 authoritative lock):
#   repo    : https://github.com/eProsima/Fast-CDR
#   branch  : 2.3.x
#   release : 2.3.8-1
#   commit  : 77ab4b4f46d96b3a24e63b46a4b89cd98fcfb301
#
# License: Apache-2.0
#
################################################################################

FASTCDR_VERSION = 2.3.8
FASTCDR_SOURCE = fastcdr-2.3.8.tar.gz
FASTCDR_SITE = https://github.com/eProsima/Fast-CDR/archive
FASTCDR_LICENSE = Apache-2.0
FASTCDR_LICENSE_FILES = LICENSE
FASTCDR_INSTALL_STAGING = YES

FASTCDR_CONF_OPTS = \
	-DBUILD_SHARED_LIBS=ON \
	-DBUILD_TESTING=OFF \
	-DCOMPILE_EXAMPLES=OFF

$(eval $(cmake-package))
