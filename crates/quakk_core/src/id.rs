use std::{marker::PhantomData, ops::Add};

use crate::{Node, NodeOutput, ValueType, node::NodeInput};

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct NodeId {
    // TODO: might want to consider updating to u64 or larger ?
    id: u32,
}

impl NodeId {
    pub(crate) const ZERO: Self = Self { id: 0 };

    #[must_use]
    pub fn new(id: u32) -> Self {
        Self { id }
    }

    #[must_use = "this returns the result of the operation, without modifying the original"]
    pub(crate) fn checked_increment(self) -> Option<Self> {
        self.id.checked_add(1).map(|id| Self { id })
    }
}

#[derive(Debug)]
pub struct TargetId<N: Node + ?Sized> {
    node_id: NodeId,
    target_id: Box<dyn NodeInput<Node = N>>,
}

impl<N: Node> TargetId<N> {
    #[must_use]
    pub fn new(node_id: NodeId, target_id: Box<dyn NodeInput<Node = N>>) -> Self {
        Self { node_id, target_id }
    }
}

#[derive(Debug)]
pub struct SourceId<N: Node + ?Sized> {
    node_id: NodeId,
    source_id: Box<dyn NodeOutput<Node = N>>,
}

impl<N: Node> SourceId<N> {
    #[must_use]
    pub fn new(node_id: NodeId, source_id: Box<dyn NodeOutput<Node = N>>) -> Self {
        Self { node_id, source_id }
    }
}
