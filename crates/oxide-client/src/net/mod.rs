//! Multiplayer: protocol 14 packets, the server session, the server list and saved logins.

#[cfg(target_os = "android")]
pub(crate) mod android_http;
pub mod auto_login;
#[cfg(not(target_arch = "wasm32"))]
pub mod hydra;
pub mod network;
pub mod protocol;
pub mod server_directory;
pub mod servers;
pub mod wire;
