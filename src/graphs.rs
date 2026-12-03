/// Vertex addition trait.
pub trait AddVertex<T> {
    /// Adds a new vertex with label.
    fn add_vertex(&mut self, label: T) -> usize;
}

/// Directed graph.
#[derive(Debug)]
pub struct DiGraph<T = ()> {
    successors: Vec<Vec<usize>>,
    predecessors: Vec<Vec<usize>>,
    labels: Vec<T>,
}

impl<T> Default for DiGraph<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> AddVertex<T> for DiGraph<T> {
    /// Adds a new vertex with label.
    fn add_vertex(&mut self, label: T) -> usize {
        self.successors.push(Vec::new());
        self.predecessors.push(Vec::new());
        self.labels.push(label);
        self.predecessors.len() - 1
    }
}

impl DiGraph<()> {
    /// Adds a new vertex.
    pub fn add_vertex(&mut self) -> usize {
        AddVertex::add_vertex(self, ())
    }
}

impl<T> DiGraph<T> {
    /// Creates an empty graph.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            successors: Vec::new(),
            predecessors: Vec::new(),
            labels: Vec::new(),
        }
    }

    /// Creates a directed edge between vertices.
    pub fn add_edge(&mut self, source: usize, sink: usize) -> bool {
        if source < self.successors.len() && sink < self.predecessors.len() {
            self.predecessors[sink].push(source);
            self.successors[source].push(sink);
            true
        } else {
            false
        }
    }

    /// Returns iterator over labels for given vertices.
    pub fn labels(&self, vertices: &[usize]) -> impl Iterator<Item = &T> {
        vertices.iter().filter_map(|&i| self.labels.get(i))
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn is_acyclic(&self) -> bool {
        self.analyze().1.iter().all(|&d| d == 0)
    }

    /// Returns the first found cycle.
    #[must_use]
    pub fn cycle(&self) -> Option<Vec<usize>> {
        let (_, degree) = self.analyze();
        let (id, _) = degree.iter().enumerate().find(|&(_, &d)| d > 0)?;
        Some(self.build(id, &degree))
    }

    /// Returns topologically sorted vertices when the graph is acyclic.
    ///
    /// # Errors
    ///
    /// When the graph is not acyclic, returns the first found cycle.
    pub fn sort(&self) -> Result<Vec<usize>, Vec<usize>> {
        let (sorted, degree) = self.analyze();
        if let Some((id, _)) = degree.iter().enumerate().find(|&(_, &d)| d > 0) {
            Err(self.build(id, &degree))
        } else {
            Ok(sorted)
        }
    }

    /// Builds a cycle starting from a given vertex.
    fn build(&self, mut id: usize, degree: &[usize]) -> Vec<usize> {
        let mut position: Vec<Option<usize>> = vec![None; degree.len()];
        position[id] = Some(0);
        let mut cycle = vec![id];
        let mut predecessor;
        loop {
            predecessor = self.predecessors[id]
                .iter()
                .find(|&i| degree[*i] > 0)
                .copied()
                .unwrap();
            if position[predecessor].is_some() {
                break;
            }
            position[predecessor] = Some(cycle.len());
            cycle.push(predecessor);
            id = predecessor;
        }
        cycle.drain(..position[predecessor].unwrap());
        cycle.reverse();
        cycle
    }

    /// Analyzes the graph using Kahn's algorithm.
    fn analyze(&self) -> (Vec<usize>, Vec<usize>) {
        let count = self.predecessors.len();
        let mut sorted: Vec<usize> = Vec::with_capacity(count);
        let mut starting = vec![];
        let mut remaining = vec![];
        let mut degree: Vec<usize> = self.predecessors.iter().map(Vec::len).collect();
        for (i, p) in self.predecessors.iter().enumerate() {
            if p.is_empty() {
                starting.push(i);
            }
        }
        while !starting.is_empty() {
            for &i in &starting {
                sorted.push(i);
                for &j in &self.successors[i] {
                    degree[j] -= 1;
                    if degree[j] == 0 {
                        remaining.push(j);
                    }
                }
            }
            starting.clear();
            std::mem::swap(&mut starting, &mut remaining);
        }
        (sorted, degree)
    }
}
