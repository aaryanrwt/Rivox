use super::GraphNode;
use super::builder::UnifiedGraph;
use anyhow::{Result, bail};
use petgraph::algo::toposort;

pub struct Scheduler;

impl Scheduler {
    pub fn plan_execution(unified_graph: &UnifiedGraph) -> Result<Vec<GraphNode>> {
        match toposort(&unified_graph.graph, None) {
            Ok(node_indices) => {
                let scheduled_nodes = node_indices
                    .into_iter()
                    .map(|idx| unified_graph.graph[idx].clone())
                    .collect();
                Ok(scheduled_nodes)
            }
            Err(cycle) => {
                bail!(
                    "Cyclic dependency detected in unified build graph around node index {:?}",
                    cycle.node_id()
                );
            }
        }
    }
}
