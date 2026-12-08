# Aether-EdgeOS Robotics Edition - ROS 2 Lyrical environment
export ROS_DISTRO=lyrical
export ROS_VERSION=2
export ROS_PYTHON_VERSION=3
export AMENT_PREFIX_PATH=/opt/ros/lyrical
export CMAKE_PREFIX_PATH=/opt/ros/lyrical:${CMAKE_PREFIX_PATH}
export LD_LIBRARY_PATH=/opt/ros/lyrical/lib:${LD_LIBRARY_PATH}
export PATH=/opt/ros/lyrical/bin:${PATH}
# Default RMW: Fast DDS (rmw_fastrtps_cpp); Cyclone DDS not installed
export RMW_IMPLEMENTATION=rmw_fastrtps_cpp
export ROS_DOMAIN_ID=${ROS_DOMAIN_ID:-0}
