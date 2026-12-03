use crate::DiGraph;

/// Directed graph with vertices carrying a payload of any type.
#[derive(Debug, Clone)]
pub struct TypedDiGraph<T> {
    graph: DiGraph,
    payloads: Vec<T>,
}

impl<T> Default for TypedDiGraph<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> TypedDiGraph<T> {
    /// Creates an empty graph.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            payloads: vec![],
        }
    }

    /// Creates a vertex with payload.
    pub fn vertex(&mut self, payload: T) -> usize {
        let id = self.graph.add_vertex();
        self.payloads.push(payload);
        id
    }

    /// Creates a directed edge between vertices.
    pub fn edge(&mut self, source: usize, sink: usize) {
        self.graph.add_edge(source, sink);
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn acyclic(&self) -> bool {
        self.graph.is_acyclic()
    }

    /// Returns the first found cycle.
    #[must_use]
    pub fn cycle(&self) -> Vec<&T> {
        self.graph
            .find_cycle()
            .into_iter()
            .map(|i| &self.payloads[i])
            .collect()
    }

    /// Returns topologically sorted payloads of vertices.
    #[must_use]
    pub fn sort(&self) -> Vec<&T> {
        self.graph
            .topological_sort()
            .into_iter()
            .map(|i| &self.payloads[i])
            .collect()
    }
}
