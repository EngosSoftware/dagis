use dagis::Payload;

const EMPTY: Vec<u8> = vec![];

#[test]
fn _0001() {
    let g = Payload::<u8>::default();
    assert!(g.acyclic());
}

#[test]
fn _0002() {
    let g = Payload::<u8>::default();
    assert_eq!(EMPTY, g.sort());
}

#[test]
fn _0003() {
    let mut g = Payload::<u8>::default();
    _ = g.vertex(1);
    assert_eq!(vec![1], g.sort());
}

#[test]
fn _0004() {
    let mut g = Payload::<u8>::default();
    _ = g.vertex(1);
    _ = g.vertex(2);
    _ = g.vertex(3);
    let vertices = g.sort();
    assert!(vertices.contains(&1));
    assert!(vertices.contains(&2));
    assert!(vertices.contains(&3));
}

#[test]
fn _0005() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    g.edge(v1, v1);
    assert_eq!(EMPTY, g.sort());
}

#[test]
fn _0006() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    g.edge(v1, v2);
    assert_eq!(vec![1, 2], g.sort());
}

#[test]
fn _0007() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    g.edge(v1, v2);
    g.edge(v2, v1);
    assert_eq!(EMPTY, g.sort());
}

#[test]
fn _0008() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    g.edge(v1, v2);
    g.edge(v1, v3);
    let vertices = g.sort();
    assert_eq!(1, vertices[0]);
    assert!(vertices.contains(&2));
    assert!(vertices.contains(&3));
}

#[test]
fn _0009() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v1, v3);
    assert_eq!(vec![1, 2, 3], g.sort());
}

#[test]
fn _0010() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    let v4 = g.vertex(4);
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v3, v1);
    g.edge(v3, v4);
    assert_eq!(EMPTY, g.sort());
}

#[test]
fn _0011() {
    let mut g = Payload::<u8>::default();
    let v1 = g.vertex(1);
    let v2 = g.vertex(2);
    let v3 = g.vertex(3);
    let v4 = g.vertex(4);
    let v5 = g.vertex(5);
    let v6 = g.vertex(6);
    g.edge(v2, v1);
    g.edge(v3, v2);
    g.edge(v2, v4);
    g.edge(v4, v3);
    g.edge(v5, v1);
    g.edge(v1, v6);
    g.edge(v6, v5);
    assert_eq!(vec![4, 3, 2], g.cycle());
}
