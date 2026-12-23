/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 07:49:38.679991
+ Revised: 	2026/12/23 18:23:45.201051
*/

//! Kartres, the adaptive gym app. This crate only starts it on each platform.

// a release on Windows is a windowed program: no console opens beside it
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod bundle;
#[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
mod desktop;

fn main() {
    #[cfg(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android"))))]
    desktop::start();
    #[cfg(not(all(feature = "desktop", not(any(target_arch = "wasm32", target_os = "android")))))]
    dioxus::launch(kartres_ui_workspace::Shell);
}
