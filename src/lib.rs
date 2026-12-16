#![doc = include_str!("../README.md")]
// The response models keep constructors that take every required field.
#![allow(clippy::too_many_arguments)]
// Every call ends in network I/O, so moving a large `Err` costs nothing measurable.
#![allow(clippy::result_large_err)]

pub mod apis;
pub mod models;
