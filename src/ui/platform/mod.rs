//! 平台相关的窗口界面：Windows、macOS 与 Linux 各自独立实现标题栏和初始窗口尺寸。

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub(super) use windows::initial_window_size;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub(super) use macos::initial_window_size;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod linux;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub(super) use linux::initial_window_size;
