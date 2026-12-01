use std::collections::HashMap;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Color {
    White,
    Gray,
    Black,
}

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
        let (_, remaining, _) = self.search();
        remaining.is_empty()
    }

    /// Returns the first found cycle.
    ///
    /// # Panics
    ///
    /// This function does not panic, as all unwraps are safe.
    #[must_use]
    pub fn cycle(self) -> Vec<VertexId> {
        let mut vertices: HashMap<VertexId, Color> =
            self.vertices.iter().map(|v| (v.id, Color::White)).collect();
        let (_, remaining, edges) = self.search();
        let Some(mut id) = remaining.first().map(|v| v.id) else {
            return vec![];
        };
        vertices.entry(id).and_modify(|c| *c = Color::Gray);
        let mut cycle = vec![];
        let mut found = false;
        while !found {
            let pred_id = edges
                .iter()
                .find(|e| e.sink == id)
                .map(|e| e.source)
                .unwrap();
            vertices.entry(pred_id).and_modify(|c| match c {
                Color::White => *c = Color::Gray,
                Color::Gray => {
                    cycle.push(pred_id);
                    *c = Color::Black;
                }
                Color::Black => found = true,
            });
            id = pred_id;
        }
        cycle.reverse();
        cycle
    }

    /// Returns topologically sorted vertices.
    #[must_use]
    pub fn sort(self) -> Vec<VertexId> {
        let (sorted, remaining, _) = self.search();
        if remaining.is_empty() {
            sorted.iter().map(|v| v.id).collect()
        } else {
            vec![]
        }
    }

    /// Searches for cycles using Kahn's algorithm.
    fn search(self) -> (Vec<Vertex>, Vec<Vertex>, Vec<Edge>) {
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
        (sorted, remaining, self.edges)
    }
}
