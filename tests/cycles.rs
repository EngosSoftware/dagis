use dagis::DiGraph;

#[test]
fn _0001() {
    // When: graph without edges
    //   ╭─╮   ╭─╮
    //   │0│   │1│
    //   ╰─╯   ╰─╯
    // Then: no cycles
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    let v1 = g.add_vertex();
    g.add_edge(v0, v1);
    assert_eq!(vec![v0, v1], g.sort().unwrap());
    assert!(g.cycle().is_none());
}

#[test]
fn _0002() {
    // When: graph with one loop
    // ╭───────╮
    // │  ╭─╮  │
    // ╰─>│0├──╯
    //    ╰─╯
    // Then: single vertex is a cycle
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    g.add_edge(v0, v0);
    assert_eq!(vec![v0], g.cycle().unwrap());
}

#[test]
fn _0003() {
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    let v1 = g.add_vertex();
    g.add_edge(v0, v1);
    g.add_edge(v1, v0);
    let identifiers = match g.sort() {
        Ok(sorted) => {
            // This arm is not called in this case.
            sorted
        }
        Err(cycle) => {
            // Sorting failed because the graph has a cycle.
            cycle
        }
    };
    assert_eq!(vec![v1, v0], identifiers);
}

#[test]
fn _0004() {
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v0, v1);
    g.add_edge(v1, v0);
    g.add_edge(v2, v3);
    g.add_edge(v3, v2);
    g.add_edge(v1, v2);
    assert_eq!(vec![v1, v0], g.cycle().unwrap());
}

#[test]
fn _0005() {
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    let v4 = g.add_vertex();
    let v5 = g.add_vertex();
    g.add_edge(v1, v0);
    g.add_edge(v2, v1);
    g.add_edge(v1, v3);
    g.add_edge(v3, v2);
    g.add_edge(v4, v0);
    g.add_edge(v0, v5);
    g.add_edge(v5, v4);
    assert_eq!(vec![v3, v2, v1], g.cycle().unwrap());
}

#[test]
fn _0006() {
    let mut g: DiGraph = DiGraph::default();
    let v0 = g.add_vertex();
    let v1 = g.add_vertex();
    let v2 = g.add_vertex();
    let v3 = g.add_vertex();
    g.add_edge(v1, v0);
    g.add_edge(v1, v0);
    g.add_edge(v2, v1);
    g.add_edge(v2, v1);
    g.add_edge(v1, v3);
    g.add_edge(v1, v3);
    g.add_edge(v3, v2);
    g.add_edge(v3, v2);
    assert_eq!(vec![v3, v2, v1], g.cycle().unwrap());
}
