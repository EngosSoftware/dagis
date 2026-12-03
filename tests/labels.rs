use dagis::{AddVertex, DiGraph};

#[test]
fn _0001() {
    let g = DiGraph::<u8>::default();
    assert!(g.is_acyclic());
}

#[test]
fn _0002() {
    let g = DiGraph::<u8>::default();
    assert!(g.sort().unwrap().is_empty());
}

#[test]
fn _0003() {
    let mut g = DiGraph::<u8>::default();
    _ = g.add_vertex(1);
    let labels: Vec<u8> = g.labels(&g.sort().unwrap()).copied().collect();
    assert_eq!(vec![1], labels);
}

#[test]
fn _0004() {
    let mut g = DiGraph::<u8>::default();
    _ = g.add_vertex(1);
    _ = g.add_vertex(2);
    _ = g.add_vertex(3);
    let labels: Vec<u8> = g.labels(&g.sort().unwrap()).copied().collect();
    assert!(labels.contains(&1));
    assert!(labels.contains(&2));
    assert!(labels.contains(&3));
}

#[test]
fn _0005() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    g.add_edge(v1, v1);
    assert!(g.sort().is_err());
}

#[test]
fn _0006() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    let v2 = g.add_vertex(2);
    g.add_edge(v1, v2);
    let labels: Vec<u8> = g.labels(&g.sort().unwrap()).copied().collect();
    assert_eq!(vec![1, 2], labels);
}

#[test]
fn _0007() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    let v2 = g.add_vertex(2);
    g.add_edge(v1, v2);
    g.add_edge(v2, v1);
    assert!(g.sort().is_err());
}

#[test]
fn _0008() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    let v2 = g.add_vertex(2);
    let v3 = g.add_vertex(3);
    g.add_edge(v1, v2);
    g.add_edge(v1, v3);
    let labels: Vec<u8> = g.labels(&g.sort().unwrap()).copied().collect();
    assert_eq!(1, labels[0]);
    assert!(labels.contains(&2));
    assert!(labels.contains(&3));
}

#[test]
fn _0009() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    let v2 = g.add_vertex(2);
    let v3 = g.add_vertex(3);
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v1, v3);
    assert_eq!(
        vec![1, 2, 3],
        g.labels(&g.sort().unwrap()).copied().collect::<Vec<u8>>()
    );
}

#[test]
fn _0010() {
    let mut g = DiGraph::<&'static str>::default();
    let v1 = g.add_vertex("A");
    let v2 = g.add_vertex("B");
    let v3 = g.add_vertex("C");
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v1, v3);
    let labels: Vec<&'static str> = g.labels(&g.sort().unwrap()).copied().collect();
    assert_eq!(vec!["A", "B", "C"], labels);
    assert_eq!(v2, g.vertex(&"B").unwrap());
}

#[test]
fn _0011() {
    let mut g = DiGraph::<String>::default();
    let v1 = g.add_vertex("A".to_string());
    let v2 = g.add_vertex("B".to_string());
    let v3 = g.add_vertex("C".to_string());
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v1, v3);
    let labels: Vec<String> = g.labels(&g.sort().unwrap()).cloned().collect();
    assert_eq!(
        vec!["A".to_string(), "B".to_string(), "C".to_string()],
        labels
    );
    assert_eq!(v3, g.vertex(&"C".to_string()).unwrap());
}

#[test]
fn _0012() {
    let mut g = DiGraph::<u8>::default();
    let v1 = g.add_vertex(1);
    let v2 = g.add_vertex(2);
    let v3 = g.add_vertex(3);
    let v4 = g.add_vertex(4);
    g.add_edge(v1, v2);
    g.add_edge(v2, v3);
    g.add_edge(v3, v1);
    g.add_edge(v3, v4);
    assert!(g.sort().is_err());
}

#[test]
fn _0013() {
    let mut g = DiGraph::<f64>::default();
    let v0 = g.add_vertex(0.0);
    let v1 = g.add_vertex(0.1);
    let v2 = g.add_vertex(0.2);
    let v3 = g.add_vertex(0.3);
    let v4 = g.add_vertex(0.4);
    let v5 = g.add_vertex(0.5);
    g.add_edge(v1, v0);
    g.add_edge(v2, v1);
    g.add_edge(v1, v3);
    g.add_edge(v3, v2);
    g.add_edge(v4, v0);
    g.add_edge(v0, v5);
    g.add_edge(v5, v4);
    let labels: Vec<f64> = g.labels(&g.cycle().unwrap()).copied().collect();
    assert_eq!(vec![0.3, 0.2, 0.1], labels);
}

#[test]
fn _0014() {
    struct Val(u8);
    let mut g = DiGraph::<Val>::new();
    let v0 = g.add_vertex(Val(0));
    let v1 = g.add_vertex(Val(1));
    let v2 = g.add_vertex(Val(2));
    let v3 = g.add_vertex(Val(3));
    let v4 = g.add_vertex(Val(4));
    let v5 = g.add_vertex(Val(5));
    g.add_edge(v1, v0);
    g.add_edge(v2, v1);
    g.add_edge(v1, v3);
    g.add_edge(v3, v2);
    g.add_edge(v4, v0);
    g.add_edge(v0, v5);
    g.add_edge(v5, v4);
    let cycle: Vec<u8> = g.labels(&g.cycle().unwrap()).map(|v| v.0).collect();
    assert_eq!(vec![3, 2, 1], cycle);
}

#[test]
fn _0015() {
    //
    let mut g1 = DiGraph::<f64>::new();
    let v0_1 = g1.add_vertex(0.1);
    let mut g2 = DiGraph::<f64>::new();
    let v1_1 = g2.add_vertex(1.1);
    let v1_2 = g2.add_vertex(1.2);
    let v1_3 = g2.add_vertex(1.3);
    let v1_4 = g2.add_vertex(1.4);
    let labels: Vec<f64> = g1
        .labels(&[v1_1, v1_2, v0_1, v1_3, v1_4])
        .copied()
        .collect();
    assert_eq!(vec![0.1, 0.1], labels);
}
