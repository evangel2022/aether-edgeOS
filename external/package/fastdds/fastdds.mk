################################################################################
#
# fastdds 3.6.3
#
# Required by ROS 2 rmw_fastrtps (9.4.11).
#
# Provenance (C1-1 authoritative lock):
#   repo    : https://github.com/eProsima/Fast-DDS
#   branch  : 3.6.x
#   release : 3.6.3-1
#   commit  : 5fffb06c38252082b6ea49cdee7be64842850c7b
#
# Dependencies (verified from CMakeLists.txt @ 3.6.x):
#   eprosima_find_package(fastcdr 2 REQUIRED)
#   eprosima_find_thirdparty(Asio asio VERSION 1.13.0)
#   eprosima_find_thirdparty(TinyXML2 tinyxml2)
#   find_package(foonathan_memory REQUIRED)
#   find_package(ThirdpartyBoost REQUIRED)   <-- bundled/optional: only gates
#                                                the SHM transport with its own
#                                                thirdparty/boost headers
#   find_package(OpenSSL)                    <-- optional (TLS), enabled if found
#   Threads (pthread) via FindThirdpartyBoost
#
# NOTE ON BOOST: Fast DDS does NOT link any Boost library. FindThirdpartyBoost
# only try_compiles the headers shipped inside thirdparty/boost to decide
# whether to enable SHM. Therefore BR2_PACKAGE_BOOST is intentionally NOT
# enabled (see docs/aeos-003-c2/C2-1-dependency-audit.md).
#
# License: Apache-2.0
#
################################################################################

FASTDDS_VERSION = 3.6.3
FASTDDS_SOURCE = fastdds-3.6.3.tar.gz
FASTDDS_SITE = https://github.com/eProsima/Fast-DDS/archive
FASTDDS_LICENSE = Apache-2.0
FASTDDS_LICENSE_FILES = LICENSE
FASTDDS_INSTALL_STAGING = YES
FASTDDS_DEPENDENCIES = fastcdr foonathan-memory asio tinyxml2

# Keep the build minimal and deterministic:
#   - no examples / tools / docs
#   - no statistics module
#   - no DDS Security (OpenSSL plugin), matches "minimum viable DDS"
#   - no TLS
FASTDDS_CONF_OPTS = \
	-DBUILD_SHARED_LIBS=ON \
	-DBUILD_TESTING=OFF \
	-DCOMPILE_EXAMPLES=OFF \
	-DINSTALL_EXAMPLES=OFF \
	-DCOMPILE_TOOLS=OFF \
	-DINSTALL_TOOLS=OFF \
	-DBUILD_DOCUMENTATION=OFF \
	-DFASTDDS_STATISTICS=OFF \
	-DSECURITY=OFF \
	-DNO_TLS=ON

$(eval $(cmake-package))
