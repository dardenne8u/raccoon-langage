#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::cast_possible_truncation)]
#![allow(clippy::similar_names)]
#![allow(clippy::must_use_candidate)]

pub mod file_header;
pub mod section_header;
pub mod symbol;
pub mod utils;
pub mod write;
pub mod writer;

#[cfg(test)]
mod test;
