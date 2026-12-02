use dagis::DiGraph;

#[test]
fn _0001() {
    // When: graph has no vertices
    // Then: is acyclic
    let g = DiGraph::default();
    assert!(g.acyclic());
}

#[test]
fn _0002() {
    // When: graph has one vertex without edges
    // Then: is acyclic
    let mut g = DiGraph::default();
    _ = g.vertex();
    assert!(g.acyclic());
}

#[test]
fn _0003() {
    // When: graph has multiple vertices without edges,
    // Then: is acyclic
    let mut g = DiGraph::default();
    _ = g.vertex();
    _ = g.vertex();
    _ = g.vertex();
    assert!(g.acyclic());
}

#[test]
fn _0004() {
    // When: graph has one vertex and one looping edge,
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    g.edge(v1, v1);
    assert!(!g.acyclic());
}

#[test]
fn _0005() {
    // When: graph has two vertices with one connecting edge
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    g.edge(v1, v2);
    assert!(g.acyclic());
}

#[test]
fn _0006() {
    // When: graph has two vertices with two connecting edges
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v1);
    assert!(!g.acyclic());
}

#[test]
fn _0007() {
    // When: graph has three vertices with parallel edges
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    g.edge(v1, v2);
    g.edge(v1, v3);
    assert!(g.acyclic());
}

#[test]
fn _0008() {
    // When: graph has three vertices and three edges that still are not a cycle
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v1, v3);
    assert!(g.acyclic());
}

#[test]
fn _0009() {
    // When: graph has multiple vertices and multiple edges with cycle
    // Then: is not acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    let v4 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v3, v1);
    g.edge(v3, v4);
    assert!(!g.acyclic());
}

#[test]
fn _0010() {
    // When: adding edge with non-existing vertex id has no effect
    // Then: is acyclic
    let mut g1 = DiGraph::default();
    let mut g2 = DiGraph::default();
    let v1_1 = g1.vertex();
    let v2_1 = g2.vertex();
    let v2_2 = g2.vertex();
    g1.edge(v1_1, v2_2);
    g2.edge(v2_1, v2_2);
    assert!(g1.acyclic());
    assert!(g2.acyclic());
}

#[test]
fn _0011() {
    // When: Duplicated edges
    // Then: is acyclic
    let mut g = DiGraph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    g.edge(v1, v2);
    g.edge(v1, v2);
    assert!(g.acyclic());
}
