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

impl<T: Copy> DiGraph<T> {
    /// Returns copied labels for specified vertices.
    #[must_use]
    pub fn labels_copied(&self, vertices: impl AsRef<[usize]>) -> Vec<T> {
        vertices
            .as_ref()
            .iter()
            .map(|&i| self.labels[i].to_owned())
            .collect()
    }
}

impl<T: Clone> DiGraph<T> {
    /// Returns cloned labels for specified vertices.
    #[must_use]
    pub fn labels_cloned(&self, vertices: impl AsRef<[usize]>) -> Vec<T> {
        vertices
            .as_ref()
            .iter()
            .map(|&i| self.labels[i].clone())
            .collect()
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

    /// Creates a vertex.
    pub fn add_vertex(&mut self, label: T) -> usize {
        self.successors.push(Vec::new());
        self.predecessors.push(Vec::new());
        self.labels.push(label);
        self.predecessors.len() - 1
    }

    /// Creates a directed edge between vertices.
    pub fn add_edge(&mut self, source: usize, sink: usize) {
        if source < self.successors.len() && sink < self.predecessors.len() {
            self.predecessors[sink].push(source);
            self.successors[source].push(sink);
        }
    }

    /// Returns labels for specified vertices
    #[must_use]
    pub fn labels(&self, vertices: impl AsRef<[usize]>) -> Vec<&T> {
        vertices.as_ref().iter().map(|&i| &self.labels[i]).collect()
    }

    /// Returns `true` when a graph is acyclic.
    #[must_use]
    pub fn is_acyclic(&self) -> bool {
        let (_, degree) = self.search();
        degree.iter().all(|&d| d == 0)
    }

    /// Returns the first found cycle.
    #[allow(clippy::missing_panics_doc)]
    #[must_use]
    pub fn cycle(&self) -> Vec<usize> {
        let (_, degree) = self.search();
        let Some((mut id, _)) = degree.iter().enumerate().find(|&(_, &d)| d > 0) else {
            return vec![];
        };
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

    /// Returns topologically sorted vertices.
    #[must_use]
    pub fn sort(&self) -> Vec<usize> {
        let (sorted, degree) = self.search();
        if degree.iter().all(|&d| d == 0) {
            sorted
        } else {
            vec![]
        }
    }

    /// Searches for cycles using Kahn's algorithm.
    fn search(&self) -> (Vec<usize>, Vec<usize>) {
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
