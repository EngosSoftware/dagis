use std::collections::BTreeMap;

/// Vertex identifier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexId(usize);

/// Vertex.
#[derive(Debug, Default, Copy, Clone)]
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
    last_id: usize,
    /// Collection of vertices.
    vertices: BTreeMap<VertexId, Vertex>,
    /// Collection of edges.
    edges: Vec<Edge>,
}

impl Graph {
    /// Creates a vertex.
    pub fn add_vertex(&mut self) -> VertexId {
        self.last_id = self.last_id.saturating_add(1);
        let id = VertexId(self.last_id);
        self.vertices.insert(id, Vertex::default());
        id
    }

    /// Creates an edge between vertices.
    pub fn add_edge(&mut self, start: VertexId, end: VertexId) {
        if self.vertices.contains_key(&start) && self.vertices.contains_key(&end) {
            self.vertices
                .entry(end)
                .and_modify(|vertex| vertex.incoming += 1);
            self.edges.push(Edge {
                source_id: start,
                sink_id: end,
            });
        }
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn acyclic(self) -> bool {
        self.process().1.is_empty()
    }

    /// Returns topologically sorted vertices.
    #[must_use]
    pub fn sort(self) -> Vec<VertexId> {
        self.process().0
    }

    fn process(self) -> (Vec<VertexId>, BTreeMap<VertexId, Vertex>) {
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
