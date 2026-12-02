#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(rustdoc::missing_crate_level_docs)]
#![doc = include_str!("../docs/lib.rs.md")]

mod di_graph;
mod typed_di_graph;

pub use di_graph::DiGraph;
pub use typed_di_graph::TypedDiGraph;
