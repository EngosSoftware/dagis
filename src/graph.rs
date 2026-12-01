/// Vertex identifier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VertexId(usize);

/// Vertex.
#[derive(Debug, Copy, Clone)]
struct Vertex {
    /// Unique identifier of the vertex.
    id: VertexId,
    /// Number of incoming edges.
    incoming: usize,
}

/// Edge.
#[derive(Debug, Copy, Clone)]
struct Edge {
    /// Identifier of the starting vertex (source).
    source: VertexId,
    /// Identifier of the ending vertex (sink).
    sink: VertexId,
}

/// Graph.
#[derive(Debug, Default, Clone)]
pub struct Graph {
    /// Last used vertex identifier.
    last_vertex_id: usize,
    /// Collection of vertices.
    vertices: Vec<Vertex>,
    /// Collection of edges.
    edges: Vec<Edge>,
}

impl Graph {
    /// Creates a vertex.
    pub fn vertex(&mut self) -> VertexId {
        self.last_vertex_id = self.last_vertex_id.saturating_add(1);
        let id = VertexId(self.last_vertex_id);
        self.vertices.push(Vertex { id, incoming: 0 });
        id
    }

    /// Creates a directed edge between vertices.
    pub fn edge(&mut self, source: VertexId, sink: VertexId) {
        if self.vertices.iter().any(|v| v.id == source)
            && let Some(v) = self.vertices.iter_mut().find(|v| v.id == sink)
        {
            v.incoming += 1;
            self.edges.push(Edge { source, sink });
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
        remaining.iter().map(|v| v.id).collect()
    }

    /// Returns topologically sorted vertices.
    #[must_use]
    pub fn sort(self) -> Vec<VertexId> {
        let (sorted, remaining) = self.search();
        if remaining.is_empty() {
            sorted.iter().map(|v| v.id).collect()
        } else {
            vec![]
        }
    }

    /// Searches for cycles using Kahn's algorithm.
    fn search(self) -> (Vec<Vertex>, Vec<Vertex>) {
        let mut sorted = vec![];
        let mut starting;
        let mut remaining = self.vertices;
        loop {
            (starting, remaining) = remaining.iter().partition(|v| v.incoming == 0);
            if starting.is_empty() {
                break;
            }
            for vertex in starting {
                for edge in self.edges.iter().filter(|e| e.source == vertex.id) {
                    for v in &mut remaining {
                        if v.id == edge.sink {
                            v.incoming -= 1;
                        }
                    }
                }
                sorted.push(vertex);
            }
        }
        (sorted, remaining)
    }
}
