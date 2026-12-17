#![feature(const_cmp)]
#![feature(const_index)]
#![feature(const_trait_impl)]

// For proc macros to work
extern crate self as librtdbg;

use std::sync::atomic::AtomicU64;

pub mod agent;
pub mod api;
pub mod arch;
pub mod bits;
pub mod comms;
pub mod either;
pub mod error;
#[cfg(feature = "include_runtime")]
pub mod extract;
pub mod hook;
pub mod memory;
pub mod os;
pub mod parameter;
pub mod register;
pub mod rhai_utils;
pub mod script;
pub mod utils;

pub static ID_GEN: AtomicU64 = AtomicU64::new(0);
