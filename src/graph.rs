use std::collections::HashMap;

/// Vertex identifier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexId(usize);

/// Vertex.
#[derive(Debug, Copy, Clone)]
struct Vertex {
    /// Number of incoming edges.
    incoming: usize,
}

/// Edge.
#[derive(Debug, Copy, Clone)]
struct Edge {
    /// Identifier of the starting vertex (source).
    source_id: VertexId,
    /// Identifier of the ending vertex (sink).
    sink_id: VertexId,
}

/// Graph.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    /// Last used vertex identifier.
    last_vertex_id: usize,
    /// Collection of vertices.
    vertices: HashMap<VertexId, Vertex>,
    /// Collection of edges.
    edges: Vec<Edge>,
}

impl Graph {
    /// Creates a vertex.
    pub fn vertex(&mut self) -> VertexId {
        self.last_vertex_id = self.last_vertex_id.saturating_add(1);
        let id = VertexId(self.last_vertex_id);
        self.vertices.insert(id, Vertex { incoming: 0 });
        id
    }

    /// Creates a directed edge between vertices.
    pub fn edge(&mut self, source: VertexId, sink: VertexId) {
        if self.vertices.contains_key(&source) && self.vertices.contains_key(&sink) {
            self.vertices
                .entry(sink)
                .and_modify(|vertex| vertex.incoming += 1);
            self.edges.push(Edge {
                source_id: source,
                sink_id: sink,
            });
        }
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn acyclic(self) -> bool {
        let (_, remaining) = self.search();
        remaining.is_empty()
    }

    /// Returns all cycles when a graph is not acyclic.
    #[must_use]
    pub fn cycles(self) -> Vec<VertexId> {
        let (_, remaining) = self.search();
        remaining.keys().copied().collect()
    }

    /// Returns topologically sorted vertices.
    #[must_use]
    pub fn sort(self) -> Vec<VertexId> {
        let (sorted, remaining) = self.search();
        if remaining.is_empty() { sorted } else { vec![] }
    }

    /// Searches for cycles using Kahn's algorithm.
    fn search(self) -> (Vec<VertexId>, HashMap<VertexId, Vertex>) {
        let mut sorted = vec![];
        let mut starting;
        let mut remaining = self.vertices;
        loop {
            (starting, remaining) = remaining.into_iter().partition(|(_, v)| v.incoming == 0);
            if starting.is_empty() {
                break;
            }
            for start_id in starting.keys() {
                for edge in self.edges.iter().filter(|e| e.source_id == *start_id) {
                    remaining
                        .entry(edge.sink_id)
                        .and_modify(|v| v.incoming -= 1);
                }
                sorted.push(*start_id);
            }
        }
        (sorted, remaining)
    }
}
