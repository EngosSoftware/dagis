use dagis::TypedDiGraph;

#[test]
fn _0001() {
    let g = TypedDiGraph::<u8>::default();
    assert!(g.acyclic());
}

#[test]
fn _0002() {
    let g = TypedDiGraph::<u8>::default();
    assert!(g.sort().is_empty());
}

#[test]
fn _0003() {
    let mut g = TypedDiGraph::<u8>::default();
    _ = g.vertex(1);
    assert_eq!(vec![1], g.sort().into_iter().copied().collect::<Vec<u8>>());
}

#[test]
fn _0004() {
    let mut g = TypedDiGraph::<u8>::default();
    _ = g.vertex(1);
    _ = g.vertex(2);
    _ = g.vertex(3);
    let vertices: Vec<u8> = g.sort().into_iter().copied().collect();
    assert!(vertices.contains(&1));
    assert!(vertices.contains(&2));
    assert!(vertices.contains(&3));
}

#[test]
fn _0005() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    g.edge(v1, v1);
    assert!(g.sort().is_empty());
}

#[test]
fn _0006() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    g.edge(v1, v2);
    let cycle: Vec<u8> = g.sort().into_iter().copied().collect();
    assert_eq!(vec![1, 2], cycle);
}

#[test]
fn _0007() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    g.edge(v1, v2);
    g.edge(v2, v1);
    assert!(g.sort().is_empty());
}

#[test]
fn _0008() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    g.edge(v1, v2);
    g.edge(v1, v3);
    let vertices: Vec<u8> = g.sort().into_iter().copied().collect();
    assert_eq!(1, vertices[0]);
    assert!(vertices.contains(&2));
    assert!(vertices.contains(&3));
}

#[test]
fn _0009() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v1, v3);
    let cycle = g.sort().into_iter().copied().collect::<Vec<u8>>();
    assert_eq!(vec![1, 2, 3], cycle);
}

#[test]
fn _0010() {
    let mut g = TypedDiGraph::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    let v4 = g.vertex(4);
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v3, v1);
    g.edge(v3, v4);
    assert!(g.sort().is_empty());
}

#[test]
fn _0011() {
    let mut g = TypedDiGraph::<f64>::default();
    let v0 = g.vertex(0.0);
    let v1 = g.vertex(0.1);
    let v2 = g.vertex(0.2);
    let v3 = g.vertex(0.3);
    let v4 = g.vertex(0.4);
    let v5 = g.vertex(0.5);
    g.edge(v1, v0);
    g.edge(v2, v1);
    g.edge(v1, v3);
    g.edge(v3, v2);
    g.edge(v4, v0);
    g.edge(v0, v5);
    g.edge(v5, v4);
    let cycle: Vec<f64> = g.cycle().into_iter().copied().collect();
    assert_eq!(vec![0.3, 0.2, 0.1], cycle);
}

#[test]
fn _0012() {
    struct Val(u8);

    let mut g = TypedDiGraph::<Val>::new();
    let v0 = g.vertex(Val(0));
    let v1 = g.vertex(Val(1));
    let v2 = g.vertex(Val(2));
    let v3 = g.vertex(Val(3));
    let v4 = g.vertex(Val(4));
    let v5 = g.vertex(Val(5));
    g.edge(v1, v0);
    g.edge(v2, v1);
    g.edge(v1, v3);
    g.edge(v3, v2);
    g.edge(v4, v0);
    g.edge(v0, v5);
    g.edge(v5, v4);
    let cycle: Vec<u8> = g.cycle().iter().map(|&v| v.0).collect();
    assert_eq!(vec![3, 2, 1], cycle);
}
