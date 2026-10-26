//! # Joaju Sequence
//!
//! A fast, deterministic sequence diagram generator for Typst and SVG output.

pub mod parser;
pub mod render;

pub use parser::parse_sequence_diagram;
pub use render::{render_sequence_svg, render_sequence_typst};
