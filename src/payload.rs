use crate::{Graph, VertexId};
use std::collections::HashMap;

/// Graph with vertices having a payload.
#[derive(Debug, Default, Clone)]
pub struct Payload<T> {
    graph: Graph,
    payloads: HashMap<VertexId, T>,
}

impl<T> Payload<T> {
    /// Creates a vertex with payload.
    pub fn vertex(&mut self, payload: T) -> VertexId {
        let id = self.graph.vertex();
        self.payloads.insert(id, payload);
        id
    }

    /// Creates a directed edge between vertices.
    pub fn edge(&mut self, source: VertexId, sink: VertexId) {
        self.graph.edge(source, sink);
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn acyclic(self) -> bool {
        self.graph.acyclic()
    }

    /// Returns the first found cycle.
    #[must_use]
    pub fn cycle(mut self) -> Vec<T> {
        self.graph
            .cycle()
            .iter()
            .filter_map(|id| self.payloads.remove(id))
            .collect()
    }

    /// Returns topologically sorted payloads of vertices.
    #[must_use]
    pub fn sort(mut self) -> Vec<T> {
        self.graph
            .sort()
            .iter()
            .filter_map(|id| self.payloads.remove(id))
            .collect()
    }
}
