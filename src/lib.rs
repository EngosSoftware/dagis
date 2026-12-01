use std::collections::HashMap;

/// Vertex identifier.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct VertexId(usize);

/// Vertex.
#[derive(Debug, Default, Copy, Clone)]
struct Vertex {
    /// Number of incoming edges.
    in_degree: usize,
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
                .and_modify(|vertex| vertex.in_degree += 1);
            self.edges.push(Edge { start, end });
        }
    }

    #[must_use]
    pub fn acyclic(self) -> bool {
        let mut zero: HashMap<VertexId, Vertex>;
        let mut non_zero: HashMap<VertexId, Vertex>;
        (zero, non_zero) = self
            .vertices
            .into_iter()
            .partition(|(_, vertex)| vertex.in_degree == 0);
        while !zero.is_empty() {
            for a in zero.keys() {
                for e in &self.edges {
                    if e.start == *a {
                        non_zero
                            .entry(e.end)
                            .and_modify(|vertex| vertex.in_degree -= 1);
                    }
                }
            }
            (zero, non_zero) = non_zero
                .into_iter()
                .partition(|(_, vertex)| vertex.in_degree == 0);
        }
        non_zero.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
