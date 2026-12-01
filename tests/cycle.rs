use dagis::{Graph, VertexId};

const EMPTY: Vec<VertexId> = vec![];

#[test]
fn _0001() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    g.edge(v1, v2);
    assert_eq!(EMPTY, g.cycle());
}

#[test]
fn _0002() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    g.edge(v1, v1);
    assert_eq!(vec![v1], g.cycle());
}

#[test]
fn _0003() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v1);
    assert_eq!(vec![v2, v1], g.cycle());
}

#[test]
fn _0004() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    let v4 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v1);
    g.edge(v3, v4);
    g.edge(v4, v3);
    g.edge(v2, v3);
    assert_eq!(vec![v2, v1], g.cycle());
}

#[test]
fn _0005() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    let v4 = g.vertex();
    let v5 = g.vertex();
    let v6 = g.vertex();
    g.edge(v2, v1);
    g.edge(v3, v2);
    g.edge(v2, v4);
    g.edge(v4, v3);
    g.edge(v5, v1);
    g.edge(v1, v6);
    g.edge(v6, v5);
    assert_eq!(vec![v4, v3, v2], g.cycle());
}

#[test]
fn _0006() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    let v4 = g.vertex();
    g.edge(v2, v1);
    g.edge(v3, v2);
    g.edge(v2, v4);
    g.edge(v4, v3);
    assert_eq!(vec![v4, v3, v2], g.cycle());
}
