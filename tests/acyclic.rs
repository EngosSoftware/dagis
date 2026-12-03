use dagis::{DiGraph, LabeledVertex};

#[test]
fn _0001() {
    // When: graph has no vertices
    // Then: is acyclic
    let g: DiGraph = DiGraph::new();
    assert!(g.is_acyclic());
}

#[test]
fn _0002() {
    // When: graph has one vertex without edges
    // Then: is acyclic
    let mut g = DiGraph::new();
    _ = g.add_vertex();
    assert!(g.is_acyclic());
}

#[test]
fn _0003() {
    // When: graph has multiple vertices without edges,
    // Then: is acyclic
    let mut g = DiGraph::default();
    _ = g.add_vertex();
    _ = g.add_vertex();
    _ = g.add_vertex();
    assert!(g.is_acyclic());
}

#[test]
fn _0004() {
    // When: graph has one vertex and one looping edge,
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    g.add_edge(v1, v1);
    assert!(!g.is_acyclic());
}

#[test]
fn _0005() {
    // When: graph has two vertices with one connecting edge
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    g.add_edge(v1, v2);
    assert!(g.is_acyclic());
}

#[test]
fn _0006() {
    // When: graph has two vertices with two connecting edges
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v1);
    assert!(!g.is_acyclic());
}

#[test]
fn _0007() {
    // When: graph has three vertices with parallel edges
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v1, v3);
    assert!(g.is_acyclic());
}

#[test]
fn _0008() {
    // When: graph has three vertices and three edges that still are not a cycle
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v1, v3);
    assert!(g.is_acyclic());
}

#[test]
fn _0009() {
    // When: graph has multiple vertices and multiple edges with cycle
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    let v4 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v3, v1);
    g.add_edge(v3, v4);
    assert!(!g.is_acyclic());
}

#[test]
fn _0010() {
    // When: adding edge with non-existing vertex identifier has no effect
    // Then: is acyclic
    let mut g1 = DiGraph::default();
    let mut g2 = DiGraph::default();
    let v1_1 = g1.add_vertex();
    let v2_1 = g2.add_vertex();
    let v2_2 = g2.add_vertex();
    assert!(!g1.add_edge(v1_1, v2_2));
    assert!(g2.add_edge(v2_1, v2_2));
    assert!(g1.is_acyclic());
    assert!(g2.is_acyclic());
}

#[test]
fn _0011() {
    // When: Duplicated edges
    // Then: is acyclic
    #[derive(Copy, Clone)]
    struct V(f64);
    let mut g = DiGraph::<V>::new();
    let v1 = g.add_vertex(V(0.3847));
    let v2 = g.add_vertex(V(1.3485));
    g.add_edge(v1, v2);
    g.add_edge(v1, v2);
    let identifiers = g.sort().unwrap();
    assert!(g.is_acyclic());
    assert_eq!(
        vec![0.3847, 1.3485],
        g.labels(&identifiers).map(|v| v.0).collect::<Vec<f64>>()
    );
}
