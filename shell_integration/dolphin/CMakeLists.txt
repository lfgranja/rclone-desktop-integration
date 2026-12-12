cmake_minimum_required(VERSION 3.16)
project(rcloneoverlay VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(ECM 6.0 REQUIRED NO_MODULE)
list(APPEND CMAKE_MODULE_PATH ${ECM_MODULE_PATH})
include(KDEInstallDirs)
include(KDECMakeSettings)

find_package(Qt6 REQUIRED COMPONENTS Core Gui Network Widgets)
find_package(KF6 REQUIRED COMPONENTS CoreAddons KIO)

kcoreaddons_add_plugin(rcloneoverlay
    SOURCES rcloneoverlayplugin.cpp
    INSTALL_NAMESPACE "kf6/overlayicon"
)
target_link_libraries(rcloneoverlay PRIVATE Qt6::Core Qt6::Gui KF6::KIOCore)

kcoreaddons_add_plugin(rcloneaction
    SOURCES rcloneactionplugin.cpp
    INSTALL_NAMESPACE "kf6/kfileitemaction"
)
target_link_libraries(rcloneaction PRIVATE Qt6::Core Qt6::Gui Qt6::Network Qt6::Widgets KF6::KIOWidgets KF6::KIOCore)

# Diagnostic probe (T010): loads the action plugin and drives actions()
# against an in-process fake broker. Built but never installed.
add_executable(rclone-action-probe probe/action_probe.cpp)
target_link_libraries(rclone-action-probe PRIVATE Qt6::Core Qt6::Gui Qt6::Network Qt6::Widgets KF6::KIOWidgets KF6::KIOCore)

install(FILES
    icons/rclone-ok.svg
    icons/rclone-remote.svg
    icons/rclone-partial.svg
    icons/rclone-syncing.svg
    icons/rclone-error.svg
    icons/rclone-unavailable.svg
    DESTINATION ${KDE_INSTALL_ICONDIR}/hicolor/scalable/apps
)
