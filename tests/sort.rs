use dagis::DiGraph;

const EMPTY: Vec<usize> = vec![];

#[test]
fn _0001() {
    let g = DiGraph::default();
    assert_eq!(EMPTY, g.topological_sort());
}

#[test]
fn _0002() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    assert_eq!(vec![v1], g.topological_sort());
}

#[test]
fn _0003() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    let vertices = g.topological_sort();
    assert!(vertices.contains(&v1));
    assert!(vertices.contains(&v2));
    assert!(vertices.contains(&v3));
}

#[test]
fn _0004() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    g.add_edge(v1, v1);
    assert_eq!(EMPTY, g.topological_sort());
}

#[test]
fn _0005() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    g.add_edge(v1, v2);
    assert_eq!(vec![v1, v2], g.topological_sort());
}

#[test]
fn _0006() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v1);
    assert_eq!(EMPTY, g.topological_sort());
}

#[test]
fn _0007() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    let v4 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v1);
    g.add_edge(v3, v4);
    assert_eq!(EMPTY, g.topological_sort());
}

#[test]
fn _0008() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v1, v3);
    let vertices = g.topological_sort();
    assert_eq!(v1, vertices[0]);
    assert!(vertices.contains(&v2));
    assert!(vertices.contains(&v3));
}

#[test]
fn _0009() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v1, v3);
    assert_eq!(vec![v1, v2, v3], g.topological_sort());
}

#[test]
fn _0010() {
    let mut g = DiGraph::default();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    let v4 = g.add_vertex();
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v3, v1);
    g.add_edge(v3, v4);
    assert_eq!(EMPTY, g.topological_sort());
}
