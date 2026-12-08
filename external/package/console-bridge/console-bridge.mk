################################################################################
#
# console_bridge 1.0.1
#
# Required by ROS 2 class_loader:
#   find_package(console_bridge 1.0.1 QUIET)
#   -> pulled in via console_bridge_vendor -> class_loader -> pluginlib
#   -> rosidl_buffer_backend_registry -> rmw_fastrtps_cpp
#
# console_bridge is NOT a dependency of Fast DDS itself; it enters the graph
# only through the ROS plugin system.
#
# Provenance: https://github.com/ros/console_bridge tag 1.0.1 (immutable tag)
#   tarball top dir: console_bridge-1.0.1 (underscore)
# License: BSD-3-Clause
#
################################################################################

CONSOLE_BRIDGE_VERSION = 1.0.1
CONSOLE_BRIDGE_SOURCE = console_bridge-1.0.1.tar.gz
CONSOLE_BRIDGE_SITE = https://github.com/ros/console_bridge/archive/refs/tags
CONSOLE_BRIDGE_LICENSE = BSD-3-Clause
CONSOLE_BRIDGE_LICENSE_FILES = LICENSE
CONSOLE_BRIDGE_INSTALL_STAGING = YES

CONSOLE_BRIDGE_CONF_OPTS = \
	-DBUILD_SHARED_LIBS=ON \
	-Dconsole_bridge_BUILD_TESTING=OFF \
	-DCMAKE_POLICY_VERSION_MINIMUM=3.5

$(eval $(cmake-package))
