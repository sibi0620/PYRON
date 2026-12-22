//! Acyclic render-graph pass compiler with dependency validation and cycle detection.

use std::collections::{HashMap, VecDeque};

use pyron_core::{PyronError, PyronResult};

/// Named render pass declaring its upstream dependencies.
#[derive(Debug, Clone)]
pub struct RenderPassNode {
    pub name: String,
    pub depends_on: Vec<String>,
}

/// Compiles render passes into a valid topological execution order.
#[derive(Debug, Default)]
pub struct RenderGraph {
    passes: Vec<RenderPassNode>,
}

impl RenderGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_pass(&mut self, name: impl Into<String>, depends_on: Vec<String>) {
        self.passes.push(RenderPassNode {
            name: name.into(),
            depends_on,
        });
    }

    /// Computes topological execution order using Kahn's algorithm.
    pub fn compile(&self) -> PyronResult<Vec<String>> {
        let mut indices: HashMap<&str, usize> = HashMap::new();
        for (i, p) in self.passes.iter().enumerate() {
            if indices.insert(p.name.as_str(), i).is_some() {
                return Err(PyronError::InvalidArgument(format!(
                    "duplicate render pass '{}'",
                    p.name
                )));
            }
        }

        let n = self.passes.len();
        let mut indegree = vec![0usize; n];
        let mut edges: Vec<Vec<usize>> = vec![Vec::new(); n];

        for (i, p) in self.passes.iter().enumerate() {
            for dep in &p.depends_on {
                let Some(&dep_idx) = indices.get(dep.as_str()) else {
                    return Err(PyronError::NotFound(format!(
                        "render pass '{}' depends on unknown pass '{dep}'",
                        p.name
                    )));
                };
                edges[dep_idx].push(i);
                indegree[i] += 1;
            }
        }

        let mut queue: VecDeque<usize> = indegree
            .iter()
            .enumerate()
            .filter_map(|(i, &d)| if d == 0 { Some(i) } else { None })
            .collect();

        let mut order = Vec::with_capacity(n);
        while let Some(u) = queue.pop_front() {
            order.push(self.passes[u].name.clone());
            for &v in &edges[u] {
                indegree[v] -= 1;
                if indegree[v] == 0 {
                    queue.push_back(v);
                }
            }
        }

        if order.len() != n {
            return Err(PyronError::InvalidArgument(
                "cycle detected in render graph".into(),
            ));
        }

        Ok(order)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiles_dag_in_dependency_order() {
        let mut rg = RenderGraph::new();
        rg.add_pass("present", vec!["tonemap".into()]);
        rg.add_pass("shadow", vec![]);
        rg.add_pass("geometry", vec!["shadow".into()]);
        rg.add_pass("tonemap", vec!["geometry".into()]);

        let order = rg.compile().unwrap();
        assert_eq!(order, vec!["shadow", "geometry", "tonemap", "present"]);
    }

    #[test]
    fn detects_cycle() {
        let mut rg = RenderGraph::new();
        rg.add_pass("a", vec!["b".into()]);
        rg.add_pass("b", vec!["a".into()]);
        assert!(rg.compile().is_err());
    }
}
