use dagis::Graph;

#[test]
fn _0006() {
    let mut g = Graph::default();
    let v1 = g.vertex();
    let v2 = g.vertex();
    let v3 = g.vertex();
    let v4 = g.vertex();
    g.edge(v1, v2);
    g.edge(v2, v3);
    g.edge(v3, v1);
    g.edge(v2, v4);
    let a = g.cycles();
    println!("{a:?}");
}
