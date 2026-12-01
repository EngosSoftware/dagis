use std::collections::HashMap;

/// Vertex identifier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
    /// Identifier of starting vertex.
    start: VertexId,
    /// Identifier of ending vertex.
    end: VertexId,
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
    pub fn add_vertex(&mut self) -> VertexId {
        self.last_vertex_id = self.last_vertex_id.saturating_add(1);
        let id = VertexId(self.last_vertex_id);
        self.vertices.insert(id, Vertex::default());
        id
    }

    pub fn add_edge(&mut self, start: VertexId, end: VertexId) {
        if self.vertices.contains_key(&start) && self.vertices.contains_key(&end) {
            self.vertices
                .entry(end)
                .and_modify(|vertex| vertex.incoming += 1);
            self.edges.push(Edge { start, end });
        }
    }

    #[must_use]
    pub fn acyclic(self) -> bool {
        let mut starting;
        let mut remaining = self.vertices;
        loop {
            (starting, remaining) = remaining.into_iter().partition(|(_, v)| v.incoming == 0);
            if starting.is_empty() {
                break;
            } else {
                for a in starting.keys() {
                    for e in &self.edges {
                        if e.start == *a {
                            remaining.entry(e.end).and_modify(|v| v.incoming -= 1);
                        }
                    }
                }
            }
        }
        remaining.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn _0001_a() {
        let mut g = Graph::default();
        _ = g.add_vertex();
        assert!(g.acyclic());
    }

    #[test]
    fn _0001() {
        let mut g = Graph::default();
        let v1 = g.add_vertex();
        g.add_edge(v1, v1);
        assert!(!g.acyclic());
    }

    #[test]
    fn _0002() {
        let mut g = Graph::default();
        let v1 = g.add_vertex();
        let v2 = g.add_vertex();
        g.add_edge(v1, v2);
        assert!(g.acyclic());
    }

    #[test]
    fn _0003() {
        let mut g = Graph::default();
        let v1 = g.add_vertex();
        let v2 = g.add_vertex();
        g.add_edge(v1, v2);
        g.add_edge(v2, v1);
        assert!(!g.acyclic());
    }

    #[test]
    fn _0004() {
        let mut g = Graph::default();
        let v1 = g.add_vertex();
        let v2 = g.add_vertex();
        let v3 = g.add_vertex();
        g.add_edge(v1, v2);
        g.add_edge(v1, v3);
        assert!(g.acyclic());
    }

    #[test]
    fn _0005() {
        let mut g1 = Graph::default();
        let mut g2 = Graph::default();
        let v1_1 = g1.add_vertex();
        let v2_1 = g2.add_vertex();
        let v2_2 = g2.add_vertex();
        g1.add_edge(v1_1, v2_2);
        g2.add_edge(v2_1, v2_2);
        assert!(g1.acyclic());
        assert!(g2.acyclic());
    }
}
