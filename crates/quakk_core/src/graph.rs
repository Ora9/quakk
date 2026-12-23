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
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub(crate) fn insert_vertex(&mut self, vertex: Vertex<dyn Node>) -> NodeId {
        let node_id = self.next_id();
        self.vertices.insert(node_id, vertex);

        node_id
    }

    /// Insert a node in the graph, giving it a new `NodeId`. Return created `NodeId`
    pub fn insert_node(&mut self, node: Box<dyn Node>) -> NodeId {
        self.insert_vertex(Vertex::new(node))
    }

    /// Return `true` if the graph contains no nodes
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    /// Return the number of node in the graph
    #[must_use]
    pub fn len(&self) -> usize {
        self.vertices.len()
    }

    /// Create a new id (that is not already used)
    ///
    /// # Panics
    /// This function will panic if the total number of node in the graph exceed the capacity of `NodeId` (`u32::MAX`)
    #[must_use]
    pub fn next_id(&mut self) -> NodeId {
        // SAFETY: assume that self.last_id respect contract defined in `Graph` declaration
        // Otherwise we might overwrite already inserted nodes
        let next_id = self
            .last_id
            .unwrap_or(NodeId::ZERO)
            .checked_increment()
            .expect("overflow occured: could not produce a new id");

        self.last_id = Some(next_id);
        next_id
    }
}

#[derive(Debug)]
pub(crate) struct Vertex<N: Node + ?Sized> {
    node: Box<N>,
    inputs: HashMap<TargetId<N>, SourceId<dyn Node>>,
    outputs: HashMap<SourceId<N>, TargetId<dyn Node>>,
}

impl Vertex<dyn Node> {
    #[must_use]
    pub fn new(node: Box<dyn Node>) -> Self {
        Self {
            node,
            inputs: HashMap::new(),
            outputs: HashMap::new(),
        }
    }
}
