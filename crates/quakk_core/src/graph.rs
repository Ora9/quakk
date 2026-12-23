use std::collections::HashMap;

use crate::{Node, NodeId, SourceId, SplitNode, TargetId, ValueType};

#[derive(Debug, Default)]
pub struct Graph {
    vertices: HashMap<NodeId, Vertex<dyn Node>>,

    // SAFETY: this value must only :
    // - grow (`node_id.checked_increment()`)
    // - be `None` when no nodes is inserted yet
    last_id: Option<NodeId>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_vertex(&mut self, vertex: Vertex<dyn Node>) -> NodeId {
        let node_id = self.next_id();
        self.vertices.insert(node_id, vertex);

        node_id
    }

    pub fn insert_node(&mut self, node: Box<dyn Node>) -> NodeId {
        self.insert_vertex(Vertex::new(node))
    }

    /// Create a new id (that is not already used)
    pub fn next_id(&mut self) -> NodeId {
        // SAFETY: assume that self.last_id respect contract defined in `Graph` declaration
        // Otherwise we might overwrite already inserted nodes
        let next_id = self
            .last_id
            .unwrap_or(NodeId::ZERO)
            .checked_increment()
            .expect("could not produce a new id");

        self.last_id = Some(next_id);
        next_id
    }
}

#[derive(Debug)]
pub struct Vertex<N: Node + ?Sized> {
    node: Box<N>,
    inputs: HashMap<TargetId<N>, SourceId<dyn Node>>,
    outputs: HashMap<SourceId<N>, TargetId<dyn Node>>,
}

impl Vertex<dyn Node> {
    pub fn new(node: Box<dyn Node>) -> Self {
        Self {
            node,
            inputs: HashMap::new(),
            outputs: HashMap::new(),
        }
    }
}
